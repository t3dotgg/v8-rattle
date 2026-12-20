// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/fast/ast_visit.h

use crate::experimental::redline::commands::selftest_selection::GeneratedKinds_Lambda;
use crate::experimental::redline::commands::shell_command::DumpTree_Lambda;
use crate::experimental::redline::core_::ast_builder::Anchor_Lambda;
use crate::experimental::redline::core_::builder::{
    Builder_BuildParentMap_Lambda, Builder_BuildParentMap_Lambda_call_Lambda, Builder_Collect_Lambda,
    Builder_EscapingBindings_Lambda_1173, Builder_ForEachStatementList_Lambda, Builder_InsertionSlots_Lambda,
    Builder_MemberSlots_Lambda, Builder_Replace_Lambda, Builder_SlotOf_Lambda, Builder_StatementSlots_Lambda,
    Builder_ValueExpressions_Lambda, Renumber_Lambda,
};
use crate::experimental::redline::fast::ast::{
    ArrayExpression, ArrayPattern, ArrowFunctionExpression, AssignmentExpression, AssignmentPattern, AwaitExpression,
    BinaryExpression, BlockStatement, BreakStatement, CallExpression, CatchClause, ChainExpression, ClassBody,
    ClassData, ClassDeclaration, ClassExpression, ConditionalExpression, ContinueStatement, CountNodes_Lambda,
    DoWhileStatement, Expression, ExpressionStatement, ForEachChild_Lambda_742, ForInStatement, ForOfStatement,
    ForStatement, FunctionData, FunctionDeclaration, FunctionExpression, Identifier, IfStatement, ImportExpression,
    LabeledStatement, LogicalExpression, MemberExpression, MethodDefinition, NativeCallExpression, NewExpression, Node,
    ObjectExpression, ObjectPattern, Program, Property, PropertyDefinition, RestElement, ReturnStatement,
    SequenceExpression, SpreadElement, Statement, StaticBlock, SwitchCase, SwitchStatement, TaggedTemplateExpression,
    TemplateElement, TemplateLiteral, ThrowStatement, TryStatement, UnaryExpression, UpdateExpression,
    VariableDeclaration, VariableDeclarator, Walk_Lambda, WhileStatement, WithStatement, YieldExpression, node_kind,
};
use crate::experimental::redline::fast::scope::{
    ScopeBuilder_FillMissingScopes_Lambda, ScopeBuilder_FillMissingScopes_Lambda_call_Lambda,
};
use crate::experimental::redline::fast::tree::{Tree_CloneImpl_Lambda, Tree_FindNode_Lambda};
use crate::experimental::redline::generators::codegen::Mentions_Lambda;
use crate::experimental::redline::minimizer::minimizer::{
    CollectStatementLists_Lambda, DataflowReducer_Parts_Lambda_342, ExpressionSimplifier_CollectSlots_Lambda_853,
    ListTrimmer_Reduce_Lambda, Walk_Lambda_100,
};
use crate::experimental::redline::mutators::mutators::{
    ParallelWalk_Lambda_277, ParallelWalk_Lambda_278, RequirementsAnalyzer_Visit_Lambda_161,
    RequirementsAnalyzer_Visit_Lambda_171, RequirementsAnalyzer_Visit_Lambda_191,
    RequirementsAnalyzer_Visit_Lambda_196, RequirementsAnalyzer_Visit_Lambda_204,
    RequirementsAnalyzer_Visit_Lambda_209, SpliceMutator_Splice_Lambda_2151, SpliceMutator_Splice_Lambda_2158,
    SpliceMutator_Splice_Lambda_2199, SpliceMutator_Splice_Lambda_2224, SpliceMutator_Splice_Lambda_2246,
    UsesPrivateNameOfEnclosingClass_Lambda, Uses_Lambda,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::{
    __Cr_vector_Expression_ptr_1a37f, __Cr_vector_Node_ptr_bfb49, __Cr_vector_a38e9, vector_TemplateElement_ptr,
};

/// All node pointer types share the representation of Node* (single
/// inheritance chain from Node comes first in every node class), so a slot
/// holding a derived pointer can be handed out as a Node** slot.
#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_577bf<T: Copy>(slot: *mut *mut T, f: *mut Builder_Replace_Lambda) {
    let mut child = *slot as *mut Node;
    Builder_Replace_Lambda::call(f, &raw mut child);
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_4d951<T: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<Builder_BuildParentMap_Lambda_call_Lambda>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<Builder_BuildParentMap_Lambda_call_Lambda>::fast_call_Node_ptr_ptr_const_52ab0(
        f,
        &raw mut child,
    );
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_81f51<T: Copy, U: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, Builder_ValueExpressions_Lambda>>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<Walk_Lambda<U, Builder_ValueExpressions_Lambda>>::fast_call_Node_ptr_ptr_const_2d077(
        f,
        &raw mut child,
    );
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_4f5ad<T: Copy, U: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, Builder_EscapingBindings_Lambda_1173>>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<Walk_Lambda<U, Builder_EscapingBindings_Lambda_1173>>::fast_call_Node_ptr_ptr_const_2e675(
        f,
        &raw mut child,
    );
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_65397<T: Copy, U: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, Builder_ForEachStatementList_Lambda<Builder_StatementSlots_Lambda>>>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<Walk_Lambda<U, Builder_ForEachStatementList_Lambda<Builder_StatementSlots_Lambda>>>::fast_call_Node_ptr_ptr_const_96689(f, &raw mut child);
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_67685<T: Copy, U: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, SpliceMutator_Splice_Lambda_2158>>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<Walk_Lambda<U, SpliceMutator_Splice_Lambda_2158>>::fast_call_Node_ptr_ptr_const_8ee19(
        f,
        &raw mut child,
    );
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_7761d<T: Copy, U: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<ParallelWalk_Lambda_277<U>>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<ParallelWalk_Lambda_277<U>>::fast_call_Node_ptr_ptr_const_90c6d(f, &raw mut child);
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_c08fb<T: Copy, U: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, Uses_Lambda>>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<Walk_Lambda<U, Uses_Lambda>>::fast_call_Node_ptr_ptr_const_702db(f, &raw mut child);
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_e378f<T: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_209>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<RequirementsAnalyzer_Visit_Lambda_209>::fast_call_Node_ptr_ptr_const_c3fa5(
        f,
        &raw mut child,
    );
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_e7189<T: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<Renumber_Lambda>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<Renumber_Lambda>::fast_call_Node_ptr_ptr_const_28069(f, &raw mut child);
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_fbf61<T: Copy, U: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, Builder_ForEachStatementList_Lambda<Builder_SlotOf_Lambda>>>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<Walk_Lambda<U, Builder_ForEachStatementList_Lambda<Builder_SlotOf_Lambda>>>::fast_call_Node_ptr_ptr_const_b478b(f, &raw mut child);
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_41d25<T: Copy, U: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, Builder_Collect_Lambda>>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<Walk_Lambda<U, Builder_Collect_Lambda>>::fast_call_Node_ptr_ptr_const_bc935(
        f,
        &raw mut child,
    );
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_2f73b<T: Copy, U: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<ParallelWalk_Lambda_278<U>>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<ParallelWalk_Lambda_278<U>>::fast_call_Node_ptr_ptr_const_e07eb(f, &raw mut child);
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_68737<T: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<DumpTree_Lambda>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<DumpTree_Lambda>::fast_call_Node_ptr_ptr_const_97d7f(f, &raw mut child);
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_bc547<T: Copy, U: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, SpliceMutator_Splice_Lambda_2199>>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<Walk_Lambda<U, SpliceMutator_Splice_Lambda_2199>>::fast_call_Node_ptr_ptr_const_f52ab(
        f,
        &raw mut child,
    );
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_1668d<T: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_161>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<RequirementsAnalyzer_Visit_Lambda_161>::fast_call_Node_ptr_ptr_const_24167(
        f,
        &raw mut child,
    );
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_dafe7<T: Copy, U: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, Builder_MemberSlots_Lambda>>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<Walk_Lambda<U, Builder_MemberSlots_Lambda>>::fast_call_Node_ptr_ptr_const_178d3(
        f,
        &raw mut child,
    );
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_473ed<T: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_171>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<RequirementsAnalyzer_Visit_Lambda_171>::fast_call_Node_ptr_ptr_const_4876b(
        f,
        &raw mut child,
    );
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_80bdb<T: Copy, U: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, ScopeBuilder_FillMissingScopes_Lambda>>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<Walk_Lambda<U, ScopeBuilder_FillMissingScopes_Lambda>>::fast_call_Node_ptr_ptr_const_6f5db(f, &raw mut child);
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_cfbc9<T: Copy, U: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, Builder_ForEachStatementList_Lambda<Builder_InsertionSlots_Lambda>>>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<Walk_Lambda<U, Builder_ForEachStatementList_Lambda<Builder_InsertionSlots_Lambda>>>::fast_call_Node_ptr_ptr_const_636ad(f, &raw mut child);
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_fdd17<T: Copy, U: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, Mentions_Lambda>>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<Walk_Lambda<U, Mentions_Lambda>>::fast_call_Node_ptr_ptr_const_81c07(f, &raw mut child);
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_cfd3f<T: Copy, U: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, SpliceMutator_Splice_Lambda_2246>>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<Walk_Lambda<U, SpliceMutator_Splice_Lambda_2246>>::fast_call_Node_ptr_ptr_const_e8c2b(
        f,
        &raw mut child,
    );
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_01691<T: Copy, U: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, SpliceMutator_Splice_Lambda_2151>>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<Walk_Lambda<U, SpliceMutator_Splice_Lambda_2151>>::fast_call_Node_ptr_ptr_const_81187(
        f,
        &raw mut child,
    );
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_993f7<T: Copy, U: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, Builder_BuildParentMap_Lambda>>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<Walk_Lambda<U, Builder_BuildParentMap_Lambda>>::fast_call_Node_ptr_ptr_const_7bc59(
        f,
        &raw mut child,
    );
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_4f73b<T: Copy, U: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, Anchor_Lambda>>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<Walk_Lambda<U, Anchor_Lambda>>::fast_call_Node_ptr_ptr_const_8fd4d(f, &raw mut child);
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_16271<T: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_196>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<RequirementsAnalyzer_Visit_Lambda_196>::fast_call_Node_ptr_ptr_const_54528(
        f,
        &raw mut child,
    );
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_4b39f<T: Copy, U: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, UsesPrivateNameOfEnclosingClass_Lambda>>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<Walk_Lambda<U, UsesPrivateNameOfEnclosingClass_Lambda>>::fast_call_Node_ptr_ptr_const_32133(f, &raw mut child);
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_2ec35<T: Copy, U: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, GeneratedKinds_Lambda>>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<Walk_Lambda<U, GeneratedKinds_Lambda>>::fast_call_Node_ptr_ptr_const_539c9(
        f,
        &raw mut child,
    );
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_7fd25<T: Copy, U: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, Tree_FindNode_Lambda>>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<Walk_Lambda<U, Tree_FindNode_Lambda>>::fast_call_Node_ptr_ptr_const_18c6b(
        f,
        &raw mut child,
    );
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_d7bb7<T: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_191>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<RequirementsAnalyzer_Visit_Lambda_191>::fast_call_Node_ptr_ptr_const_bfd6b(
        f,
        &raw mut child,
    );
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_15cc5<T: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_204>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<RequirementsAnalyzer_Visit_Lambda_204>::fast_call_Node_ptr_ptr_const_ae059(
        f,
        &raw mut child,
    );
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_09807<T: Copy, U: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, SpliceMutator_Splice_Lambda_2224>>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<Walk_Lambda<U, SpliceMutator_Splice_Lambda_2224>>::fast_call_Node_ptr_ptr_const_47a39(
        f,
        &raw mut child,
    );
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_d1d03<T: Copy, U: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, CountNodes_Lambda>>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<Walk_Lambda<U, CountNodes_Lambda>>::fast_call_Node_ptr_ptr_const_222ff(f, &raw mut child);
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_9b6b9<T: Copy>(
    slot: *mut *mut T,
    f: *mut ForEachChild_Lambda_742<ScopeBuilder_FillMissingScopes_Lambda_call_Lambda>,
) {
    let mut child = *slot as *mut Node;
    ForEachChild_Lambda_742::<ScopeBuilder_FillMissingScopes_Lambda_call_Lambda>::fast_call_Node_ptr_ptr_const_e1f8f(
        f,
        &raw mut child,
    );
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_d75df<T: Copy>(slot: *mut *mut T, f: *mut Tree_CloneImpl_Lambda) {
    let mut child = *slot as *mut Node;
    Tree_CloneImpl_Lambda::call(f, &raw mut child);
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_e1c0b<T: Copy>(
    slot: *mut *mut T,
    f: *mut Walk_Lambda_100<ExpressionSimplifier_CollectSlots_Lambda_853>,
) {
    let mut child = *slot as *mut Node;
    Walk_Lambda_100::<ExpressionSimplifier_CollectSlots_Lambda_853>::local_call_Node_ptr_ptr_const_99ce7(
        f,
        &raw mut child,
    );
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_5d465<T: Copy>(
    slot: *mut *mut T,
    f: *mut Walk_Lambda_100<CollectStatementLists_Lambda>,
) {
    let mut child = *slot as *mut Node;
    Walk_Lambda_100::<CollectStatementLists_Lambda>::local_call_Node_ptr_ptr_const_66a85(f, &raw mut child);
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_1ebbb<T: Copy>(
    slot: *mut *mut T,
    f: *mut Walk_Lambda_100<ListTrimmer_Reduce_Lambda>,
) {
    let mut child = *slot as *mut Node;
    Walk_Lambda_100::<ListTrimmer_Reduce_Lambda>::local_call_Node_ptr_ptr_const_5da4c(f, &raw mut child);
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_T_Lambda_ref_19_e6ef5<T: Copy>(
    slot: *mut *mut T,
    f: *mut Walk_Lambda_100<DataflowReducer_Parts_Lambda_342>,
) {
    let mut child = *slot as *mut Node;
    Walk_Lambda_100::<DataflowReducer_Parts_Lambda_342>::local_call_Node_ptr_ptr_const_17c6d(f, &raw mut child);
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_8d3f1(
    slot: *mut *mut Node,
    f: *mut Builder_Replace_Lambda,
) {
    let mut child = *slot;
    Builder_Replace_Lambda::call(f, &raw mut child);
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_81d2a(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<Builder_BuildParentMap_Lambda_call_Lambda>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<Builder_BuildParentMap_Lambda_call_Lambda>::fast_call_Node_ptr_ptr_const_52ab0(
        f,
        &raw mut child,
    );
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_a7c2d<T: Copy>(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_ValueExpressions_Lambda>>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<Walk_Lambda<T, Builder_ValueExpressions_Lambda>>::fast_call_Node_ptr_ptr_const_2d077(
        f,
        &raw mut child,
    );
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_f5da9<T: Copy>(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_EscapingBindings_Lambda_1173>>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<Walk_Lambda<T, Builder_EscapingBindings_Lambda_1173>>::fast_call_Node_ptr_ptr_const_2e675(
        f,
        &raw mut child,
    );
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_e1431<T: Copy>(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_ForEachStatementList_Lambda<Builder_StatementSlots_Lambda>>>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<Walk_Lambda<T, Builder_ForEachStatementList_Lambda<Builder_StatementSlots_Lambda>>>::fast_call_Node_ptr_ptr_const_96689(f, &raw mut child);
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_d3801<T: Copy>(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2158>>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2158>>::fast_call_Node_ptr_ptr_const_8ee19(
        f,
        &raw mut child,
    );
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_b8673<T: Copy>(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<ParallelWalk_Lambda_277<T>>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<ParallelWalk_Lambda_277<T>>::fast_call_Node_ptr_ptr_const_90c6d(f, &raw mut child);
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_579c5<T: Copy>(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Uses_Lambda>>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<Walk_Lambda<T, Uses_Lambda>>::fast_call_Node_ptr_ptr_const_702db(f, &raw mut child);
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_99a14(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_209>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<RequirementsAnalyzer_Visit_Lambda_209>::fast_call_Node_ptr_ptr_const_c3fa5(
        f,
        &raw mut child,
    );
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_efdcd(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<Renumber_Lambda>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<Renumber_Lambda>::fast_call_Node_ptr_ptr_const_28069(f, &raw mut child);
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_dac4d<T: Copy>(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_ForEachStatementList_Lambda<Builder_SlotOf_Lambda>>>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<Walk_Lambda<T, Builder_ForEachStatementList_Lambda<Builder_SlotOf_Lambda>>>::fast_call_Node_ptr_ptr_const_b478b(f, &raw mut child);
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_48e91<T: Copy>(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_Collect_Lambda>>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<Walk_Lambda<T, Builder_Collect_Lambda>>::fast_call_Node_ptr_ptr_const_bc935(
        f,
        &raw mut child,
    );
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_982dd<T: Copy>(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<ParallelWalk_Lambda_278<T>>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<ParallelWalk_Lambda_278<T>>::fast_call_Node_ptr_ptr_const_e07eb(f, &raw mut child);
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_e383a(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<DumpTree_Lambda>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<DumpTree_Lambda>::fast_call_Node_ptr_ptr_const_97d7f(f, &raw mut child);
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_9f96f<T: Copy>(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2199>>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2199>>::fast_call_Node_ptr_ptr_const_f52ab(
        f,
        &raw mut child,
    );
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_37fe9(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_161>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<RequirementsAnalyzer_Visit_Lambda_161>::fast_call_Node_ptr_ptr_const_24167(
        f,
        &raw mut child,
    );
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_ed1e1<T: Copy>(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_MemberSlots_Lambda>>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<Walk_Lambda<T, Builder_MemberSlots_Lambda>>::fast_call_Node_ptr_ptr_const_178d3(
        f,
        &raw mut child,
    );
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_0b156(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_171>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<RequirementsAnalyzer_Visit_Lambda_171>::fast_call_Node_ptr_ptr_const_4876b(
        f,
        &raw mut child,
    );
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_1bf1d<T: Copy>(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, ScopeBuilder_FillMissingScopes_Lambda>>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<Walk_Lambda<T, ScopeBuilder_FillMissingScopes_Lambda>>::fast_call_Node_ptr_ptr_const_6f5db(f, &raw mut child);
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_75d31<T: Copy>(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_ForEachStatementList_Lambda<Builder_InsertionSlots_Lambda>>>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<Walk_Lambda<T, Builder_ForEachStatementList_Lambda<Builder_InsertionSlots_Lambda>>>::fast_call_Node_ptr_ptr_const_636ad(f, &raw mut child);
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_daac7<T: Copy>(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Mentions_Lambda>>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<Walk_Lambda<T, Mentions_Lambda>>::fast_call_Node_ptr_ptr_const_81c07(f, &raw mut child);
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_005f7<T: Copy>(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2246>>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2246>>::fast_call_Node_ptr_ptr_const_e8c2b(
        f,
        &raw mut child,
    );
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_0bc13<T: Copy>(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2151>>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2151>>::fast_call_Node_ptr_ptr_const_81187(
        f,
        &raw mut child,
    );
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_747b1<T: Copy>(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_BuildParentMap_Lambda>>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<Walk_Lambda<T, Builder_BuildParentMap_Lambda>>::fast_call_Node_ptr_ptr_const_7bc59(
        f,
        &raw mut child,
    );
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_43ff1<T: Copy>(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Anchor_Lambda>>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<Walk_Lambda<T, Anchor_Lambda>>::fast_call_Node_ptr_ptr_const_8fd4d(f, &raw mut child);
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_0431f(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_196>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<RequirementsAnalyzer_Visit_Lambda_196>::fast_call_Node_ptr_ptr_const_54528(
        f,
        &raw mut child,
    );
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_b3019<T: Copy>(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, UsesPrivateNameOfEnclosingClass_Lambda>>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<Walk_Lambda<T, UsesPrivateNameOfEnclosingClass_Lambda>>::fast_call_Node_ptr_ptr_const_32133(f, &raw mut child);
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_c0683<T: Copy>(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, GeneratedKinds_Lambda>>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<Walk_Lambda<T, GeneratedKinds_Lambda>>::fast_call_Node_ptr_ptr_const_539c9(
        f,
        &raw mut child,
    );
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_11eeb<T: Copy>(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Tree_FindNode_Lambda>>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<Walk_Lambda<T, Tree_FindNode_Lambda>>::fast_call_Node_ptr_ptr_const_18c6b(
        f,
        &raw mut child,
    );
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_0a446(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_191>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<RequirementsAnalyzer_Visit_Lambda_191>::fast_call_Node_ptr_ptr_const_bfd6b(
        f,
        &raw mut child,
    );
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_ee14d(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_204>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<RequirementsAnalyzer_Visit_Lambda_204>::fast_call_Node_ptr_ptr_const_ae059(
        f,
        &raw mut child,
    );
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_06569<T: Copy>(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2224>>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2224>>::fast_call_Node_ptr_ptr_const_47a39(
        f,
        &raw mut child,
    );
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_863df<T: Copy>(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, CountNodes_Lambda>>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<Walk_Lambda<T, CountNodes_Lambda>>::fast_call_Node_ptr_ptr_const_222ff(f, &raw mut child);
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_63faa(
    slot: *mut *mut Node,
    f: *mut ForEachChild_Lambda_742<ScopeBuilder_FillMissingScopes_Lambda_call_Lambda>,
) {
    let mut child = *slot;
    ForEachChild_Lambda_742::<ScopeBuilder_FillMissingScopes_Lambda_call_Lambda>::fast_call_Node_ptr_ptr_const_e1f8f(
        f,
        &raw mut child,
    );
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_4d324(
    slot: *mut *mut Node,
    f: *mut Tree_CloneImpl_Lambda,
) {
    let mut child = *slot;
    Tree_CloneImpl_Lambda::call(f, &raw mut child);
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_eb356(
    slot: *mut *mut Node,
    f: *mut Walk_Lambda_100<ExpressionSimplifier_CollectSlots_Lambda_853>,
) {
    let mut child = *slot;
    Walk_Lambda_100::<ExpressionSimplifier_CollectSlots_Lambda_853>::local_call_Node_ptr_ptr_const_99ce7(
        f,
        &raw mut child,
    );
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_2726e(
    slot: *mut *mut Node,
    f: *mut Walk_Lambda_100<CollectStatementLists_Lambda>,
) {
    let mut child = *slot;
    Walk_Lambda_100::<CollectStatementLists_Lambda>::local_call_Node_ptr_ptr_const_66a85(f, &raw mut child);
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_b813e(
    slot: *mut *mut Node,
    f: *mut Walk_Lambda_100<ListTrimmer_Reduce_Lambda>,
) {
    let mut child = *slot;
    Walk_Lambda_100::<ListTrimmer_Reduce_Lambda>::local_call_Node_ptr_ptr_const_5da4c(f, &raw mut child);
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_3445e(
    slot: *mut *mut Node,
    f: *mut Walk_Lambda_100<DataflowReducer_Parts_Lambda_342>,
) {
    let mut child = *slot;
    Walk_Lambda_100::<DataflowReducer_Parts_Lambda_342>::local_call_Node_ptr_ptr_const_17c6d(f, &raw mut child);
    *slot = child;
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_60f97<T: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut Builder_Replace_Lambda,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_577bf::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_51769<T: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<Builder_BuildParentMap_Lambda_call_Lambda>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_4d951::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_4ce4b<T: Copy, U: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, Builder_ValueExpressions_Lambda>>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_81f51::<T, U>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_11a49<T: Copy, U: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, Builder_EscapingBindings_Lambda_1173>>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_4f5ad::<T, U>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_c507d<T: Copy, U: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, Builder_ForEachStatementList_Lambda<Builder_StatementSlots_Lambda>>>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_65397::<T, U>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_43f6d<T: Copy, U: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, SpliceMutator_Splice_Lambda_2158>>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_67685::<T, U>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_62d03<T: Copy, U: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<ParallelWalk_Lambda_277<U>>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_7761d::<T, U>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_89cfd<T: Copy, U: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, Uses_Lambda>>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_c08fb::<T, U>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_be82d<T: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_209>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_e378f::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_68077<T: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<Renumber_Lambda>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_e7189::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_014c7<T: Copy, U: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, Builder_ForEachStatementList_Lambda<Builder_SlotOf_Lambda>>>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_fbf61::<T, U>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_85d99<T: Copy, U: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, Builder_Collect_Lambda>>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_41d25::<T, U>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_9ee97<T: Copy, U: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<ParallelWalk_Lambda_278<U>>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_2f73b::<T, U>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_ee729<T: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<DumpTree_Lambda>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_68737::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_1141b<T: Copy, U: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, SpliceMutator_Splice_Lambda_2199>>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_bc547::<T, U>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_8bac5<T: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_161>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_1668d::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_ab9b9<T: Copy, U: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, Builder_MemberSlots_Lambda>>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_dafe7::<T, U>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_c2dbb<T: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_171>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_473ed::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_89815<T: Copy, U: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, ScopeBuilder_FillMissingScopes_Lambda>>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_80bdb::<T, U>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_61fb5<T: Copy, U: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, Builder_ForEachStatementList_Lambda<Builder_InsertionSlots_Lambda>>>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_cfbc9::<T, U>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_17a17<T: Copy, U: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, Mentions_Lambda>>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_fdd17::<T, U>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_5219f<T: Copy, U: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, SpliceMutator_Splice_Lambda_2246>>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_cfd3f::<T, U>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_dd05d<T: Copy, U: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, SpliceMutator_Splice_Lambda_2151>>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_01691::<T, U>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_ada61<T: Copy, U: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, Builder_BuildParentMap_Lambda>>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_993f7::<T, U>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_c079f<T: Copy, U: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, Anchor_Lambda>>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_4f73b::<T, U>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_aca95<T: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_196>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_16271::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_de8dd<T: Copy, U: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, UsesPrivateNameOfEnclosingClass_Lambda>>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_4b39f::<T, U>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_1a839<T: Copy, U: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, GeneratedKinds_Lambda>>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_2ec35::<T, U>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_9878f<T: Copy, U: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, Tree_FindNode_Lambda>>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_7fd25::<T, U>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_08b79<T: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_191>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_d7bb7::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_a2ff9<T: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_204>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_15cc5::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_9403d<T: Copy, U: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, SpliceMutator_Splice_Lambda_2224>>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_09807::<T, U>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_db335<T: Copy, U: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<U, CountNodes_Lambda>>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_d1d03::<T, U>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_bc957<T: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut ForEachChild_Lambda_742<ScopeBuilder_FillMissingScopes_Lambda_call_Lambda>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_9b6b9::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_52f21<T: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut Tree_CloneImpl_Lambda,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_d75df::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_31f79<T: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut Walk_Lambda_100<ExpressionSimplifier_CollectSlots_Lambda_853>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_e1c0b::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_b113d<T: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut Walk_Lambda_100<CollectStatementLists_Lambda>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_5d465::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_8a871<T: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut Walk_Lambda_100<ListTrimmer_Reduce_Lambda>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_1ebbb::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_T_Lambda_ref_27_6e3b9<T: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    f: *mut Walk_Lambda_100<DataflowReducer_Parts_Lambda_342>,
) {
    for element in rt::each(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__i_,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(list).__i_,
    ) {
        detail_VisitSlot_T_Lambda_ref_19_e6ef5::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_52868(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut Builder_Replace_Lambda,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_8d3f1(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_67faa(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<Builder_BuildParentMap_Lambda_call_Lambda>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_81d2a(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_e1b23<T: Copy>(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_ValueExpressions_Lambda>>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_a7c2d::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_7cdc3<T: Copy>(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_EscapingBindings_Lambda_1173>>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_f5da9::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_c6c3b<T: Copy>(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_ForEachStatementList_Lambda<Builder_StatementSlots_Lambda>>>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_e1431::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_b9793<T: Copy>(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2158>>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_d3801::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_97cdb<T: Copy>(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<ParallelWalk_Lambda_277<T>>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_b8673::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_7976f<T: Copy>(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Uses_Lambda>>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_579c5::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_b05ed(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_209>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_99a14(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_dde55(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<Renumber_Lambda>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_efdcd(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_a8f8b<T: Copy>(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_ForEachStatementList_Lambda<Builder_SlotOf_Lambda>>>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_dac4d::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_efbe5<T: Copy>(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_Collect_Lambda>>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_48e91::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_11ba5<T: Copy>(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<ParallelWalk_Lambda_278<T>>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_982dd::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_3e505(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<DumpTree_Lambda>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_e383a(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_b1929<T: Copy>(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2199>>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_9f96f::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_22182(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_161>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_37fe9(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_6b269<T: Copy>(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_MemberSlots_Lambda>>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_ed1e1::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_be626(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_171>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_0b156(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_7aea9<T: Copy>(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, ScopeBuilder_FillMissingScopes_Lambda>>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_1bf1d::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_6cac5<T: Copy>(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_ForEachStatementList_Lambda<Builder_InsertionSlots_Lambda>>>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_75d31::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_96443<T: Copy>(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Mentions_Lambda>>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_daac7::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_d53f3<T: Copy>(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2246>>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_005f7::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_df4ab<T: Copy>(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2151>>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_0bc13::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_96a31<T: Copy>(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_BuildParentMap_Lambda>>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_747b1::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_c684b<T: Copy>(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Anchor_Lambda>>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_43ff1::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_a4852(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_196>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_0431f(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_d121f<T: Copy>(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, UsesPrivateNameOfEnclosingClass_Lambda>>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_b3019::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_22e43<T: Copy>(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, GeneratedKinds_Lambda>>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_c0683::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_4f919<T: Copy>(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Tree_FindNode_Lambda>>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_11eeb::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_e0c4d(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_191>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_0a446(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_70255(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_204>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_ee14d(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_7f065<T: Copy>(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2224>>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_06569::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_7207b<T: Copy>(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, CountNodes_Lambda>>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_863df::<T>(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_7ffd9(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut ForEachChild_Lambda_742<ScopeBuilder_FillMissingScopes_Lambda_call_Lambda>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_63faa(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_6902c(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut Tree_CloneImpl_Lambda,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_4d324(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_f56ff(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut Walk_Lambda_100<ExpressionSimplifier_CollectSlots_Lambda_853>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_eb356(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_33c4e(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut Walk_Lambda_100<CollectStatementLists_Lambda>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_2726e(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_ff916(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut Walk_Lambda_100<ListTrimmer_Reduce_Lambda>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_b813e(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_234f2(
    list: *mut __Cr_vector_Node_ptr_bfb49,
    f: *mut Walk_Lambda_100<DataflowReducer_Parts_Lambda_342>,
) {
    for element in rt::each(__Cr_vector_Node_ptr_bfb49::begin(list).__i_, __Cr_vector_Node_ptr_bfb49::end(list).__i_) {
        detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_3445e(element, f);
    }
}

#[inline]
pub unsafe fn detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_e69c9(
    fn_: *mut FunctionData,
    f: *mut Builder_Replace_Lambda,
) {
    detail_VisitSlot_T_Lambda_ref_19_577bf::<Identifier>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_60f97::<Expression>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_577bf::<BlockStatement>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_daf4f(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<Builder_BuildParentMap_Lambda_call_Lambda>,
) {
    detail_VisitSlot_T_Lambda_ref_19_4d951::<Identifier>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_51769::<Expression>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_4d951::<BlockStatement>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_12659<T: Copy>(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_ValueExpressions_Lambda>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_81f51::<Identifier, T>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_4ce4b::<Expression, T>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_81f51::<BlockStatement, T>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_0bef9<T: Copy>(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_EscapingBindings_Lambda_1173>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Identifier, T>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_11a49::<Expression, T>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_4f5ad::<BlockStatement, T>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_df1ef<T: Copy>(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_ForEachStatementList_Lambda<Builder_StatementSlots_Lambda>>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_65397::<Identifier, T>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_c507d::<Expression, T>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_65397::<BlockStatement, T>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_fe393<T: Copy>(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2158>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_67685::<Identifier, T>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_43f6d::<Expression, T>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_67685::<BlockStatement, T>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_4f9cd<T: Copy>(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<ParallelWalk_Lambda_277<T>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_7761d::<Identifier, T>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_62d03::<Expression, T>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_7761d::<BlockStatement, T>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_1f895<T: Copy>(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Uses_Lambda>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_c08fb::<Identifier, T>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_89cfd::<Expression, T>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_c08fb::<BlockStatement, T>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_e1070(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_209>,
) {
    detail_VisitSlot_T_Lambda_ref_19_e378f::<Identifier>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_be82d::<Expression>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_e378f::<BlockStatement>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_d5478(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<Renumber_Lambda>,
) {
    detail_VisitSlot_T_Lambda_ref_19_e7189::<Identifier>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_68077::<Expression>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_e7189::<BlockStatement>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_6b2d7<T: Copy>(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_ForEachStatementList_Lambda<Builder_SlotOf_Lambda>>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_fbf61::<Identifier, T>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_014c7::<Expression, T>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_fbf61::<BlockStatement, T>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_865a3<T: Copy>(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_Collect_Lambda>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_41d25::<Identifier, T>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_85d99::<Expression, T>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_41d25::<BlockStatement, T>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_56c75<T: Copy>(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<ParallelWalk_Lambda_278<T>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_2f73b::<Identifier, T>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_9ee97::<Expression, T>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_2f73b::<BlockStatement, T>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_48aec(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<DumpTree_Lambda>,
) {
    detail_VisitSlot_T_Lambda_ref_19_68737::<Identifier>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_ee729::<Expression>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_68737::<BlockStatement>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_1dd27<T: Copy>(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2199>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_bc547::<Identifier, T>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_1141b::<Expression, T>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_bc547::<BlockStatement, T>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_cce9c(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_161>,
) {
    detail_VisitSlot_T_Lambda_ref_19_1668d::<Identifier>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_8bac5::<Expression>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_1668d::<BlockStatement>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_10755<T: Copy>(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_MemberSlots_Lambda>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_dafe7::<Identifier, T>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_ab9b9::<Expression, T>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_dafe7::<BlockStatement, T>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_8d79e(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_171>,
) {
    detail_VisitSlot_T_Lambda_ref_19_473ed::<Identifier>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_c2dbb::<Expression>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_473ed::<BlockStatement>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_056ab<T: Copy>(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, ScopeBuilder_FillMissingScopes_Lambda>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_80bdb::<Identifier, T>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_89815::<Expression, T>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_80bdb::<BlockStatement, T>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_7363d<T: Copy>(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_ForEachStatementList_Lambda<Builder_InsertionSlots_Lambda>>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Identifier, T>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_61fb5::<Expression, T>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_cfbc9::<BlockStatement, T>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_bb299<T: Copy>(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Mentions_Lambda>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_fdd17::<Identifier, T>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_17a17::<Expression, T>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_fdd17::<BlockStatement, T>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_866a3<T: Copy>(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2246>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Identifier, T>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_5219f::<Expression, T>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_cfd3f::<BlockStatement, T>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_b6a47<T: Copy>(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2151>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_01691::<Identifier, T>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_dd05d::<Expression, T>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_01691::<BlockStatement, T>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_3f6fd<T: Copy>(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_BuildParentMap_Lambda>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_993f7::<Identifier, T>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_ada61::<Expression, T>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_993f7::<BlockStatement, T>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_ee47d<T: Copy>(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Anchor_Lambda>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_4f73b::<Identifier, T>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_c079f::<Expression, T>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_4f73b::<BlockStatement, T>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_02707(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_196>,
) {
    detail_VisitSlot_T_Lambda_ref_19_16271::<Identifier>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_aca95::<Expression>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_16271::<BlockStatement>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_5f75f<T: Copy>(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, UsesPrivateNameOfEnclosingClass_Lambda>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_4b39f::<Identifier, T>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_de8dd::<Expression, T>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_4b39f::<BlockStatement, T>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_3448b<T: Copy>(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, GeneratedKinds_Lambda>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_2ec35::<Identifier, T>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_1a839::<Expression, T>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_2ec35::<BlockStatement, T>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_889b7<T: Copy>(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Tree_FindNode_Lambda>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_7fd25::<Identifier, T>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_9878f::<Expression, T>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_7fd25::<BlockStatement, T>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_a8b9a(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_191>,
) {
    detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Identifier>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_08b79::<Expression>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_d7bb7::<BlockStatement>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_97423(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_204>,
) {
    detail_VisitSlot_T_Lambda_ref_19_15cc5::<Identifier>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_a2ff9::<Expression>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_15cc5::<BlockStatement>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_d116d<T: Copy>(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2224>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_09807::<Identifier, T>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_9403d::<Expression, T>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_09807::<BlockStatement, T>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_ba5c1<T: Copy>(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, CountNodes_Lambda>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_d1d03::<Identifier, T>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_db335::<Expression, T>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_d1d03::<BlockStatement, T>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_9baf8(
    fn_: *mut FunctionData,
    f: *mut ForEachChild_Lambda_742<ScopeBuilder_FillMissingScopes_Lambda_call_Lambda>,
) {
    detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Identifier>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_bc957::<Expression>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_9b6b9::<BlockStatement>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_7d725(
    fn_: *mut FunctionData,
    f: *mut Tree_CloneImpl_Lambda,
) {
    detail_VisitSlot_T_Lambda_ref_19_d75df::<Identifier>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_52f21::<Expression>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_d75df::<BlockStatement>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_c9ab9(
    fn_: *mut FunctionData,
    f: *mut Walk_Lambda_100<ExpressionSimplifier_CollectSlots_Lambda_853>,
) {
    detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Identifier>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_31f79::<Expression>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_e1c0b::<BlockStatement>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_353ae(
    fn_: *mut FunctionData,
    f: *mut Walk_Lambda_100<CollectStatementLists_Lambda>,
) {
    detail_VisitSlot_T_Lambda_ref_19_5d465::<Identifier>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_b113d::<Expression>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_5d465::<BlockStatement>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_735c7(
    fn_: *mut FunctionData,
    f: *mut Walk_Lambda_100<ListTrimmer_Reduce_Lambda>,
) {
    detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Identifier>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_8a871::<Expression>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_1ebbb::<BlockStatement>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_d338b(
    fn_: *mut FunctionData,
    f: *mut Walk_Lambda_100<DataflowReducer_Parts_Lambda_342>,
) {
    detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Identifier>(&raw mut (*fn_).name, f);
    detail_VisitList_T_Lambda_ref_27_6e3b9::<Expression>(&raw mut (*fn_).params, f);
    detail_VisitSlot_T_Lambda_ref_19_e6ef5::<BlockStatement>(&raw mut (*fn_).body, f);
    detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_5076c(
    cls: *mut ClassData,
    f: *mut Builder_Replace_Lambda,
) {
    detail_VisitSlot_T_Lambda_ref_19_577bf::<Identifier>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_577bf::<ClassBody>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_e716c(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<Builder_BuildParentMap_Lambda_call_Lambda>,
) {
    detail_VisitSlot_T_Lambda_ref_19_4d951::<Identifier>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_4d951::<ClassBody>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_ClassData_ptr_Lambda_ref_43_6fd43<T: Copy>(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_ValueExpressions_Lambda>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_81f51::<Identifier, T>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_81f51::<ClassBody, T>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_ClassData_ptr_Lambda_ref_43_a75a7<T: Copy>(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_EscapingBindings_Lambda_1173>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Identifier, T>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_4f5ad::<ClassBody, T>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_ClassData_ptr_Lambda_ref_43_ec235<T: Copy>(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_ForEachStatementList_Lambda<Builder_StatementSlots_Lambda>>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_65397::<Identifier, T>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_65397::<ClassBody, T>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_ClassData_ptr_Lambda_ref_43_1af25<T: Copy>(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2158>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_67685::<Identifier, T>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_67685::<ClassBody, T>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_ClassData_ptr_Lambda_ref_43_c557f<T: Copy>(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<ParallelWalk_Lambda_277<T>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_7761d::<Identifier, T>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_7761d::<ClassBody, T>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_ClassData_ptr_Lambda_ref_43_c2b51<T: Copy>(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Uses_Lambda>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_c08fb::<Identifier, T>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_c08fb::<ClassBody, T>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_ae8e8(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_209>,
) {
    detail_VisitSlot_T_Lambda_ref_19_e378f::<Identifier>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_e378f::<ClassBody>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_3a870(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<Renumber_Lambda>,
) {
    detail_VisitSlot_T_Lambda_ref_19_e7189::<Identifier>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_e7189::<ClassBody>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_ClassData_ptr_Lambda_ref_43_c3e5d<T: Copy>(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_ForEachStatementList_Lambda<Builder_SlotOf_Lambda>>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_fbf61::<Identifier, T>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_fbf61::<ClassBody, T>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_ClassData_ptr_Lambda_ref_43_19167<T: Copy>(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_Collect_Lambda>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_41d25::<Identifier, T>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_41d25::<ClassBody, T>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_ClassData_ptr_Lambda_ref_43_1b9e7<T: Copy>(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<ParallelWalk_Lambda_278<T>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_2f73b::<Identifier, T>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_2f73b::<ClassBody, T>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_26c43(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<DumpTree_Lambda>,
) {
    detail_VisitSlot_T_Lambda_ref_19_68737::<Identifier>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_68737::<ClassBody>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_ClassData_ptr_Lambda_ref_43_66d55<T: Copy>(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2199>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_bc547::<Identifier, T>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_bc547::<ClassBody, T>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_40ce6(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_161>,
) {
    detail_VisitSlot_T_Lambda_ref_19_1668d::<Identifier>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_1668d::<ClassBody>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_ClassData_ptr_Lambda_ref_43_e6267<T: Copy>(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_MemberSlots_Lambda>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_dafe7::<Identifier, T>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_dafe7::<ClassBody, T>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_4a837(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_171>,
) {
    detail_VisitSlot_T_Lambda_ref_19_473ed::<Identifier>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_473ed::<ClassBody>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_ClassData_ptr_Lambda_ref_43_dc1c1<T: Copy>(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, ScopeBuilder_FillMissingScopes_Lambda>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_80bdb::<Identifier, T>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_80bdb::<ClassBody, T>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_ClassData_ptr_Lambda_ref_43_56a85<T: Copy>(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_ForEachStatementList_Lambda<Builder_InsertionSlots_Lambda>>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Identifier, T>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_cfbc9::<ClassBody, T>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_ClassData_ptr_Lambda_ref_43_e2e25<T: Copy>(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Mentions_Lambda>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_fdd17::<Identifier, T>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_fdd17::<ClassBody, T>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_ClassData_ptr_Lambda_ref_43_fa3e7<T: Copy>(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2246>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Identifier, T>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_cfd3f::<ClassBody, T>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_ClassData_ptr_Lambda_ref_43_cf3c9<T: Copy>(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2151>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_01691::<Identifier, T>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_01691::<ClassBody, T>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_ClassData_ptr_Lambda_ref_43_d0c23<T: Copy>(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_BuildParentMap_Lambda>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_993f7::<Identifier, T>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_993f7::<ClassBody, T>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_ClassData_ptr_Lambda_ref_43_1cc45<T: Copy>(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Anchor_Lambda>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_4f73b::<Identifier, T>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_4f73b::<ClassBody, T>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_d5d64(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_196>,
) {
    detail_VisitSlot_T_Lambda_ref_19_16271::<Identifier>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_16271::<ClassBody>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_ClassData_ptr_Lambda_ref_43_7f447<T: Copy>(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, UsesPrivateNameOfEnclosingClass_Lambda>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_4b39f::<Identifier, T>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_4b39f::<ClassBody, T>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_ClassData_ptr_Lambda_ref_43_6b7b1<T: Copy>(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, GeneratedKinds_Lambda>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_2ec35::<Identifier, T>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_2ec35::<ClassBody, T>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_ClassData_ptr_Lambda_ref_43_ae50b<T: Copy>(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Tree_FindNode_Lambda>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_7fd25::<Identifier, T>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_7fd25::<ClassBody, T>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_c5dae(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_191>,
) {
    detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Identifier>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_d7bb7::<ClassBody>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_749c3(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_204>,
) {
    detail_VisitSlot_T_Lambda_ref_19_15cc5::<Identifier>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_15cc5::<ClassBody>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_ClassData_ptr_Lambda_ref_43_87037<T: Copy>(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2224>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_09807::<Identifier, T>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_09807::<ClassBody, T>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_ClassData_ptr_Lambda_ref_43_f3a2f<T: Copy>(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, CountNodes_Lambda>>,
) {
    detail_VisitSlot_T_Lambda_ref_19_d1d03::<Identifier, T>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_d1d03::<ClassBody, T>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_219e0(
    cls: *mut ClassData,
    f: *mut ForEachChild_Lambda_742<ScopeBuilder_FillMissingScopes_Lambda_call_Lambda>,
) {
    detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Identifier>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_9b6b9::<ClassBody>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_89a32(
    cls: *mut ClassData,
    f: *mut Tree_CloneImpl_Lambda,
) {
    detail_VisitSlot_T_Lambda_ref_19_d75df::<Identifier>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_d75df::<ClassBody>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_62a87(
    cls: *mut ClassData,
    f: *mut Walk_Lambda_100<ExpressionSimplifier_CollectSlots_Lambda_853>,
) {
    detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Identifier>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_e1c0b::<ClassBody>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_c10df(
    cls: *mut ClassData,
    f: *mut Walk_Lambda_100<CollectStatementLists_Lambda>,
) {
    detail_VisitSlot_T_Lambda_ref_19_5d465::<Identifier>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_5d465::<ClassBody>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_d0f8b(
    cls: *mut ClassData,
    f: *mut Walk_Lambda_100<ListTrimmer_Reduce_Lambda>,
) {
    detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Identifier>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_1ebbb::<ClassBody>(&raw mut (*cls).body, f);
}

#[inline]
pub unsafe fn detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_01faf(
    cls: *mut ClassData,
    f: *mut Walk_Lambda_100<DataflowReducer_Parts_Lambda_342>,
) {
    detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Identifier>(&raw mut (*cls).name, f);
    detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*cls).super_class, f);
    detail_VisitSlot_T_Lambda_ref_19_e6ef5::<ClassBody>(&raw mut (*cls).body, f);
}

/// Calls `f(Node**)` for every child slot of `node`, in source order. Slots may
/// hold nullptr (optional children, array holes); they are still visited so
/// that callers can fill them. The callback may replace the slot's content.
pub unsafe fn fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_71bb0(
    node: *mut Node,
    f: *mut Builder_Replace_Lambda,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_60f97::<Statement>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_60f97::<Statement>(&raw mut (*Node::Cast::<BlockStatement>(node)).body, f);
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Identifier>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Identifier>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Identifier>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Statement>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Statement>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_60f97::<SwitchCase>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_60f97::<Statement>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<BlockStatement>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<CatchClause>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<BlockStatement>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<BlockStatement>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Statement>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_8d3f1(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_8d3f1(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_8d3f1(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_e69c9(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_60f97::<VariableDeclarator>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_5076c(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_60f97::<Expression>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_52868(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_e69c9(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_e69c9(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_5076c(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_60f97::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_60f97::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_60f97::<Expression>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_577bf::<TemplateElement>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<TemplateLiteral>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_52868(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_60f97::<Expression>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_60f97::<Expression>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_52868(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<FunctionExpression>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_577bf::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_60f97::<Statement>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_dc908(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<Builder_BuildParentMap_Lambda_call_Lambda>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_51769::<Statement>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_51769::<Statement>(&raw mut (*Node::Cast::<BlockStatement>(node)).body, f);
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Identifier>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Identifier>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Identifier>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Statement>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Statement>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_51769::<SwitchCase>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_51769::<Statement>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<BlockStatement>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<CatchClause>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<BlockStatement>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<BlockStatement>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Statement>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_81d2a(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_81d2a(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_81d2a(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_daf4f(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_51769::<VariableDeclarator>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_e716c(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_51769::<Expression>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_67faa(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_daf4f(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_daf4f(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_e716c(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_51769::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_51769::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_51769::<Expression>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_4d951::<TemplateElement>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<TemplateLiteral>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_67faa(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_51769::<Expression>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_51769::<Expression>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_67faa(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<FunctionExpression>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_4d951::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_51769::<Statement>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_11919<T: Copy>(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_ValueExpressions_Lambda>>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_4ce4b::<Statement, T>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_4ce4b::<Statement, T>(
                &raw mut (*Node::Cast::<BlockStatement>(node)).body,
                f,
            );
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Identifier, T>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Identifier, T>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Identifier, T>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Statement, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Statement, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_4ce4b::<SwitchCase, T>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_4ce4b::<Statement, T>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<BlockStatement, T>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<CatchClause, T>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<BlockStatement, T>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<BlockStatement, T>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Statement, T>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_a7c2d::<T>(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_a7c2d::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_a7c2d::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_12659::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_4ce4b::<VariableDeclarator, T>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_6fd43::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_4ce4b::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_e1b23::<T>(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_12659::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_12659::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_6fd43::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_4ce4b::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_4ce4b::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_4ce4b::<Expression, T>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_81f51::<TemplateElement, T>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<TemplateLiteral, T>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_e1b23::<T>(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_4ce4b::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_4ce4b::<Expression, T>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_e1b23::<T>(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<FunctionExpression, T>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_81f51::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_4ce4b::<Statement, T>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_ab607<T: Copy>(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_EscapingBindings_Lambda_1173>>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_11a49::<Statement, T>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_11a49::<Statement, T>(
                &raw mut (*Node::Cast::<BlockStatement>(node)).body,
                f,
            );
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Identifier, T>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Identifier, T>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Identifier, T>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Statement, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Statement, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_11a49::<SwitchCase, T>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_11a49::<Statement, T>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<BlockStatement, T>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<CatchClause, T>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<BlockStatement, T>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<BlockStatement, T>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Statement, T>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_f5da9::<T>(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_f5da9::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_f5da9::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_0bef9::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_11a49::<VariableDeclarator, T>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_a75a7::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_11a49::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_7cdc3::<T>(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_0bef9::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_0bef9::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_a75a7::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_11a49::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_11a49::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_11a49::<Expression, T>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_4f5ad::<TemplateElement, T>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<TemplateLiteral, T>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_7cdc3::<T>(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_11a49::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_11a49::<Expression, T>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_7cdc3::<T>(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<FunctionExpression, T>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_4f5ad::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_11a49::<Statement, T>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_d113f<T: Copy>(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_ForEachStatementList_Lambda<Builder_StatementSlots_Lambda>>>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_c507d::<Statement, T>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_c507d::<Statement, T>(
                &raw mut (*Node::Cast::<BlockStatement>(node)).body,
                f,
            );
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Identifier, T>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_65397::<Identifier, T>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_65397::<Identifier, T>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Statement, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Statement, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_c507d::<SwitchCase, T>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_c507d::<Statement, T>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_65397::<BlockStatement, T>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_65397::<CatchClause, T>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_65397::<BlockStatement, T>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_65397::<BlockStatement, T>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Statement, T>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_e1431::<T>(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_e1431::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_e1431::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_df1ef::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_c507d::<VariableDeclarator, T>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_ec235::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_c507d::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_c6c3b::<T>(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_df1ef::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_df1ef::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_ec235::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_c507d::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_c507d::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_c507d::<Expression, T>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_65397::<TemplateElement, T>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_65397::<TemplateLiteral, T>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_c6c3b::<T>(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_c507d::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_c507d::<Expression, T>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_c6c3b::<T>(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_65397::<FunctionExpression, T>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_65397::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_c507d::<Statement, T>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_4f301<T: Copy>(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2158>>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_43f6d::<Statement, T>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_43f6d::<Statement, T>(
                &raw mut (*Node::Cast::<BlockStatement>(node)).body,
                f,
            );
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Identifier, T>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_67685::<Identifier, T>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_67685::<Identifier, T>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Statement, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Statement, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_43f6d::<SwitchCase, T>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_43f6d::<Statement, T>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_67685::<BlockStatement, T>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_67685::<CatchClause, T>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_67685::<BlockStatement, T>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_67685::<BlockStatement, T>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Statement, T>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_d3801::<T>(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_d3801::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_d3801::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_fe393::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_43f6d::<VariableDeclarator, T>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_1af25::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_43f6d::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_b9793::<T>(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_fe393::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_fe393::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_1af25::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_43f6d::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_43f6d::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_43f6d::<Expression, T>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_67685::<TemplateElement, T>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_67685::<TemplateLiteral, T>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_b9793::<T>(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_43f6d::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_43f6d::<Expression, T>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_b9793::<T>(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_67685::<FunctionExpression, T>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_67685::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_43f6d::<Statement, T>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_63b47<T: Copy>(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<ParallelWalk_Lambda_277<T>>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_62d03::<Statement, T>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_62d03::<Statement, T>(
                &raw mut (*Node::Cast::<BlockStatement>(node)).body,
                f,
            );
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Identifier, T>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Identifier, T>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Identifier, T>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Statement, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Statement, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_62d03::<SwitchCase, T>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_62d03::<Statement, T>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<BlockStatement, T>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<CatchClause, T>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<BlockStatement, T>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<BlockStatement, T>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Statement, T>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_b8673::<T>(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_b8673::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_b8673::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_4f9cd::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_62d03::<VariableDeclarator, T>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_c557f::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_62d03::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_97cdb::<T>(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_4f9cd::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_4f9cd::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_c557f::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_62d03::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_62d03::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_62d03::<Expression, T>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_7761d::<TemplateElement, T>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<TemplateLiteral, T>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_97cdb::<T>(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_62d03::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_62d03::<Expression, T>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_97cdb::<T>(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<FunctionExpression, T>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_7761d::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_62d03::<Statement, T>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_7bf55<T: Copy>(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Uses_Lambda>>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_89cfd::<Statement, T>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_89cfd::<Statement, T>(
                &raw mut (*Node::Cast::<BlockStatement>(node)).body,
                f,
            );
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Identifier, T>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Identifier, T>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Identifier, T>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Statement, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Statement, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_89cfd::<SwitchCase, T>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_89cfd::<Statement, T>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<BlockStatement, T>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<CatchClause, T>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<BlockStatement, T>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<BlockStatement, T>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Statement, T>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_579c5::<T>(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_579c5::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_579c5::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_1f895::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_89cfd::<VariableDeclarator, T>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_c2b51::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_89cfd::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_7976f::<T>(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_1f895::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_1f895::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_c2b51::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_89cfd::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_89cfd::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_89cfd::<Expression, T>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_c08fb::<TemplateElement, T>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<TemplateLiteral, T>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_7976f::<T>(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_89cfd::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_89cfd::<Expression, T>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_7976f::<T>(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<FunctionExpression, T>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_c08fb::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_89cfd::<Statement, T>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_7df8a(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_209>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_be82d::<Statement>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_be82d::<Statement>(&raw mut (*Node::Cast::<BlockStatement>(node)).body, f);
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Identifier>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Identifier>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Identifier>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Statement>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Statement>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_be82d::<SwitchCase>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_be82d::<Statement>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<BlockStatement>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<CatchClause>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<BlockStatement>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<BlockStatement>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Statement>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_99a14(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_99a14(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_99a14(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_e1070(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_be82d::<VariableDeclarator>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_ae8e8(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_be82d::<Expression>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_b05ed(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_e1070(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_e1070(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_ae8e8(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_be82d::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_be82d::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_be82d::<Expression>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_e378f::<TemplateElement>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<TemplateLiteral>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_b05ed(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_be82d::<Expression>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_be82d::<Expression>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_b05ed(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<FunctionExpression>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_e378f::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_be82d::<Statement>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_70525(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<Renumber_Lambda>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_68077::<Statement>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_68077::<Statement>(&raw mut (*Node::Cast::<BlockStatement>(node)).body, f);
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Identifier>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Identifier>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Identifier>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Statement>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Statement>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_68077::<SwitchCase>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_68077::<Statement>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<BlockStatement>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<CatchClause>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<BlockStatement>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<BlockStatement>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Statement>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_efdcd(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_efdcd(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_efdcd(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_d5478(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_68077::<VariableDeclarator>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_3a870(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_68077::<Expression>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_dde55(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_d5478(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_d5478(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_3a870(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_68077::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_68077::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_68077::<Expression>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_e7189::<TemplateElement>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<TemplateLiteral>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_dde55(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_68077::<Expression>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_68077::<Expression>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_dde55(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<FunctionExpression>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_e7189::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_68077::<Statement>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_e0eb9<T: Copy>(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_ForEachStatementList_Lambda<Builder_SlotOf_Lambda>>>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_014c7::<Statement, T>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_014c7::<Statement, T>(
                &raw mut (*Node::Cast::<BlockStatement>(node)).body,
                f,
            );
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Identifier, T>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Identifier, T>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Identifier, T>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Statement, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Statement, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_014c7::<SwitchCase, T>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_014c7::<Statement, T>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<BlockStatement, T>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<CatchClause, T>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<BlockStatement, T>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<BlockStatement, T>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Statement, T>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_dac4d::<T>(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_dac4d::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_dac4d::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_6b2d7::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_014c7::<VariableDeclarator, T>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_c3e5d::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_014c7::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_a8f8b::<T>(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_6b2d7::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_6b2d7::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_c3e5d::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_014c7::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_014c7::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_014c7::<Expression, T>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_fbf61::<TemplateElement, T>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<TemplateLiteral, T>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_a8f8b::<T>(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_014c7::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_014c7::<Expression, T>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_a8f8b::<T>(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<FunctionExpression, T>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_fbf61::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_014c7::<Statement, T>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_d1777<T: Copy>(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_Collect_Lambda>>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_85d99::<Statement, T>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_85d99::<Statement, T>(
                &raw mut (*Node::Cast::<BlockStatement>(node)).body,
                f,
            );
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Identifier, T>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Identifier, T>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Identifier, T>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Statement, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Statement, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_85d99::<SwitchCase, T>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_85d99::<Statement, T>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<BlockStatement, T>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<CatchClause, T>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<BlockStatement, T>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<BlockStatement, T>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Statement, T>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_48e91::<T>(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_48e91::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_48e91::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_865a3::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_85d99::<VariableDeclarator, T>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_19167::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_85d99::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_efbe5::<T>(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_865a3::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_865a3::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_19167::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_85d99::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_85d99::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_85d99::<Expression, T>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_41d25::<TemplateElement, T>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<TemplateLiteral, T>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_efbe5::<T>(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_85d99::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_85d99::<Expression, T>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_efbe5::<T>(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<FunctionExpression, T>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_41d25::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_85d99::<Statement, T>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_9e76b<T: Copy>(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<ParallelWalk_Lambda_278<T>>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_9ee97::<Statement, T>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_9ee97::<Statement, T>(
                &raw mut (*Node::Cast::<BlockStatement>(node)).body,
                f,
            );
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Identifier, T>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Identifier, T>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Identifier, T>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Statement, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Statement, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_9ee97::<SwitchCase, T>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_9ee97::<Statement, T>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<BlockStatement, T>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<CatchClause, T>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<BlockStatement, T>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<BlockStatement, T>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Statement, T>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_982dd::<T>(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_982dd::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_982dd::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_56c75::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_9ee97::<VariableDeclarator, T>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_1b9e7::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_9ee97::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_11ba5::<T>(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_56c75::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_56c75::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_1b9e7::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_9ee97::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_9ee97::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_9ee97::<Expression, T>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_2f73b::<TemplateElement, T>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<TemplateLiteral, T>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_11ba5::<T>(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_9ee97::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_9ee97::<Expression, T>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_11ba5::<T>(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<FunctionExpression, T>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_2f73b::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_9ee97::<Statement, T>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_48c07(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<DumpTree_Lambda>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_ee729::<Statement>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_ee729::<Statement>(&raw mut (*Node::Cast::<BlockStatement>(node)).body, f);
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Identifier>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_68737::<Identifier>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_68737::<Identifier>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Statement>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Statement>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_ee729::<SwitchCase>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_ee729::<Statement>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_68737::<BlockStatement>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_68737::<CatchClause>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_68737::<BlockStatement>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_68737::<BlockStatement>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Statement>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_e383a(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_e383a(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_e383a(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_48aec(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_ee729::<VariableDeclarator>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_26c43(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_ee729::<Expression>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_3e505(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_48aec(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_48aec(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_26c43(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_ee729::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_ee729::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_ee729::<Expression>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_68737::<TemplateElement>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_68737::<TemplateLiteral>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_3e505(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_ee729::<Expression>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_ee729::<Expression>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_3e505(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_68737::<FunctionExpression>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_68737::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_ee729::<Statement>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_197cb<T: Copy>(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2199>>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_1141b::<Statement, T>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_1141b::<Statement, T>(
                &raw mut (*Node::Cast::<BlockStatement>(node)).body,
                f,
            );
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Identifier, T>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Identifier, T>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Identifier, T>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Statement, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Statement, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_1141b::<SwitchCase, T>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_1141b::<Statement, T>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<BlockStatement, T>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<CatchClause, T>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<BlockStatement, T>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<BlockStatement, T>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Statement, T>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_9f96f::<T>(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_9f96f::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_9f96f::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_1dd27::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_1141b::<VariableDeclarator, T>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_66d55::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_1141b::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_b1929::<T>(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_1dd27::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_1dd27::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_66d55::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_1141b::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_1141b::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_1141b::<Expression, T>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_bc547::<TemplateElement, T>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<TemplateLiteral, T>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_b1929::<T>(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_1141b::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_1141b::<Expression, T>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_b1929::<T>(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<FunctionExpression, T>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_bc547::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_1141b::<Statement, T>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_66b52(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_161>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_8bac5::<Statement>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_8bac5::<Statement>(&raw mut (*Node::Cast::<BlockStatement>(node)).body, f);
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Identifier>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Identifier>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Identifier>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Statement>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Statement>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_8bac5::<SwitchCase>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_8bac5::<Statement>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<BlockStatement>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<CatchClause>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<BlockStatement>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<BlockStatement>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Statement>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_37fe9(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_37fe9(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_37fe9(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_cce9c(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_8bac5::<VariableDeclarator>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_40ce6(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_8bac5::<Expression>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_22182(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_cce9c(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_cce9c(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_40ce6(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_8bac5::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_8bac5::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_8bac5::<Expression>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_1668d::<TemplateElement>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<TemplateLiteral>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_22182(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_8bac5::<Expression>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_8bac5::<Expression>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_22182(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<FunctionExpression>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_1668d::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_8bac5::<Statement>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_7df8b<T: Copy>(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_MemberSlots_Lambda>>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_ab9b9::<Statement, T>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_ab9b9::<Statement, T>(
                &raw mut (*Node::Cast::<BlockStatement>(node)).body,
                f,
            );
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Identifier, T>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Identifier, T>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Identifier, T>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Statement, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Statement, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_ab9b9::<SwitchCase, T>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_ab9b9::<Statement, T>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<BlockStatement, T>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<CatchClause, T>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<BlockStatement, T>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<BlockStatement, T>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Statement, T>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_ed1e1::<T>(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_ed1e1::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_ed1e1::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_10755::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_ab9b9::<VariableDeclarator, T>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_e6267::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_ab9b9::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_6b269::<T>(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_10755::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_10755::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_e6267::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_ab9b9::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_ab9b9::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_ab9b9::<Expression, T>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_dafe7::<TemplateElement, T>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<TemplateLiteral, T>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_6b269::<T>(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_ab9b9::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_ab9b9::<Expression, T>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_6b269::<T>(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<FunctionExpression, T>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_dafe7::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_ab9b9::<Statement, T>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_b487f(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_171>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_c2dbb::<Statement>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_c2dbb::<Statement>(&raw mut (*Node::Cast::<BlockStatement>(node)).body, f);
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Identifier>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Identifier>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Identifier>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Statement>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Statement>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_c2dbb::<SwitchCase>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_c2dbb::<Statement>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<BlockStatement>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<CatchClause>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<BlockStatement>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<BlockStatement>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Statement>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_0b156(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_0b156(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_0b156(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_8d79e(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_c2dbb::<VariableDeclarator>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_4a837(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_c2dbb::<Expression>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_be626(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_8d79e(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_8d79e(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_4a837(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_c2dbb::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_c2dbb::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_c2dbb::<Expression>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_473ed::<TemplateElement>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<TemplateLiteral>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_be626(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_c2dbb::<Expression>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_c2dbb::<Expression>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_be626(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<FunctionExpression>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_473ed::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_c2dbb::<Statement>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_5752f<T: Copy>(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, ScopeBuilder_FillMissingScopes_Lambda>>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_89815::<Statement, T>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_89815::<Statement, T>(
                &raw mut (*Node::Cast::<BlockStatement>(node)).body,
                f,
            );
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Identifier, T>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Identifier, T>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Identifier, T>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Statement, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Statement, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_89815::<SwitchCase, T>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_89815::<Statement, T>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<BlockStatement, T>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<CatchClause, T>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<BlockStatement, T>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<BlockStatement, T>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Statement, T>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_1bf1d::<T>(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_1bf1d::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_1bf1d::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_056ab::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_89815::<VariableDeclarator, T>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_dc1c1::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_89815::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_7aea9::<T>(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_056ab::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_056ab::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_dc1c1::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_89815::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_89815::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_89815::<Expression, T>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_80bdb::<TemplateElement, T>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<TemplateLiteral, T>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_7aea9::<T>(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_89815::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_89815::<Expression, T>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_7aea9::<T>(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<FunctionExpression, T>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_80bdb::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_89815::<Statement, T>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_32497<T: Copy>(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_ForEachStatementList_Lambda<Builder_InsertionSlots_Lambda>>>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_61fb5::<Statement, T>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_61fb5::<Statement, T>(
                &raw mut (*Node::Cast::<BlockStatement>(node)).body,
                f,
            );
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Identifier, T>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Identifier, T>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Identifier, T>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Statement, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Statement, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_61fb5::<SwitchCase, T>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_61fb5::<Statement, T>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<BlockStatement, T>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<CatchClause, T>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<BlockStatement, T>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<BlockStatement, T>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Statement, T>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_75d31::<T>(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_75d31::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_75d31::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_7363d::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_61fb5::<VariableDeclarator, T>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_56a85::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_61fb5::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_6cac5::<T>(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_7363d::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_7363d::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_56a85::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_61fb5::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_61fb5::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_61fb5::<Expression, T>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_cfbc9::<TemplateElement, T>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<TemplateLiteral, T>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_6cac5::<T>(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_61fb5::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_61fb5::<Expression, T>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_6cac5::<T>(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<FunctionExpression, T>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_cfbc9::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_61fb5::<Statement, T>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_19703<T: Copy>(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Mentions_Lambda>>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_17a17::<Statement, T>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_17a17::<Statement, T>(
                &raw mut (*Node::Cast::<BlockStatement>(node)).body,
                f,
            );
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Identifier, T>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Identifier, T>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Identifier, T>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Statement, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Statement, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_17a17::<SwitchCase, T>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_17a17::<Statement, T>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<BlockStatement, T>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<CatchClause, T>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<BlockStatement, T>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<BlockStatement, T>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Statement, T>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_daac7::<T>(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_daac7::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_daac7::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_bb299::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_17a17::<VariableDeclarator, T>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_e2e25::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_17a17::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_96443::<T>(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_bb299::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_bb299::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_e2e25::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_17a17::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_17a17::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_17a17::<Expression, T>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_fdd17::<TemplateElement, T>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<TemplateLiteral, T>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_96443::<T>(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_17a17::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_17a17::<Expression, T>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_96443::<T>(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<FunctionExpression, T>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_fdd17::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_17a17::<Statement, T>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_9c9a5<T: Copy>(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2246>>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_5219f::<Statement, T>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_5219f::<Statement, T>(
                &raw mut (*Node::Cast::<BlockStatement>(node)).body,
                f,
            );
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Identifier, T>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Identifier, T>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Identifier, T>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Statement, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Statement, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_5219f::<SwitchCase, T>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_5219f::<Statement, T>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<BlockStatement, T>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<CatchClause, T>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<BlockStatement, T>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<BlockStatement, T>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Statement, T>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_005f7::<T>(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_005f7::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_005f7::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_866a3::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_5219f::<VariableDeclarator, T>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_fa3e7::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_5219f::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_d53f3::<T>(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_866a3::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_866a3::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_fa3e7::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_5219f::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_5219f::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_5219f::<Expression, T>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_cfd3f::<TemplateElement, T>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<TemplateLiteral, T>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_d53f3::<T>(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_5219f::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_5219f::<Expression, T>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_d53f3::<T>(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<FunctionExpression, T>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_cfd3f::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_5219f::<Statement, T>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_f03e5<T: Copy>(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2151>>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_dd05d::<Statement, T>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_dd05d::<Statement, T>(
                &raw mut (*Node::Cast::<BlockStatement>(node)).body,
                f,
            );
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Identifier, T>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_01691::<Identifier, T>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_01691::<Identifier, T>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Statement, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Statement, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_dd05d::<SwitchCase, T>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_dd05d::<Statement, T>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_01691::<BlockStatement, T>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_01691::<CatchClause, T>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_01691::<BlockStatement, T>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_01691::<BlockStatement, T>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Statement, T>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_0bc13::<T>(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_0bc13::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_0bc13::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_b6a47::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_dd05d::<VariableDeclarator, T>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_cf3c9::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_dd05d::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_df4ab::<T>(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_b6a47::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_b6a47::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_cf3c9::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_dd05d::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_dd05d::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_dd05d::<Expression, T>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_01691::<TemplateElement, T>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_01691::<TemplateLiteral, T>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_df4ab::<T>(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_dd05d::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_dd05d::<Expression, T>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_df4ab::<T>(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_01691::<FunctionExpression, T>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_01691::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_dd05d::<Statement, T>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_2f91d<T: Copy>(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Builder_BuildParentMap_Lambda>>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_ada61::<Statement, T>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_ada61::<Statement, T>(
                &raw mut (*Node::Cast::<BlockStatement>(node)).body,
                f,
            );
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Identifier, T>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Identifier, T>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Identifier, T>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Statement, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Statement, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_ada61::<SwitchCase, T>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_ada61::<Statement, T>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<BlockStatement, T>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<CatchClause, T>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<BlockStatement, T>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<BlockStatement, T>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Statement, T>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_747b1::<T>(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_747b1::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_747b1::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_3f6fd::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_ada61::<VariableDeclarator, T>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_d0c23::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_ada61::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_96a31::<T>(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_3f6fd::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_3f6fd::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_d0c23::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_ada61::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_ada61::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_ada61::<Expression, T>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_993f7::<TemplateElement, T>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<TemplateLiteral, T>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_96a31::<T>(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_ada61::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_ada61::<Expression, T>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_96a31::<T>(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<FunctionExpression, T>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_993f7::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_ada61::<Statement, T>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_356b3<T: Copy>(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Anchor_Lambda>>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_c079f::<Statement, T>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_c079f::<Statement, T>(
                &raw mut (*Node::Cast::<BlockStatement>(node)).body,
                f,
            );
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Identifier, T>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Identifier, T>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Identifier, T>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Statement, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Statement, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_c079f::<SwitchCase, T>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_c079f::<Statement, T>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<BlockStatement, T>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<CatchClause, T>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<BlockStatement, T>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<BlockStatement, T>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Statement, T>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_43ff1::<T>(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_43ff1::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_43ff1::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_ee47d::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_c079f::<VariableDeclarator, T>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_1cc45::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_c079f::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_c684b::<T>(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_ee47d::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_ee47d::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_1cc45::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_c079f::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_c079f::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_c079f::<Expression, T>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_4f73b::<TemplateElement, T>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<TemplateLiteral, T>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_c684b::<T>(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_c079f::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_c079f::<Expression, T>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_c684b::<T>(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<FunctionExpression, T>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_4f73b::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_c079f::<Statement, T>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_972c6(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_196>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_aca95::<Statement>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_aca95::<Statement>(&raw mut (*Node::Cast::<BlockStatement>(node)).body, f);
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Identifier>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_16271::<Identifier>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_16271::<Identifier>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Statement>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Statement>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_aca95::<SwitchCase>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_aca95::<Statement>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_16271::<BlockStatement>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_16271::<CatchClause>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_16271::<BlockStatement>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_16271::<BlockStatement>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Statement>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_0431f(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_0431f(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_0431f(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_02707(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_aca95::<VariableDeclarator>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_d5d64(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_aca95::<Expression>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_a4852(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_02707(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_02707(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_d5d64(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_aca95::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_aca95::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_aca95::<Expression>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_16271::<TemplateElement>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_16271::<TemplateLiteral>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_a4852(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_aca95::<Expression>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_aca95::<Expression>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_a4852(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_16271::<FunctionExpression>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_16271::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_aca95::<Statement>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_dc0e3<T: Copy>(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, UsesPrivateNameOfEnclosingClass_Lambda>>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_de8dd::<Statement, T>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_de8dd::<Statement, T>(
                &raw mut (*Node::Cast::<BlockStatement>(node)).body,
                f,
            );
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Identifier, T>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Identifier, T>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Identifier, T>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Statement, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Statement, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_de8dd::<SwitchCase, T>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_de8dd::<Statement, T>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<BlockStatement, T>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<CatchClause, T>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<BlockStatement, T>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<BlockStatement, T>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Statement, T>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_b3019::<T>(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_b3019::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_b3019::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_5f75f::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_de8dd::<VariableDeclarator, T>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_7f447::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_de8dd::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_d121f::<T>(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_5f75f::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_5f75f::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_7f447::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_de8dd::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_de8dd::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_de8dd::<Expression, T>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_4b39f::<TemplateElement, T>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<TemplateLiteral, T>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_d121f::<T>(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_de8dd::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_de8dd::<Expression, T>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_d121f::<T>(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<FunctionExpression, T>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_4b39f::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_de8dd::<Statement, T>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_f0a3f<T: Copy>(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, GeneratedKinds_Lambda>>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_1a839::<Statement, T>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_1a839::<Statement, T>(
                &raw mut (*Node::Cast::<BlockStatement>(node)).body,
                f,
            );
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Identifier, T>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Identifier, T>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Identifier, T>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Statement, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Statement, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_1a839::<SwitchCase, T>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_1a839::<Statement, T>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<BlockStatement, T>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<CatchClause, T>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<BlockStatement, T>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<BlockStatement, T>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Statement, T>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_c0683::<T>(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_c0683::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_c0683::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_3448b::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_1a839::<VariableDeclarator, T>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_6b7b1::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_1a839::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_22e43::<T>(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_3448b::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_3448b::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_6b7b1::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_1a839::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_1a839::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_1a839::<Expression, T>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_2ec35::<TemplateElement, T>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<TemplateLiteral, T>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_22e43::<T>(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_1a839::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_1a839::<Expression, T>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_22e43::<T>(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<FunctionExpression, T>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_2ec35::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_1a839::<Statement, T>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_94ee5<T: Copy>(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, Tree_FindNode_Lambda>>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_9878f::<Statement, T>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_9878f::<Statement, T>(
                &raw mut (*Node::Cast::<BlockStatement>(node)).body,
                f,
            );
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Identifier, T>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Identifier, T>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Identifier, T>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Statement, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Statement, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_9878f::<SwitchCase, T>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_9878f::<Statement, T>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<BlockStatement, T>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<CatchClause, T>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<BlockStatement, T>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<BlockStatement, T>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Statement, T>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_11eeb::<T>(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_11eeb::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_11eeb::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_889b7::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_9878f::<VariableDeclarator, T>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_ae50b::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_9878f::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_4f919::<T>(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_889b7::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_889b7::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_ae50b::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_9878f::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_9878f::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_9878f::<Expression, T>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_7fd25::<TemplateElement, T>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<TemplateLiteral, T>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_4f919::<T>(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_9878f::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_9878f::<Expression, T>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_4f919::<T>(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<FunctionExpression, T>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_7fd25::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_9878f::<Statement, T>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_5d9a1(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_191>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_08b79::<Statement>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_08b79::<Statement>(&raw mut (*Node::Cast::<BlockStatement>(node)).body, f);
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Identifier>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Identifier>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Identifier>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Statement>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Statement>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_08b79::<SwitchCase>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_08b79::<Statement>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<BlockStatement>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<CatchClause>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<BlockStatement>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<BlockStatement>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Statement>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_0a446(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_0a446(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_0a446(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_a8b9a(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_08b79::<VariableDeclarator>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_c5dae(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_08b79::<Expression>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_e0c4d(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_a8b9a(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_a8b9a(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_c5dae(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_08b79::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_08b79::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_08b79::<Expression>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_d7bb7::<TemplateElement>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<TemplateLiteral>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_e0c4d(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_08b79::<Expression>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_08b79::<Expression>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_e0c4d(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<FunctionExpression>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_d7bb7::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_08b79::<Statement>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_9994a(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_204>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_a2ff9::<Statement>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_a2ff9::<Statement>(&raw mut (*Node::Cast::<BlockStatement>(node)).body, f);
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Identifier>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Identifier>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Identifier>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Statement>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Statement>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_a2ff9::<SwitchCase>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_a2ff9::<Statement>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<BlockStatement>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<CatchClause>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<BlockStatement>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<BlockStatement>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Statement>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_ee14d(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_ee14d(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_ee14d(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_97423(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_a2ff9::<VariableDeclarator>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_749c3(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_a2ff9::<Expression>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_70255(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_97423(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_97423(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_749c3(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_a2ff9::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_a2ff9::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_a2ff9::<Expression>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_15cc5::<TemplateElement>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<TemplateLiteral>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_70255(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_a2ff9::<Expression>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_a2ff9::<Expression>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_70255(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<FunctionExpression>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_15cc5::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_a2ff9::<Statement>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_f7d13<T: Copy>(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2224>>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_9403d::<Statement, T>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_9403d::<Statement, T>(
                &raw mut (*Node::Cast::<BlockStatement>(node)).body,
                f,
            );
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Identifier, T>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_09807::<Identifier, T>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_09807::<Identifier, T>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Statement, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Statement, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_9403d::<SwitchCase, T>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_9403d::<Statement, T>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_09807::<BlockStatement, T>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_09807::<CatchClause, T>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_09807::<BlockStatement, T>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_09807::<BlockStatement, T>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Statement, T>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_06569::<T>(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_06569::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_06569::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_d116d::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_9403d::<VariableDeclarator, T>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_87037::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_9403d::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_7f065::<T>(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_d116d::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_d116d::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_87037::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_9403d::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_9403d::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_9403d::<Expression, T>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_09807::<TemplateElement, T>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_09807::<TemplateLiteral, T>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_7f065::<T>(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_9403d::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_9403d::<Expression, T>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_7f065::<T>(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_09807::<FunctionExpression, T>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_09807::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_9403d::<Statement, T>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_ae079<T: Copy>(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<Walk_Lambda<T, CountNodes_Lambda>>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_db335::<Statement, T>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_db335::<Statement, T>(
                &raw mut (*Node::Cast::<BlockStatement>(node)).body,
                f,
            );
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Identifier, T>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Identifier, T>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Identifier, T>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Statement, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Statement, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_db335::<SwitchCase, T>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_db335::<Statement, T>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<BlockStatement, T>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<CatchClause, T>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<BlockStatement, T>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<BlockStatement, T>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Statement, T>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_863df::<T>(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_863df::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_ptr_ref_Lambda_ref_19_863df::<T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Statement, T>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_ba5c1::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_db335::<VariableDeclarator, T>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_f3a2f::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_db335::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_7207b::<T>(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_ba5c1::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_FunctionData_ptr_Lambda_ref_35_ba5c1::<T>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_ClassData_ptr_Lambda_ref_43_f3a2f::<T>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_db335::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_db335::<Expression, T>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_db335::<Expression, T>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_d1d03::<TemplateElement, T>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<TemplateLiteral, T>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_7207b::<T>(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_db335::<Expression, T>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_db335::<Expression, T>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_vector_Node_ptr_ref_Lambda_ref_27_7207b::<T>(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<FunctionExpression, T>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_d1d03::<Expression, T>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_db335::<Statement, T>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_79666(
    node: *mut Node,
    f: *mut ForEachChild_Lambda_742<ScopeBuilder_FillMissingScopes_Lambda_call_Lambda>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_bc957::<Statement>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_bc957::<Statement>(&raw mut (*Node::Cast::<BlockStatement>(node)).body, f);
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Identifier>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Identifier>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Identifier>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Statement>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Statement>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_bc957::<SwitchCase>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_bc957::<Statement>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<BlockStatement>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<CatchClause>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<BlockStatement>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<BlockStatement>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Statement>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_63faa(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_63faa(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_63faa(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_9baf8(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_bc957::<VariableDeclarator>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_219e0(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_bc957::<Expression>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_7ffd9(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_9baf8(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_9baf8(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_219e0(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_bc957::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_bc957::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_bc957::<Expression>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_9b6b9::<TemplateElement>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<TemplateLiteral>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_7ffd9(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_bc957::<Expression>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_bc957::<Expression>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_7ffd9(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<FunctionExpression>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_9b6b9::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_bc957::<Statement>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_af14f(
    node: *mut Node,
    f: *mut Tree_CloneImpl_Lambda,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_52f21::<Statement>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_52f21::<Statement>(&raw mut (*Node::Cast::<BlockStatement>(node)).body, f);
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Identifier>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Identifier>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Identifier>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Statement>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Statement>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_52f21::<SwitchCase>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_52f21::<Statement>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<BlockStatement>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<CatchClause>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<BlockStatement>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<BlockStatement>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Statement>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_4d324(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_4d324(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_4d324(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_7d725(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_52f21::<VariableDeclarator>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_89a32(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_52f21::<Expression>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_6902c(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_7d725(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_7d725(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_89a32(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_52f21::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_52f21::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_52f21::<Expression>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_d75df::<TemplateElement>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<TemplateLiteral>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_6902c(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_52f21::<Expression>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_52f21::<Expression>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_6902c(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<FunctionExpression>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_d75df::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_52f21::<Statement>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_4b007(
    node: *mut Node,
    f: *mut Walk_Lambda_100<ExpressionSimplifier_CollectSlots_Lambda_853>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_31f79::<Statement>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_31f79::<Statement>(&raw mut (*Node::Cast::<BlockStatement>(node)).body, f);
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Identifier>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Identifier>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Identifier>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Statement>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Statement>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_31f79::<SwitchCase>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_31f79::<Statement>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<BlockStatement>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<CatchClause>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<BlockStatement>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<BlockStatement>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Statement>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_eb356(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_eb356(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_eb356(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_c9ab9(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_31f79::<VariableDeclarator>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_62a87(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_31f79::<Expression>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_f56ff(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_c9ab9(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_c9ab9(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_62a87(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_31f79::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_31f79::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_31f79::<Expression>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_e1c0b::<TemplateElement>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<TemplateLiteral>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_f56ff(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_31f79::<Expression>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_31f79::<Expression>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_f56ff(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<FunctionExpression>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_e1c0b::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_31f79::<Statement>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_05214(
    node: *mut Node,
    f: *mut Walk_Lambda_100<CollectStatementLists_Lambda>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_b113d::<Statement>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_b113d::<Statement>(&raw mut (*Node::Cast::<BlockStatement>(node)).body, f);
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Identifier>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Identifier>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Identifier>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Statement>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Statement>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_b113d::<SwitchCase>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_b113d::<Statement>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<BlockStatement>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<CatchClause>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<BlockStatement>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<BlockStatement>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Statement>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_2726e(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_2726e(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_2726e(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_353ae(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_b113d::<VariableDeclarator>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_c10df(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_b113d::<Expression>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_33c4e(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_353ae(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_353ae(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_c10df(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_b113d::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_b113d::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_b113d::<Expression>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_5d465::<TemplateElement>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<TemplateLiteral>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_33c4e(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_b113d::<Expression>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_b113d::<Expression>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_33c4e(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<FunctionExpression>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_5d465::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_b113d::<Statement>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_f57f2(
    node: *mut Node,
    f: *mut Walk_Lambda_100<ListTrimmer_Reduce_Lambda>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_8a871::<Statement>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_8a871::<Statement>(&raw mut (*Node::Cast::<BlockStatement>(node)).body, f);
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Identifier>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Identifier>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Identifier>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Statement>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Statement>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_8a871::<SwitchCase>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_8a871::<Statement>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<BlockStatement>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<CatchClause>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<BlockStatement>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<BlockStatement>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Statement>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_b813e(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_b813e(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_b813e(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_735c7(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_8a871::<VariableDeclarator>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_d0f8b(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_8a871::<Expression>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_ff916(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_735c7(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_735c7(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_d0f8b(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_8a871::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_8a871::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_8a871::<Expression>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_1ebbb::<TemplateElement>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<TemplateLiteral>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_ff916(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_8a871::<Expression>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_8a871::<Expression>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_ff916(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<FunctionExpression>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_1ebbb::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_8a871::<Statement>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

pub unsafe fn fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_eaeef(
    node: *mut Node,
    f: *mut Walk_Lambda_100<DataflowReducer_Parts_Lambda_342>,
) {
    match (*node).kind {
        node_kind::kProgram => {
            detail_VisitList_T_Lambda_ref_27_6e3b9::<Statement>(&raw mut (*Node::Cast::<Program>(node)).body, f);
        }
        node_kind::kExpressionStatement => {
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(
                &raw mut (*Node::Cast::<ExpressionStatement>(node)).expression,
                f,
            );
        }
        node_kind::kBlockStatement => {
            detail_VisitList_T_Lambda_ref_27_6e3b9::<Statement>(&raw mut (*Node::Cast::<BlockStatement>(node)).body, f);
        }
        node_kind::kEmptyStatement | node_kind::kDebuggerStatement => {}
        node_kind::kWithStatement => {
            let n = Node::Cast::<WithStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kReturnStatement => {
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(
                &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                f,
            );
        }
        node_kind::kLabeledStatement => {
            let n = Node::Cast::<LabeledStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Identifier>(&raw mut (*n).label, f);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kBreakStatement => {
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Identifier>(
                &raw mut (*Node::Cast::<BreakStatement>(node)).label,
                f,
            );
        }
        node_kind::kContinueStatement => {
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Identifier>(
                &raw mut (*Node::Cast::<ContinueStatement>(node)).label,
                f,
            );
        }
        node_kind::kIfStatement => {
            let n = Node::Cast::<IfStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Statement>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Statement>(&raw mut (*n).alternate, f);
        }
        node_kind::kSwitchStatement => {
            let n = Node::Cast::<SwitchStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).discriminant, f);
            detail_VisitList_T_Lambda_ref_27_6e3b9::<SwitchCase>(&raw mut (*n).cases, f);
        }
        node_kind::kSwitchCase => {
            let n = Node::Cast::<SwitchCase>(node);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).test, f);
            detail_VisitList_T_Lambda_ref_27_6e3b9::<Statement>(&raw mut (*n).consequent, f);
        }
        node_kind::kThrowStatement => {
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(
                &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                f,
            );
        }
        node_kind::kTryStatement => {
            let n = Node::Cast::<TryStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<BlockStatement>(&raw mut (*n).block, f);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<CatchClause>(&raw mut (*n).handler, f);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<BlockStatement>(&raw mut (*n).finalizer, f);
        }
        node_kind::kCatchClause => {
            let n = Node::Cast::<CatchClause>(node);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).param, f);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<BlockStatement>(&raw mut (*n).body, f);
        }
        node_kind::kWhileStatement => {
            let n = Node::Cast::<WhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kDoWhileStatement => {
            let n = Node::Cast::<DoWhileStatement>(node);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Statement>(&raw mut (*n).body, f);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).test, f);
        }
        node_kind::kForStatement => {
            let n = Node::Cast::<ForStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_3445e(&raw mut (*n).init, f);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).update, f);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForInStatement => {
            let n = Node::Cast::<ForInStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_3445e(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kForOfStatement => {
            let n = Node::Cast::<ForOfStatement>(node);
            detail_VisitSlot_Node_Lambda_Node_ptr_ref_Lambda_ref_19_3445e(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).right, f);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Statement>(&raw mut (*n).body, f);
        }
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_d338b(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kVariableDeclaration => {
            detail_VisitList_T_Lambda_ref_27_6e3b9::<VariableDeclarator>(
                &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                f,
            );
        }
        node_kind::kVariableDeclarator => {
            let n = Node::Cast::<VariableDeclarator>(node);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).target, f);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).init, f);
        }
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast::<ClassDeclaration>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_01faf(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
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
        | node_kind::kMetaProperty
        | node_kind::kTemplateElement => {}
        node_kind::kArrayExpression => {
            detail_VisitList_T_Lambda_ref_27_6e3b9::<Expression>(
                &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                f,
            );
        }
        node_kind::kObjectExpression => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_234f2(
                &raw mut (*Node::Cast::<ObjectExpression>(node)).properties,
                f,
            );
        }
        node_kind::kProperty => {
            let n = Node::Cast::<Property>(node);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_d338b(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
            detail_VisitFunction_Lambda_FunctionData_ptr_Lambda_ref_35_d338b(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData },
                f,
            );
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
            detail_VisitClass_Lambda_ClassData_ptr_Lambda_ref_43_01faf(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData },
                f,
            );
        }
        node_kind::kUnaryExpression => {
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(
                &raw mut (*Node::Cast::<UnaryExpression>(node)).argument,
                f,
            );
        }
        node_kind::kUpdateExpression => {
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(
                &raw mut (*Node::Cast::<UpdateExpression>(node)).argument,
                f,
            );
        }
        node_kind::kBinaryExpression => {
            let n = Node::Cast::<BinaryExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kLogicalExpression => {
            let n = Node::Cast::<LogicalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kAssignmentExpression => {
            let n = Node::Cast::<AssignmentExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kMemberExpression => {
            let n = Node::Cast::<MemberExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).object, f);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).property, f);
        }
        node_kind::kConditionalExpression => {
            let n = Node::Cast::<ConditionalExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).test, f);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).consequent, f);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).alternate, f);
        }
        node_kind::kCallExpression => {
            let n = Node::Cast::<CallExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_6e3b9::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kNewExpression => {
            let n = Node::Cast::<NewExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).callee, f);
            detail_VisitList_T_Lambda_ref_27_6e3b9::<Expression>(&raw mut (*n).arguments, f);
        }
        node_kind::kSequenceExpression => {
            detail_VisitList_T_Lambda_ref_27_6e3b9::<Expression>(
                &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                f,
            );
        }
        node_kind::kYieldExpression => {
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(
                &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                f,
            );
        }
        node_kind::kAwaitExpression => {
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(
                &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                f,
            );
        }
        node_kind::kTemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::Cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector_TemplateElement_ptr::size(&raw const (*n).quasis) {
                detail_VisitSlot_T_Lambda_ref_19_e6ef5::<TemplateElement>(
                    vector_TemplateElement_ptr::op_index(&raw mut (*n).quasis, i),
                    f,
                );
                if i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).expressions) {
                    detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(
                        __Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        node_kind::kTaggedTemplateExpression => {
            let n = Node::Cast::<TaggedTemplateExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).tag, f);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<TemplateLiteral>(&raw mut (*n).quasi, f);
        }
        node_kind::kImportExpression => {
            let n = Node::Cast::<ImportExpression>(node);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).source, f);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).options, f);
        }
        node_kind::kChainExpression => {
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(
                &raw mut (*Node::Cast::<ChainExpression>(node)).expression,
                f,
            );
        }
        node_kind::kSpreadElement => {
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(
                &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                f,
            );
        }
        node_kind::kObjectPattern => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_234f2(
                &raw mut (*Node::Cast::<ObjectPattern>(node)).properties,
                f,
            );
        }
        node_kind::kArrayPattern => {
            detail_VisitList_T_Lambda_ref_27_6e3b9::<Expression>(
                &raw mut (*Node::Cast::<ArrayPattern>(node)).elements,
                f,
            );
        }
        node_kind::kRestElement => {
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(
                &raw mut (*Node::Cast::<RestElement>(node)).argument,
                f,
            );
        }
        node_kind::kAssignmentPattern => {
            let n = Node::Cast::<AssignmentPattern>(node);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).left, f);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).right, f);
        }
        node_kind::kNativeCallExpression => {
            detail_VisitList_T_Lambda_ref_27_6e3b9::<Expression>(
                &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                f,
            );
        }
        node_kind::kClassBody => {
            detail_VisitList_Node_Lambda_vector_Node_ptr_ref_Lambda_ref_27_234f2(
                &raw mut (*Node::Cast::<ClassBody>(node)).members,
                f,
            );
        }
        node_kind::kMethodDefinition => {
            let n = Node::Cast::<MethodDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<FunctionExpression>(&raw mut (*n).value, f);
        }
        node_kind::kPropertyDefinition => {
            let n = Node::Cast::<PropertyDefinition>(node);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).key, f);
            detail_VisitSlot_T_Lambda_ref_19_e6ef5::<Expression>(&raw mut (*n).value, f);
        }
        node_kind::kStaticBlock => {
            detail_VisitList_T_Lambda_ref_27_6e3b9::<Statement>(&raw mut (*Node::Cast::<StaticBlock>(node)).body, f);
        }
        _ => {}
    }
}

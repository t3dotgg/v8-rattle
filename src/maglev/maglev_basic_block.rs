// Copyright 2022 the V8 project authors. All rights reserved.
// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-basic-block.cc, src/maglev/maglev-basic-block.h

use crate::src::base::pointer_with_payload::RegisterState;
use crate::src::base::small_vector::SmallVector_BasicBlock_ptr_2;
use crate::src::base::threaded_list::{ThreadedListBase_Phi_EmptyBase, ThreadedListBase_Phi_EmptyBase_Iterator_};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::label::Label;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::copies::lib::__algorithm::find::find_Node_ptr_ptr_Node_ptr;
use crate::src::copies::lib::__memory::allocator::__Cr_allocator_BasicBlock_ptr_c2c1c;
use crate::src::copies::lib::initializer_list::initializer_list_BasicBlock_ptr;
use crate::src::maglev::maglev_code_generator::{
    MaglevCodeGeneratingNodeProcessor_ComputeDeferred_Lambda_1162,
    MaglevCodeGeneratingNodeProcessor_ComputeDeferred_Lambda_1181,
    MaglevCodeGeneratingNodeProcessor_ComputeDeferred_Lambda_call_Lambda_1168,
    MaglevCodeGeneratingNodeProcessor_ComputeDeferred_Lambda_call_Lambda_1187,
};
use crate::src::maglev::maglev_graph::{Graph_RemoveUnreachableBlocks_Lambda_101, Graph_RemoveUnreachableBlocks_Lambda_110};
use crate::src::maglev::maglev_graph_processor::{
    GraphProcessor_acf3_ApplyPendingSplice_Lambda, GraphProcessor_dcf7_ApplyPendingSplice_Lambda,
    GraphProcessor_f0e2_ApplyPendingSplice_Lambda,
};
use crate::src::maglev::maglev_graph_serializer::JSONMaglevGraphWriter_PrintBlocks_Lambda;
use crate::src::maglev::maglev_inlining::{
    MaglevInliner_BuildInlineFunction_Lambda_265, MaglevInliner_BuildInlineFunction_Lambda_406,
};
use crate::src::maglev::maglev_interpreter_frame_state::{
    LoopMergePointInterpreterFrameState, MergePointInterpreterFrameState, MergePointRegisterState,
};
use crate::src::maglev::maglev_ir::{
    BasicBlockRef, BranchControlNode, ControlNode, IsGapMoveNode, Node, NodeBase, Phi, Switch,
    UnconditionalControlNode, ValueNode,
};
use crate::src::maglev::maglev_loop_peeler::{
    MaglevLoopPeeler_BuildLoopInfo_Lambda, MaglevLoopPeeler_IsCloneable_Lambda_537,
    MaglevLoopPeeler_RewireDownstreamPhiRefs_Lambda_1313, MaglevLoopPeeler_RewireDownstreamPhiRefs_Lambda_1329,
};
use crate::src::maglev::maglev_range_analysis::RangeProcessor_PostProcessBasicBlock_Lambda;
use crate::src::maglev::maglev_regalloc_data::{LoadMergeState_ValueNode_ptr_ptr, RegisterMerge};
use crate::src::maglev::turbolev_escape_analysis::FieldValuesTracker_CreateSnapshotFor_Lambda_1010;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::internal_ZoneVector_Node_ptr_61005;

impl BasicBlock {
    pub unsafe fn Split(
        ret: *mut internal_ZoneVector_Node_ptr_61005,
        this: *mut Self,
        node: *mut Node,
        zone: *mut Zone,
    ) {
        let mut split: usize = 0;
        while split < internal_ZoneVector_Node_ptr_61005::size(&raw const (*this).nodes_) {
            if *internal_ZoneVector_Node_ptr_61005::op_index(&raw mut (*this).nodes_, split) == node {
                break;
            }
            split = split.wrapping_add(1);
        }
        *ret = internal_ZoneVector_Node_ptr_61005::new_usize(
            internal_ZoneVector_Node_ptr_61005::size(&raw const (*this).nodes_).wrapping_sub(split),
            zone,
        );
        let mut i: usize = 0;
        while i < internal_ZoneVector_Node_ptr_61005::size(ret) {
            *internal_ZoneVector_Node_ptr_61005::op_index(ret, i) =
                *internal_ZoneVector_Node_ptr_61005::op_index(&raw mut (*this).nodes_, i.wrapping_add(split));
            i = i.wrapping_add(1);
        }
        internal_ZoneVector_Node_ptr_61005::resize(&raw mut (*this).nodes_, split);
    }

    pub unsafe fn TruncateAt(this: *mut Self, node: *mut Node) {
        let it = find_Node_ptr_ptr_Node_ptr(
            internal_ZoneVector_Node_ptr_61005::begin(&raw mut (*this).nodes_),
            internal_ZoneVector_Node_ptr_61005::end(&raw mut (*this).nodes_),
            &raw const node,
        );
        let mut cur = it;
        while cur != internal_ZoneVector_Node_ptr_61005::end(&raw mut (*this).nodes_) {
            if !(*cur).is_null() {
                NodeBase::set_owner(*cur as *mut NodeBase, std::ptr::null_mut::<Self>());
            }
            cur = cur.add(1);
        }
        internal_ZoneVector_Node_ptr_61005::resize(
            &raw mut (*this).nodes_,
            rt::ptr_diff(it, internal_ZoneVector_Node_ptr_61005::begin(&raw mut (*this).nodes_)) as usize,
        );
    }

    pub unsafe fn OverwriteControlWithAbort(this: *mut Self, reason: AbortReason) {
        let control = Self::reset_control_node(this);
        Self::RemovePredecessorFollowing(this, control);
        NodeBase::ClearInputs(control as *mut NodeBase);
        NodeBase::OverwriteWith_Abort_AbortReason_ref(control as *mut NodeBase, reason);
        Self::set_deferred(this, true);
        Self::set_control_node(this, control);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlock {
    pub type_: BasicBlock_Enum,
    pub bits: u8,
    pub id_: u32,
    pub nodes_: internal_ZoneVector_Node_ptr_61005,
    pub control_node_: *mut ControlNode,
    pub state_: *mut MergePointInterpreterFrameState,
    // For kEdgeSplit and kOther blocks.
    pub predecessor_: *mut BasicBlock,
    pub label_: Label,
}

impl BasicBlock {
    #[inline(always)]
    pub unsafe fn edge_split_block_register_state_(&self) -> *mut *mut MergePointRegisterState {
        (&raw const *self as *mut u8).add(48) as *mut *mut MergePointRegisterState
    }

    #[inline(always)]
    pub unsafe fn deferred_(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_deferred_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 0, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn is_start_block_of_switch_case_(&self) -> bool { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_is_start_block_of_switch_case_(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits, 1, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn is_dead_(&self) -> bool { rt::bits_get(&raw const self.bits, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_is_dead_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 2, 1, value as u8) }
}

impl BasicBlock {
    #[inline]
    pub unsafe fn new(state: *mut MergePointInterpreterFrameState, zone: *mut Zone) -> Self {
        Self {
            type_: if !state.is_null() { Self::kMerge } else { Self::kOther },
            bits: 0,
            id_: Self::kInvalidBlockId,
            nodes_: internal_ZoneVector_Node_ptr_61005::new(zone),
            control_node_: std::ptr::null_mut::<ControlNode>(),
            state_: state,
            predecessor_: std::ptr::null_mut::<Self>(),
            label_: Label::new(),
        }
    }

    #[inline]
    pub unsafe fn first_id(this: *const Self) -> u32 {
        if Self::has_phi(this) {
            return NodeBase::id(&raw const (*ThreadedListBase_Phi_EmptyBase::first(Self::phis(this))).base.base);
        }
        Self::first_non_phi_id(this)
    }

    #[inline]
    pub unsafe fn first_non_phi_id(this: *const Self) -> u32 {
        for at_1 in rt::each(
            internal_ZoneVector_Node_ptr_61005::begin_const(&raw const (*this).nodes_),
            internal_ZoneVector_Node_ptr_61005::end_const(&raw const (*this).nodes_),
        ) {
            let node = *at_1 as *const Node;
            if node.is_null() {
                continue;
            }
            if !NodeBase::Is_Identity(node as *const NodeBase) {
                return NodeBase::id(node as *const NodeBase);
            }
        }
        NodeBase::id(Self::control_node(this) as *const NodeBase)
    }

    #[inline]
    pub unsafe fn FirstNonGapMoveId(this: *const Self) -> u32 {
        if Self::has_phi(this) {
            return NodeBase::id(&raw const (*ThreadedListBase_Phi_EmptyBase::first(Self::phis(this))).base.base);
        }
        for at_1 in rt::each(
            internal_ZoneVector_Node_ptr_61005::begin_const(&raw const (*this).nodes_),
            internal_ZoneVector_Node_ptr_61005::end_const(&raw const (*this).nodes_),
        ) {
            let node = *at_1 as *const Node;
            if node.is_null() {
                continue;
            }
            if IsGapMoveNode(NodeBase::opcode(node as *const NodeBase)) {
                continue;
            }
            if NodeBase::Is_Identity(node as *const NodeBase) {
                continue;
            }
            return NodeBase::id(node as *const NodeBase);
        }
        NodeBase::id(Self::control_node(this) as *const NodeBase)
    }

    #[inline]
    pub unsafe fn nodes(this: *mut Self) -> *mut internal_ZoneVector_Node_ptr_61005 { &raw mut (*this).nodes_ }

    #[inline]
    pub unsafe fn control_node(this: *const Self) -> *mut ControlNode { (*this).control_node_ }

    #[inline]
    pub unsafe fn set_control_node(this: *mut Self, control_node: *mut ControlNode) {
        (*this).control_node_ = control_node;
    }

    #[inline]
    pub unsafe fn reset_control_node(this: *mut Self) -> *mut ControlNode {
        let control = (*this).control_node_;
        (*this).control_node_ = std::ptr::null_mut::<ControlNode>();
        control
    }

    #[inline]
    pub unsafe fn has_phi(this: *const Self) -> bool {
        Self::has_state(this) && MergePointInterpreterFrameState::has_phi((*this).state_)
    }

    #[inline]
    pub unsafe fn is_merge_block(this: *const Self) -> bool { (*this).type_ == Self::kMerge }

    #[inline]
    pub unsafe fn is_edge_split_block(this: *const Self) -> bool { (*this).type_ == Self::kEdgeSplit }

    #[inline]
    pub unsafe fn is_loop(this: *const Self) -> bool {
        Self::has_state(this) && MergePointInterpreterFrameState::is_loop(Self::state(this))
    }

    #[inline]
    pub unsafe fn edge_split_block_register_state(this: *mut Self) -> *mut MergePointRegisterState {
        *(*this).edge_split_block_register_state_()
    }

    #[inline]
    pub unsafe fn set_edge_split_block_register_state(this: *mut Self, register_state: *mut MergePointRegisterState) {
        *(*this).edge_split_block_register_state_() = register_state;
    }

    #[inline]
    pub unsafe fn set_edge_split_block(this: *mut Self, predecessor: *mut Self) {
        (*this).type_ = Self::kEdgeSplit;
        (*this).predecessor_ = predecessor;
    }

    #[inline]
    pub unsafe fn predecessor(this: *const Self) -> *mut Self { (*this).predecessor_ }

    #[inline]
    pub unsafe fn set_predecessor(this: *mut Self, predecessor: *mut Self) { (*this).predecessor_ = predecessor; }

    #[inline]
    pub unsafe fn set_start_block_of_switch_case(this: *mut Self, value: bool) {
        (*this).set_is_start_block_of_switch_case_(value);
    }

    #[inline]
    pub unsafe fn is_dead(this: *const Self) -> bool { (*this).is_dead_() }

    #[inline]
    pub unsafe fn mark_dead(this: *mut Self) {
        (*this).set_is_dead_(true);
        if Self::has_state(this) {
            if MergePointInterpreterFrameState::is_loop((*this).state_) {
                LoopMergePointInterpreterFrameState::ClearBackedgeKnownNodeAspects(
                    MergePointInterpreterFrameState::AsLoopHeader((*this).state_),
                );
            }
            MergePointInterpreterFrameState::ClearKnownNodeAspects((*this).state_);
        }
    }

    #[inline]
    pub unsafe fn phis(this: *const Self) -> *mut ThreadedListBase_Phi_EmptyBase {
        MergePointInterpreterFrameState::phis((*this).state_)
    }

    #[inline]
    pub unsafe fn AddPhi(this: *const Self, phi: *mut Phi) {
        ThreadedListBase_Phi_EmptyBase::Add(MergePointInterpreterFrameState::phis((*this).state_), phi);
    }

    #[inline]
    pub unsafe fn predecessor_count(this: *const Self) -> i32 {
        if (*this).type_ == Self::kEdgeSplit || (*this).type_ == Self::kOther {
            1
        } else {
            MergePointInterpreterFrameState::predecessor_count(Self::state(this)) as i32
        }
    }

    #[inline]
    pub unsafe fn IsUnreachable(this: *const Self) -> bool {
        if Self::has_state(this) {
            return MergePointInterpreterFrameState::IsUnreachable(Self::state(this));
        }
        (*this).predecessor_.is_null() && (*this).id_ != 0
    }

    #[inline]
    pub unsafe fn predecessor_at(this: *const Self, i: i32) -> *mut Self {
        MergePointInterpreterFrameState::predecessor_at((*this).state_, i)
    }

    // Only loop headers of non-resumable loops are guaranteed to have a forward
    // edge; a resumable loop can be entered through its resume edges alone.
    #[inline]
    pub unsafe fn forward_predecessor(this: *const Self) -> *mut Self { Self::predecessor_at(this, 0) }

    #[inline]
    pub unsafe fn backedge_predecessor(this: *const Self) -> *mut Self {
        Self::predecessor_at(this, Self::predecessor_count(this).wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn get_predecessor_index(this: *const Self, pred: *mut Self) -> i32 {
        for i in 0..Self::predecessor_count(this) {
            if Self::predecessor_at(this, i) == pred {
                return i;
            }
        }
        -1
    }

    #[inline]
    pub unsafe fn predecessor_id(this: *const Self) -> i32 {
        UnconditionalControlNode::predecessor_id(NodeBase::Cast_UnconditionalControlNode(
            Self::control_node(this) as *mut NodeBase
        ))
    }

    #[inline]
    pub unsafe fn set_predecessor_id(this: *mut Self, id: i32) {
        UnconditionalControlNode::set_predecessor_id(
            NodeBase::Cast_UnconditionalControlNode(Self::control_node(this) as *mut NodeBase),
            id,
        );
    }

    #[inline]
    pub unsafe fn maglev_ForEachPredecessor_Lambda_Lambda_ref_const_215_b7883(
        this: *const Self,
        functor: *mut MaglevCodeGeneratingNodeProcessor_ComputeDeferred_Lambda_call_Lambda_1168,
    ) {
        if (*this).type_ == Self::kEdgeSplit || (*this).type_ == Self::kOther {
            let predecessor_block = Self::predecessor(this);
            if !predecessor_block.is_null() {
                MaglevCodeGeneratingNodeProcessor_ComputeDeferred_Lambda_call_Lambda_1168::call(
                    functor,
                    predecessor_block,
                );
            }
        } else {
            let mut i: i32 = 0;
            while i < Self::predecessor_count(this) {
                MaglevCodeGeneratingNodeProcessor_ComputeDeferred_Lambda_call_Lambda_1168::call(
                    functor,
                    Self::predecessor_at(this, i),
                );
                i = i.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachPredecessor_Lambda_Lambda_ref_const_215_a9fb9(
        this: *const Self,
        functor: *mut MaglevCodeGeneratingNodeProcessor_ComputeDeferred_Lambda_1181,
    ) {
        if (*this).type_ == Self::kEdgeSplit || (*this).type_ == Self::kOther {
            let predecessor_block = Self::predecessor(this);
            if !predecessor_block.is_null() {
                MaglevCodeGeneratingNodeProcessor_ComputeDeferred_Lambda_1181::call(functor, predecessor_block);
            }
        } else {
            let mut i: i32 = 0;
            while i < Self::predecessor_count(this) {
                MaglevCodeGeneratingNodeProcessor_ComputeDeferred_Lambda_1181::call(
                    functor,
                    Self::predecessor_at(this, i),
                );
                i = i.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachPredecessor_Lambda_Lambda_ref_const_215_08b93(
        this: *const Self,
        functor: *mut JSONMaglevGraphWriter_PrintBlocks_Lambda,
    ) {
        if (*this).type_ == Self::kEdgeSplit || (*this).type_ == Self::kOther {
            let predecessor_block = Self::predecessor(this);
            if !predecessor_block.is_null() {
                JSONMaglevGraphWriter_PrintBlocks_Lambda::call(functor, predecessor_block);
            }
        } else {
            let mut i: i32 = 0;
            while i < Self::predecessor_count(this) {
                JSONMaglevGraphWriter_PrintBlocks_Lambda::call(functor, Self::predecessor_at(this, i));
                i = i.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachPredecessor_Lambda_Lambda_ref_const_215_fd5d9(
        this: *const Self,
        functor: *mut FieldValuesTracker_CreateSnapshotFor_Lambda_1010,
    ) {
        if (*this).type_ == Self::kEdgeSplit || (*this).type_ == Self::kOther {
            let predecessor_block = Self::predecessor(this);
            if !predecessor_block.is_null() {
                FieldValuesTracker_CreateSnapshotFor_Lambda_1010::call(functor, predecessor_block);
            }
        } else {
            let mut i: i32 = 0;
            while i < Self::predecessor_count(this) {
                FieldValuesTracker_CreateSnapshotFor_Lambda_1010::call(functor, Self::predecessor_at(this, i));
                i = i.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn ForEachSuccessorFollowing_Lambda(
        control: *mut ControlNode,
        functor: *mut BasicBlock_RemovePredecessorFollowing_Lambda,
    ) {
        let unconditional_control = NodeBase::TryCast_UnconditionalControlNode(control as *mut NodeBase);
        if !unconditional_control.is_null() {
            BasicBlock_RemovePredecessorFollowing_Lambda::call(
                functor,
                UnconditionalControlNode::target(unconditional_control),
            );
        } else {
            let branch = NodeBase::TryCast_BranchControlNode(control as *mut NodeBase);
            if !branch.is_null() {
                BasicBlock_RemovePredecessorFollowing_Lambda::call(functor, BranchControlNode::if_true(branch));
                BasicBlock_RemovePredecessorFollowing_Lambda::call(functor, BranchControlNode::if_false(branch));
            } else {
                let switch_node = NodeBase::TryCast_Switch(control as *mut NodeBase);
                if !switch_node.is_null() {
                    let mut i: i32 = 0;
                    while i < Switch::size(switch_node) {
                        BasicBlock_RemovePredecessorFollowing_Lambda::call(
                            functor,
                            BasicBlockRef::block_ptr(Switch::targets(switch_node).offset(i as isize)),
                        );
                        i = i.wrapping_add(1);
                    }
                    if Switch::has_fallthrough(switch_node) {
                        BasicBlock_RemovePredecessorFollowing_Lambda::call(functor, Switch::fallthrough(switch_node));
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachSuccessorFollowing_Lambda_ref_ControlNode_ptr_Lambda_ref_248_800bd(
        control: *mut ControlNode,
        functor: *mut MaglevCodeGeneratingNodeProcessor_ComputeDeferred_Lambda_1162,
    ) {
        let unconditional_control = NodeBase::TryCast_UnconditionalControlNode(control as *mut NodeBase);
        if !unconditional_control.is_null() {
            MaglevCodeGeneratingNodeProcessor_ComputeDeferred_Lambda_1162::call(
                functor,
                UnconditionalControlNode::target(unconditional_control),
            );
        } else {
            let branch = NodeBase::TryCast_BranchControlNode(control as *mut NodeBase);
            if !branch.is_null() {
                MaglevCodeGeneratingNodeProcessor_ComputeDeferred_Lambda_1162::call(
                    functor,
                    BranchControlNode::if_true(branch),
                );
                MaglevCodeGeneratingNodeProcessor_ComputeDeferred_Lambda_1162::call(
                    functor,
                    BranchControlNode::if_false(branch),
                );
            } else {
                let switch_node = NodeBase::TryCast_Switch(control as *mut NodeBase);
                if !switch_node.is_null() {
                    let mut i: i32 = 0;
                    while i < Switch::size(switch_node) {
                        MaglevCodeGeneratingNodeProcessor_ComputeDeferred_Lambda_1162::call(
                            functor,
                            BasicBlockRef::block_ptr(Switch::targets(switch_node).offset(i as isize)),
                        );
                        i = i.wrapping_add(1);
                    }
                    if Switch::has_fallthrough(switch_node) {
                        MaglevCodeGeneratingNodeProcessor_ComputeDeferred_Lambda_1162::call(
                            functor,
                            Switch::fallthrough(switch_node),
                        );
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachSuccessorFollowing_Lambda_ref_ControlNode_ptr_Lambda_ref_248_2d6c2(
        control: *mut ControlNode,
        functor: *mut MaglevCodeGeneratingNodeProcessor_ComputeDeferred_Lambda_call_Lambda_1187,
    ) {
        let unconditional_control = NodeBase::TryCast_UnconditionalControlNode(control as *mut NodeBase);
        if !unconditional_control.is_null() {
            MaglevCodeGeneratingNodeProcessor_ComputeDeferred_Lambda_call_Lambda_1187::call(
                functor,
                UnconditionalControlNode::target(unconditional_control),
            );
        } else {
            let branch = NodeBase::TryCast_BranchControlNode(control as *mut NodeBase);
            if !branch.is_null() {
                MaglevCodeGeneratingNodeProcessor_ComputeDeferred_Lambda_call_Lambda_1187::call(
                    functor,
                    BranchControlNode::if_true(branch),
                );
                MaglevCodeGeneratingNodeProcessor_ComputeDeferred_Lambda_call_Lambda_1187::call(
                    functor,
                    BranchControlNode::if_false(branch),
                );
            } else {
                let switch_node = NodeBase::TryCast_Switch(control as *mut NodeBase);
                if !switch_node.is_null() {
                    let mut i: i32 = 0;
                    while i < Switch::size(switch_node) {
                        MaglevCodeGeneratingNodeProcessor_ComputeDeferred_Lambda_call_Lambda_1187::call(
                            functor,
                            BasicBlockRef::block_ptr(Switch::targets(switch_node).offset(i as isize)),
                        );
                        i = i.wrapping_add(1);
                    }
                    if Switch::has_fallthrough(switch_node) {
                        MaglevCodeGeneratingNodeProcessor_ComputeDeferred_Lambda_call_Lambda_1187::call(
                            functor,
                            Switch::fallthrough(switch_node),
                        );
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachSuccessorFollowing_Lambda_ref_ControlNode_ptr_Lambda_ref_248_a6a29(
        control: *mut ControlNode,
        functor: *mut GraphProcessor_f0e2_ApplyPendingSplice_Lambda,
    ) {
        let unconditional_control = NodeBase::TryCast_UnconditionalControlNode(control as *mut NodeBase);
        if !unconditional_control.is_null() {
            GraphProcessor_f0e2_ApplyPendingSplice_Lambda::call(
                functor,
                UnconditionalControlNode::target(unconditional_control),
            );
        } else {
            let branch = NodeBase::TryCast_BranchControlNode(control as *mut NodeBase);
            if !branch.is_null() {
                GraphProcessor_f0e2_ApplyPendingSplice_Lambda::call(functor, BranchControlNode::if_true(branch));
                GraphProcessor_f0e2_ApplyPendingSplice_Lambda::call(functor, BranchControlNode::if_false(branch));
            } else {
                let switch_node = NodeBase::TryCast_Switch(control as *mut NodeBase);
                if !switch_node.is_null() {
                    let mut i: i32 = 0;
                    while i < Switch::size(switch_node) {
                        GraphProcessor_f0e2_ApplyPendingSplice_Lambda::call(
                            functor,
                            BasicBlockRef::block_ptr(Switch::targets(switch_node).offset(i as isize)),
                        );
                        i = i.wrapping_add(1);
                    }
                    if Switch::has_fallthrough(switch_node) {
                        GraphProcessor_f0e2_ApplyPendingSplice_Lambda::call(functor, Switch::fallthrough(switch_node));
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachSuccessorFollowing_Lambda_ref_ControlNode_ptr_Lambda_ref_248_591b8(
        control: *mut ControlNode,
        functor: *mut GraphProcessor_acf3_ApplyPendingSplice_Lambda,
    ) {
        let unconditional_control = NodeBase::TryCast_UnconditionalControlNode(control as *mut NodeBase);
        if !unconditional_control.is_null() {
            GraphProcessor_acf3_ApplyPendingSplice_Lambda::call(
                functor,
                UnconditionalControlNode::target(unconditional_control),
            );
        } else {
            let branch = NodeBase::TryCast_BranchControlNode(control as *mut NodeBase);
            if !branch.is_null() {
                GraphProcessor_acf3_ApplyPendingSplice_Lambda::call(functor, BranchControlNode::if_true(branch));
                GraphProcessor_acf3_ApplyPendingSplice_Lambda::call(functor, BranchControlNode::if_false(branch));
            } else {
                let switch_node = NodeBase::TryCast_Switch(control as *mut NodeBase);
                if !switch_node.is_null() {
                    let mut i: i32 = 0;
                    while i < Switch::size(switch_node) {
                        GraphProcessor_acf3_ApplyPendingSplice_Lambda::call(
                            functor,
                            BasicBlockRef::block_ptr(Switch::targets(switch_node).offset(i as isize)),
                        );
                        i = i.wrapping_add(1);
                    }
                    if Switch::has_fallthrough(switch_node) {
                        GraphProcessor_acf3_ApplyPendingSplice_Lambda::call(functor, Switch::fallthrough(switch_node));
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachSuccessorFollowing_Lambda_ref_ControlNode_ptr_Lambda_ref_248_fbba3(
        control: *mut ControlNode,
        functor: *mut GraphProcessor_dcf7_ApplyPendingSplice_Lambda,
    ) {
        let unconditional_control = NodeBase::TryCast_UnconditionalControlNode(control as *mut NodeBase);
        if !unconditional_control.is_null() {
            GraphProcessor_dcf7_ApplyPendingSplice_Lambda::call(
                functor,
                UnconditionalControlNode::target(unconditional_control),
            );
        } else {
            let branch = NodeBase::TryCast_BranchControlNode(control as *mut NodeBase);
            if !branch.is_null() {
                GraphProcessor_dcf7_ApplyPendingSplice_Lambda::call(functor, BranchControlNode::if_true(branch));
                GraphProcessor_dcf7_ApplyPendingSplice_Lambda::call(functor, BranchControlNode::if_false(branch));
            } else {
                let switch_node = NodeBase::TryCast_Switch(control as *mut NodeBase);
                if !switch_node.is_null() {
                    let mut i: i32 = 0;
                    while i < Switch::size(switch_node) {
                        GraphProcessor_dcf7_ApplyPendingSplice_Lambda::call(
                            functor,
                            BasicBlockRef::block_ptr(Switch::targets(switch_node).offset(i as isize)),
                        );
                        i = i.wrapping_add(1);
                    }
                    if Switch::has_fallthrough(switch_node) {
                        GraphProcessor_dcf7_ApplyPendingSplice_Lambda::call(functor, Switch::fallthrough(switch_node));
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachSuccessorFollowing_Lambda_ref_ControlNode_ptr_Lambda_ref_248_843b2(
        control: *mut ControlNode,
        functor: *mut Graph_RemoveUnreachableBlocks_Lambda_110,
    ) {
        let unconditional_control = NodeBase::TryCast_UnconditionalControlNode(control as *mut NodeBase);
        if !unconditional_control.is_null() {
            Graph_RemoveUnreachableBlocks_Lambda_110::call(
                functor,
                UnconditionalControlNode::target(unconditional_control),
            );
        } else {
            let branch = NodeBase::TryCast_BranchControlNode(control as *mut NodeBase);
            if !branch.is_null() {
                Graph_RemoveUnreachableBlocks_Lambda_110::call(functor, BranchControlNode::if_true(branch));
                Graph_RemoveUnreachableBlocks_Lambda_110::call(functor, BranchControlNode::if_false(branch));
            } else {
                let switch_node = NodeBase::TryCast_Switch(control as *mut NodeBase);
                if !switch_node.is_null() {
                    let mut i: i32 = 0;
                    while i < Switch::size(switch_node) {
                        Graph_RemoveUnreachableBlocks_Lambda_110::call(
                            functor,
                            BasicBlockRef::block_ptr(Switch::targets(switch_node).offset(i as isize)),
                        );
                        i = i.wrapping_add(1);
                    }
                    if Switch::has_fallthrough(switch_node) {
                        Graph_RemoveUnreachableBlocks_Lambda_110::call(functor, Switch::fallthrough(switch_node));
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachSuccessorFollowing_Lambda_ref_ControlNode_ptr_Lambda_ref_248_c3ca7(
        control: *mut ControlNode,
        functor: *mut MaglevInliner_BuildInlineFunction_Lambda_406,
    ) {
        let unconditional_control = NodeBase::TryCast_UnconditionalControlNode(control as *mut NodeBase);
        if !unconditional_control.is_null() {
            MaglevInliner_BuildInlineFunction_Lambda_406::call(
                functor,
                UnconditionalControlNode::target(unconditional_control),
            );
        } else {
            let branch = NodeBase::TryCast_BranchControlNode(control as *mut NodeBase);
            if !branch.is_null() {
                MaglevInliner_BuildInlineFunction_Lambda_406::call(functor, BranchControlNode::if_true(branch));
                MaglevInliner_BuildInlineFunction_Lambda_406::call(functor, BranchControlNode::if_false(branch));
            } else {
                let switch_node = NodeBase::TryCast_Switch(control as *mut NodeBase);
                if !switch_node.is_null() {
                    let mut i: i32 = 0;
                    while i < Switch::size(switch_node) {
                        MaglevInliner_BuildInlineFunction_Lambda_406::call(
                            functor,
                            BasicBlockRef::block_ptr(Switch::targets(switch_node).offset(i as isize)),
                        );
                        i = i.wrapping_add(1);
                    }
                    if Switch::has_fallthrough(switch_node) {
                        MaglevInliner_BuildInlineFunction_Lambda_406::call(functor, Switch::fallthrough(switch_node));
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachSuccessorFollowing_Lambda_ref_ControlNode_ptr_Lambda_ref_248_d7969(
        control: *mut ControlNode,
        functor: *mut MaglevLoopPeeler_BuildLoopInfo_Lambda,
    ) {
        let unconditional_control = NodeBase::TryCast_UnconditionalControlNode(control as *mut NodeBase);
        if !unconditional_control.is_null() {
            MaglevLoopPeeler_BuildLoopInfo_Lambda::call(
                functor,
                UnconditionalControlNode::target(unconditional_control),
            );
        } else {
            let branch = NodeBase::TryCast_BranchControlNode(control as *mut NodeBase);
            if !branch.is_null() {
                MaglevLoopPeeler_BuildLoopInfo_Lambda::call(functor, BranchControlNode::if_true(branch));
                MaglevLoopPeeler_BuildLoopInfo_Lambda::call(functor, BranchControlNode::if_false(branch));
            } else {
                let switch_node = NodeBase::TryCast_Switch(control as *mut NodeBase);
                if !switch_node.is_null() {
                    let mut i: i32 = 0;
                    while i < Switch::size(switch_node) {
                        MaglevLoopPeeler_BuildLoopInfo_Lambda::call(
                            functor,
                            BasicBlockRef::block_ptr(Switch::targets(switch_node).offset(i as isize)),
                        );
                        i = i.wrapping_add(1);
                    }
                    if Switch::has_fallthrough(switch_node) {
                        MaglevLoopPeeler_BuildLoopInfo_Lambda::call(functor, Switch::fallthrough(switch_node));
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachSuccessorFollowing_Lambda_ref_ControlNode_ptr_Lambda_ref_248_9050f(
        control: *mut ControlNode,
        functor: *mut RangeProcessor_PostProcessBasicBlock_Lambda,
    ) {
        let unconditional_control = NodeBase::TryCast_UnconditionalControlNode(control as *mut NodeBase);
        if !unconditional_control.is_null() {
            RangeProcessor_PostProcessBasicBlock_Lambda::call(
                functor,
                UnconditionalControlNode::target(unconditional_control),
            );
        } else {
            let branch = NodeBase::TryCast_BranchControlNode(control as *mut NodeBase);
            if !branch.is_null() {
                RangeProcessor_PostProcessBasicBlock_Lambda::call(functor, BranchControlNode::if_true(branch));
                RangeProcessor_PostProcessBasicBlock_Lambda::call(functor, BranchControlNode::if_false(branch));
            } else {
                let switch_node = NodeBase::TryCast_Switch(control as *mut NodeBase);
                if !switch_node.is_null() {
                    let mut i: i32 = 0;
                    while i < Switch::size(switch_node) {
                        RangeProcessor_PostProcessBasicBlock_Lambda::call(
                            functor,
                            BasicBlockRef::block_ptr(Switch::targets(switch_node).offset(i as isize)),
                        );
                        i = i.wrapping_add(1);
                    }
                    if Switch::has_fallthrough(switch_node) {
                        RangeProcessor_PostProcessBasicBlock_Lambda::call(functor, Switch::fallthrough(switch_node));
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachSuccessor_Lambda_Lambda_ref_const_266_07e48(
        this: *const Self,
        functor: *mut MaglevCodeGeneratingNodeProcessor_ComputeDeferred_Lambda_1162,
    ) {
        let control = Self::control_node(this);
        Self::maglev_ForEachSuccessorFollowing_Lambda_ref_ControlNode_ptr_Lambda_ref_248_800bd(control, functor);
    }

    #[inline]
    pub unsafe fn maglev_ForEachSuccessor_Lambda_Lambda_ref_const_266_44388(
        this: *const Self,
        functor: *mut MaglevCodeGeneratingNodeProcessor_ComputeDeferred_Lambda_call_Lambda_1187,
    ) {
        let control = Self::control_node(this);
        Self::maglev_ForEachSuccessorFollowing_Lambda_ref_ControlNode_ptr_Lambda_ref_248_2d6c2(control, functor);
    }

    #[inline]
    pub unsafe fn maglev_ForEachSuccessor_Lambda_Lambda_ref_const_266_72e3b(
        this: *const Self,
        functor: *mut GraphProcessor_f0e2_ApplyPendingSplice_Lambda,
    ) {
        let control = Self::control_node(this);
        Self::maglev_ForEachSuccessorFollowing_Lambda_ref_ControlNode_ptr_Lambda_ref_248_a6a29(control, functor);
    }

    #[inline]
    pub unsafe fn maglev_ForEachSuccessor_Lambda_Lambda_ref_const_266_72df9(
        this: *const Self,
        functor: *mut GraphProcessor_acf3_ApplyPendingSplice_Lambda,
    ) {
        let control = Self::control_node(this);
        Self::maglev_ForEachSuccessorFollowing_Lambda_ref_ControlNode_ptr_Lambda_ref_248_591b8(control, functor);
    }

    #[inline]
    pub unsafe fn maglev_ForEachSuccessor_Lambda_Lambda_ref_const_266_c062e(
        this: *const Self,
        functor: *mut GraphProcessor_dcf7_ApplyPendingSplice_Lambda,
    ) {
        let control = Self::control_node(this);
        Self::maglev_ForEachSuccessorFollowing_Lambda_ref_ControlNode_ptr_Lambda_ref_248_fbba3(control, functor);
    }

    #[inline]
    pub unsafe fn maglev_ForEachSuccessor_Lambda_Lambda_ref_const_266_ad017(
        this: *const Self,
        functor: *mut Graph_RemoveUnreachableBlocks_Lambda_110,
    ) {
        let control = Self::control_node(this);
        Self::maglev_ForEachSuccessorFollowing_Lambda_ref_ControlNode_ptr_Lambda_ref_248_843b2(control, functor);
    }

    #[inline]
    pub unsafe fn maglev_ForEachSuccessor_Lambda_Lambda_ref_const_266_6075c(
        this: *const Self,
        functor: *mut MaglevInliner_BuildInlineFunction_Lambda_406,
    ) {
        let control = Self::control_node(this);
        Self::maglev_ForEachSuccessorFollowing_Lambda_ref_ControlNode_ptr_Lambda_ref_248_c3ca7(control, functor);
    }

    #[inline]
    pub unsafe fn maglev_ForEachSuccessor_Lambda_Lambda_ref_const_266_32d9b(
        this: *const Self,
        functor: *mut MaglevLoopPeeler_BuildLoopInfo_Lambda,
    ) {
        let control = Self::control_node(this);
        Self::maglev_ForEachSuccessorFollowing_Lambda_ref_ControlNode_ptr_Lambda_ref_248_d7969(control, functor);
    }

    #[inline]
    pub unsafe fn maglev_ForEachSuccessor_Lambda_Lambda_ref_const_266_17945(
        this: *const Self,
        functor: *mut RangeProcessor_PostProcessBasicBlock_Lambda,
    ) {
        let control = Self::control_node(this);
        Self::maglev_ForEachSuccessorFollowing_Lambda_ref_ControlNode_ptr_Lambda_ref_248_9050f(control, functor);
    }

    // Invokes `f` on every NodeBase in the block: each phi (if any), then each
    // (non-null) node, then the control node. Avoids repeating the
    // phi/node/control walk at call sites. The block must not be dead.
    #[inline]
    pub unsafe fn maglev_ForEachNodeAndControl_Lambda_Lambda_ref_275_7207a(
        this: *mut Self,
        f: *mut Graph_RemoveUnreachableBlocks_Lambda_101,
    ) {
        if Self::has_phi(this) {
            let range_1: *mut ThreadedListBase_Phi_EmptyBase = Self::phis(this);
            let mut begin_1 = ThreadedListBase_Phi_EmptyBase::begin(range_1);
            let end_1 = ThreadedListBase_Phi_EmptyBase::end(range_1);
            while !begin_1.op_eq(end_1) {
                let phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
                Graph_RemoveUnreachableBlocks_Lambda_101::call(f, &raw mut (*phi).base.base);
                ThreadedListBase_Phi_EmptyBase_Iterator_::op_inc(&raw mut begin_1);
            }
        }
        let range_2: *mut internal_ZoneVector_Node_ptr_61005 = Self::nodes(this);
        for node in rt::values(
            internal_ZoneVector_Node_ptr_61005::begin(range_2),
            internal_ZoneVector_Node_ptr_61005::end(range_2),
        ) {
            if !node.is_null() {
                Graph_RemoveUnreachableBlocks_Lambda_101::call(f, node as *mut NodeBase);
            }
        }
        Graph_RemoveUnreachableBlocks_Lambda_101::call(f, Self::control_node(this) as *mut NodeBase);
    }

    #[inline]
    pub unsafe fn maglev_ForEachNodeAndControl_Lambda_Lambda_ref_275_83f25(
        this: *mut Self,
        f: *mut MaglevInliner_BuildInlineFunction_Lambda_265,
    ) {
        if Self::has_phi(this) {
            let range_1: *mut ThreadedListBase_Phi_EmptyBase = Self::phis(this);
            let mut begin_1 = ThreadedListBase_Phi_EmptyBase::begin(range_1);
            let end_1 = ThreadedListBase_Phi_EmptyBase::end(range_1);
            while !begin_1.op_eq(end_1) {
                let phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
                MaglevInliner_BuildInlineFunction_Lambda_265::call(f, &raw mut (*phi).base.base);
                ThreadedListBase_Phi_EmptyBase_Iterator_::op_inc(&raw mut begin_1);
            }
        }
        let range_2: *mut internal_ZoneVector_Node_ptr_61005 = Self::nodes(this);
        for node in rt::values(
            internal_ZoneVector_Node_ptr_61005::begin(range_2),
            internal_ZoneVector_Node_ptr_61005::end(range_2),
        ) {
            if !node.is_null() {
                MaglevInliner_BuildInlineFunction_Lambda_265::call(f, node as *mut NodeBase);
            }
        }
        MaglevInliner_BuildInlineFunction_Lambda_265::call(f, Self::control_node(this) as *mut NodeBase);
    }

    #[inline]
    pub unsafe fn maglev_ForEachNodeAndControl_Lambda_Lambda_ref_275_9b5e1(
        this: *mut Self,
        f: *mut MaglevLoopPeeler_RewireDownstreamPhiRefs_Lambda_1313,
    ) {
        if Self::has_phi(this) {
            let range_1: *mut ThreadedListBase_Phi_EmptyBase = Self::phis(this);
            let mut begin_1 = ThreadedListBase_Phi_EmptyBase::begin(range_1);
            let end_1 = ThreadedListBase_Phi_EmptyBase::end(range_1);
            while !begin_1.op_eq(end_1) {
                let phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
                MaglevLoopPeeler_RewireDownstreamPhiRefs_Lambda_1313::call(f, &raw mut (*phi).base.base);
                ThreadedListBase_Phi_EmptyBase_Iterator_::op_inc(&raw mut begin_1);
            }
        }
        let range_2: *mut internal_ZoneVector_Node_ptr_61005 = Self::nodes(this);
        for node in rt::values(
            internal_ZoneVector_Node_ptr_61005::begin(range_2),
            internal_ZoneVector_Node_ptr_61005::end(range_2),
        ) {
            if !node.is_null() {
                MaglevLoopPeeler_RewireDownstreamPhiRefs_Lambda_1313::call(f, node as *mut NodeBase);
            }
        }
        MaglevLoopPeeler_RewireDownstreamPhiRefs_Lambda_1313::call(f, Self::control_node(this) as *mut NodeBase);
    }

    #[inline]
    pub unsafe fn maglev_ForEachNodeAndControl_Lambda_Lambda_ref_275_ae20d(
        this: *mut Self,
        f: *mut MaglevLoopPeeler_RewireDownstreamPhiRefs_Lambda_1329,
    ) {
        if Self::has_phi(this) {
            let range_1: *mut ThreadedListBase_Phi_EmptyBase = Self::phis(this);
            let mut begin_1 = ThreadedListBase_Phi_EmptyBase::begin(range_1);
            let end_1 = ThreadedListBase_Phi_EmptyBase::end(range_1);
            while !begin_1.op_eq(end_1) {
                let phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
                MaglevLoopPeeler_RewireDownstreamPhiRefs_Lambda_1329::call(f, &raw mut (*phi).base.base);
                ThreadedListBase_Phi_EmptyBase_Iterator_::op_inc(&raw mut begin_1);
            }
        }
        let range_2: *mut internal_ZoneVector_Node_ptr_61005 = Self::nodes(this);
        for node in rt::values(
            internal_ZoneVector_Node_ptr_61005::begin(range_2),
            internal_ZoneVector_Node_ptr_61005::end(range_2),
        ) {
            if !node.is_null() {
                MaglevLoopPeeler_RewireDownstreamPhiRefs_Lambda_1329::call(f, node as *mut NodeBase);
            }
        }
        MaglevLoopPeeler_RewireDownstreamPhiRefs_Lambda_1329::call(f, Self::control_node(this) as *mut NodeBase);
    }

    #[inline]
    pub unsafe fn maglev_ForEachNodeAndControl_Lambda_Lambda_ref_275_9eb96(
        this: *mut Self,
        f: *mut MaglevLoopPeeler_IsCloneable_Lambda_537,
    ) {
        if Self::has_phi(this) {
            let range_1: *mut ThreadedListBase_Phi_EmptyBase = Self::phis(this);
            let mut begin_1 = ThreadedListBase_Phi_EmptyBase::begin(range_1);
            let end_1 = ThreadedListBase_Phi_EmptyBase::end(range_1);
            while !begin_1.op_eq(end_1) {
                let phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
                MaglevLoopPeeler_IsCloneable_Lambda_537::call(f, &raw mut (*phi).base.base);
                ThreadedListBase_Phi_EmptyBase_Iterator_::op_inc(&raw mut begin_1);
            }
        }
        let range_2: *mut internal_ZoneVector_Node_ptr_61005 = Self::nodes(this);
        for node in rt::values(
            internal_ZoneVector_Node_ptr_61005::begin(range_2),
            internal_ZoneVector_Node_ptr_61005::end(range_2),
        ) {
            if !node.is_null() {
                MaglevLoopPeeler_IsCloneable_Lambda_537::call(f, node as *mut NodeBase);
            }
        }
        MaglevLoopPeeler_IsCloneable_Lambda_537::call(f, Self::control_node(this) as *mut NodeBase);
    }

    #[inline]
    pub unsafe fn label(this: *mut Self) -> *mut Label { &raw mut (*this).label_ }

    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut MergePointInterpreterFrameState { (*this).state_ }

    #[inline]
    pub unsafe fn has_state(this: *const Self) -> bool { (*this).type_ == Self::kMerge && !(*this).state_.is_null() }

    #[inline]
    pub unsafe fn is_exception_handler_block(this: *const Self) -> bool {
        Self::has_state(this) && MergePointInterpreterFrameState::is_exception_handler((*this).state_)
    }

    // If the basic block is an empty (unnecessary) block containing only an
    // unconditional jump to the successor block, return the successor block.
    #[inline]
    pub unsafe fn ComputeRealJumpTarget(this: *mut Self) -> *mut Self {
        let mut current = this;
        loop {
            if !internal_ZoneVector_Node_ptr_61005::empty(&raw const (*current).nodes_)
                || Self::is_loop(current)
                || Self::is_exception_handler_block(current)
                || Self::HasPhisOrRegisterMerges(current)
            {
                break;
            }
            let control = NodeBase::TryCast_Jump(Self::control_node(current) as *mut NodeBase);
            if control.is_null() {
                break;
            }
            let next = UnconditionalControlNode::target(&raw const (*control).base.base.base.base);
            if Self::HasPhisOrRegisterMerges(next) {
                break;
            }
            current = next;
        }
        current
    }

    #[inline]
    pub unsafe fn RemovePredecessorFollowing(this: *mut Self, control: *mut ControlNode) {
        Self::ForEachSuccessorFollowing_Lambda(
            control,
            &mut BasicBlock_RemovePredecessorFollowing_Lambda { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlock_RemovePredecessorFollowing_Lambda {
    pub this_: *mut BasicBlock,
}

impl BasicBlock_RemovePredecessorFollowing_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, succ: *mut BasicBlock) {
        if !BasicBlock::has_state(succ) {
            BasicBlock::set_predecessor(succ, std::ptr::null_mut::<BasicBlock>());
            return;
        }
        if BasicBlock::is_loop(succ) && BasicBlock::backedge_predecessor(succ) == (*this).this_ {
            MergePointInterpreterFrameState::TurnLoopIntoRegularBlock(BasicBlock::state(succ));
            return;
        }
        let mut i: i32 = BasicBlock::predecessor_count(succ).wrapping_sub(1);
        while i >= 0 {
            if BasicBlock::predecessor_at(succ, i) == (*this).this_ {
                MergePointInterpreterFrameState::RemovePredecessorAt(BasicBlock::state(succ), i);
            }
            i = i.wrapping_sub(1);
        }
    }
}

impl BasicBlock {
    #[inline]
    pub unsafe fn is_deferred(this: *const Self) -> bool { (*this).deferred_() }

    #[inline]
    pub unsafe fn set_deferred(this: *mut Self, deferred: bool) { (*this).set_deferred_(deferred); }

    pub const kInvalidBlockId: u32 = 0xffffffff;

    #[inline]
    pub unsafe fn set_id(this: *mut Self, id: u32) { (*this).id_ = id; }

    #[inline]
    pub unsafe fn has_id(this: *const Self) -> bool { (*this).id_ != Self::kInvalidBlockId }

    #[inline]
    pub unsafe fn id(this: *const Self) -> u32 { (*this).id_ }

    #[inline]
    pub unsafe fn HasPhisOrRegisterMerges(this: *const Self) -> bool {
        if !Self::has_state(this) {
            return false;
        }
        if Self::has_phi(this) {
            return true;
        }
        let mut has_register_merge: bool = false;
        if !MergePointInterpreterFrameState::has_register_state(Self::state(this)) {
            // This can happen when the graph has disconnected blocks; bail out and
            // don't jump thread them.
            return true;
        }
        MergePointRegisterState::maglev_ForEachGeneralRegister_Lambda_Lambda_ref_264_40e39(
            MergePointInterpreterFrameState::register_state(Self::state(this)),
            &mut BasicBlock_HasPhisOrRegisterMerges_Lambda_377 { has_register_merge: &raw mut has_register_merge },
        );
        MergePointRegisterState::maglev_ForEachDoubleRegister_Lambda_Lambda_ref_273_1213b(
            MergePointInterpreterFrameState::register_state(Self::state(this)),
            &mut BasicBlock_HasPhisOrRegisterMerges_Lambda_385 { has_register_merge: &raw mut has_register_merge },
        );
        has_register_merge
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlock_HasPhisOrRegisterMerges_Lambda_377 {
    pub has_register_merge: *mut bool,
}

impl BasicBlock_HasPhisOrRegisterMerges_Lambda_377 {
    #[inline]
    pub unsafe fn call(this: *const Self, reg: Register, state: RegisterState) {
        let mut node = std::ptr::null_mut::<ValueNode>();
        let mut merge = std::ptr::null_mut::<RegisterMerge>();
        if LoadMergeState_ValueNode_ptr_ptr(state, &raw mut node, &raw mut merge) {
            *(*this).has_register_merge = true;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlock_HasPhisOrRegisterMerges_Lambda_385 {
    pub has_register_merge: *mut bool,
}

impl BasicBlock_HasPhisOrRegisterMerges_Lambda_385 {
    #[inline]
    pub unsafe fn call(this: *const Self, reg: XMMRegister, state: RegisterState) {
        let mut node = std::ptr::null_mut::<ValueNode>();
        let mut merge = std::ptr::null_mut::<RegisterMerge>();
        if LoadMergeState_ValueNode_ptr_ptr(state, &raw mut node, &raw mut merge) {
            *(*this).has_register_merge = true;
        }
    }
}

pub type BasicBlock_Enum = u8;
impl BasicBlock {
    pub const kMerge: BasicBlock_Enum = 0;
    pub const kEdgeSplit: BasicBlock_Enum = 1;
    pub const kOther: BasicBlock_Enum = 2;

    #[inline]
    pub unsafe fn successors(ret: *mut SmallVector_BasicBlock_ptr_2, this: *const Self) {
        let control = Self::control_node(this);
        let unconditional_control = NodeBase::TryCast_UnconditionalControlNode(control as *mut NodeBase);
        if !unconditional_control.is_null() {
            SmallVector_BasicBlock_ptr_2::ctor_initializer_list_BasicBlock_ptr(
                ret,
                initializer_list_BasicBlock_ptr {
                    __begin_: &[UnconditionalControlNode::target(unconditional_control)] as *const [*mut Self; 1]
                        as *const *mut Self,
                    __size_: 1,
                },
                rt::zeroed!(__Cr_allocator_BasicBlock_ptr_c2c1c),
            );
        } else {
            let branch = NodeBase::TryCast_BranchControlNode(control as *mut NodeBase);
            if !branch.is_null() {
                SmallVector_BasicBlock_ptr_2::ctor_initializer_list_BasicBlock_ptr(
                    ret,
                    initializer_list_BasicBlock_ptr {
                        __begin_: &[BranchControlNode::if_true(branch), BranchControlNode::if_false(branch)]
                            as *const [*mut Self; 2] as *const *mut Self,
                        __size_: 2,
                    },
                    rt::zeroed!(__Cr_allocator_BasicBlock_ptr_c2c1c),
                );
            } else {
                let switch_node = NodeBase::TryCast_Switch(control as *mut NodeBase);
                if !switch_node.is_null() {
                    SmallVector_BasicBlock_ptr_2::ctor(ret);
                    let _succs = rt::guard(ret);
                    let mut i: i32 = 0;
                    while i < Switch::size(switch_node) {
                        SmallVector_BasicBlock_ptr_2::push_back(
                            ret,
                            BasicBlockRef::block_ptr(Switch::targets(switch_node).offset(i as isize)),
                        );
                        i = i.wrapping_add(1);
                    }
                    if Switch::has_fallthrough(switch_node) {
                        SmallVector_BasicBlock_ptr_2::push_back(ret, Switch::fallthrough(switch_node));
                    }
                    _succs.forget();
                } else {
                    *ret = rt::zeroed!(SmallVector_BasicBlock_ptr_2);
                    SmallVector_BasicBlock_ptr_2::ctor(ret);
                }
            }
        }
    }
}

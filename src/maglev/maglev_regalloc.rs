// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-regalloc.cc, src/maglev/maglev-regalloc.h

use crate::imports::cout;
use crate::lib::__algorithm::sort::sort_ControlNode_ptr_ptr_Lambda;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__ranges::transform_view::{
    ranges_op_eq___iterator_0_ref___iterator_0_ref_f41a5,
    ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_7606a,
    ranges_transform_view_iota_view_i32_i32_Lambda_c584e,
};
use crate::src::base::logging::{CmpEQImpl_bool_bool, V8_Fatal};
use crate::src::base::pointer_with_payload::RegisterState;
use crate::src::base::small_vector::SmallVector_ControlNode_ptr_16;
use crate::src::base::threaded_list::{ThreadedListBase_Phi_EmptyBase, ThreadedListBase_Phi_EmptyBase_Iterator_};
use crate::src::codegen::machine_type::{MachineRepresentation, machine_representation};
use crate::src::codegen::register_base::{
    RegisterBase_Register_16, RegisterBase_XMMRegister_16, op_shl_Register_const_i8_ptr,
    op_shl_XMMRegister_const_i8_ptr,
};
use crate::src::codegen::reglist_base::{
    RegListBase_Register, RegListBase_Register_Iterator_, RegListBase_XMMRegister, RegListBase_XMMRegister_Iterator_,
    op_shl_Register, op_shl_XMMRegister,
};
use crate::src::codegen::x64::register_x64::{Register, XMMRegister, kReturnRegister0};
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, InstructionOperand, LocationOperand, UnallocatedOperand, op_shl_InstructionOperand_ref,
};
use crate::src::compiler::heap_refs::HeapObjectRef;
use crate::src::copies::base::iterator::Reversed_Graph;
use crate::src::copies::base::logging::{CmpEQImpl_f9cc, CmpGEImpl_i32_i32, CmpGTImpl_u32_u32};
use crate::src::copies::lib::__algorithm::upper_bound::upper_bound_105e;
use crate::src::copies::lib::__iterator::reverse_iterator::{op_ne_a3aa, reverse_iterator_const_BasicBlock_ptr_ptr};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_SpillSlotInfo_ptr, __wrap_iter_const_SpillSlotInfo_ptr, op_eq___wrap_iter_SpillSlotInfo_ptr_ref,
};
use crate::src::copies::lib::__memory::allocator::allocator_ControlNode_ptr;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_MaglevPrintingVisitor;
use crate::src::copies::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::src::copies::lib::__utility::pair::{
    get_0_131a, get_0_b546, get_0_const_i32_535d, get_0_const_i32_Int32Constant_ptr, get_0_const_i32_SmiConstant_ptr,
    get_0_const_isize_IntPtrConstant_ptr, get_0_const_u32_Uint32Constant_ptr, get_0_const_usize_1660,
    get_0_const_usize_HeapConstant_ptr, get_0_const_usize_c1db, get_0_f61d, get_1_4a96, get_1_5874, get_1_c351,
    get_1_const_i32_189b, get_1_const_i32_Int32Constant_ptr, get_1_const_i32_SmiConstant_ptr,
    get_1_const_isize_IntPtrConstant_ptr, get_1_const_u32_Uint32Constant_ptr, get_1_const_usize_2a7b,
    get_1_const_usize_HeapConstant_ptr, get_1_const_usize_d931, pair_2ce0, pair_3580,
    pair_const_RootIndex_RootConstant_ptr, pair_const_i32_7628, pair_const_i32_Int32Constant_ptr,
    pair_const_i32_SmiConstant_ptr, pair_const_isize_IntPtrConstant_ptr, pair_const_u32_Uint32Constant_ptr,
    pair_const_usize_70c8, pair_const_usize_Float64Constant_ptr, pair_const_usize_HeapConstant_ptr,
};
use crate::src::copies::lib::__utility::swap::swap_ControlNode_ptr;
use crate::src::copies::lib::__vector::vector::vector_SpillSlotInfo;
use crate::src::copies::lib::initializer_list::{initializer_list_Register, initializer_list_XMMRegister};
use crate::src::copies::lib::map::{
    __map_iterator_0f06, __map_iterator_24ac, __map_iterator_311d, __map_iterator_6750, __map_iterator_6a1d,
    __map_iterator_6d94, __map_iterator_7cb0, __map_iterator_8796, __map_iterator_8b3f, __map_iterator_9c8f,
    __map_iterator_d85a, map_HeapObjectRef_8da3, map_HeapObjectRef_9a85, map_RootIndex_a9c6, map_i32_5a35,
    map_i32_62c8, map_i32_ae10, map_isize_9533, map_u32_07c7, map_usize_1d63, map_usize_29e5, map_usize_4ac8,
    op_ne___map_iterator_0f06_ref, op_ne___map_iterator_24ac_ref, op_ne___map_iterator_311d_ref,
    op_ne___map_iterator_6750_ref, op_ne___map_iterator_6a1d_ref, op_ne___map_iterator_6d94_ref,
    op_ne___map_iterator_7cb0_ref, op_ne___map_iterator_8796_ref, op_ne___map_iterator_8b3f_ref,
    op_ne___map_iterator_9c8f_ref, op_ne___map_iterator_d85a_ref,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_eq_iterator_ref_iterator_ref_4191b, raw_hash_set_1ad9, raw_hash_set_1ad9_iterator,
};
use crate::src::flags::flags::v8_flags;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_gen_state::{ToDoubleRegister_ValueLocation_ref, ToRegister_ValueLocation_ref};
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::{MaglevGraphLabeller, PrintNodeLabel, op_shl_PrintNodeLabel_ref};
use crate::src::maglev::maglev_graph_printer::MaglevPrintingVisitor;
use crate::src::maglev::maglev_graph_processor::ProcessingState;
use crate::src::maglev::maglev_interpreter_frame_state::{MergePointInterpreterFrameState, MergePointRegisterState};
use crate::src::maglev::maglev_ir::{
    BasicBlockRef, BranchControlNode, ConditionalControlNode, ConstInput, ControlNode, DeoptInfo, EagerDeoptInfo,
    ExceptionHandlerInfo, Float64Constant, HeapConstant, HoleyFloat64Constant, InitialValue, Input, Int32Constant,
    IntPtrConstant, IsDoubleRepresentation, JumpLoop, LazyDeoptInfo, Node, NodeBase, NodeBase_InputAllocationPolicy,
    Phi, RegisterSnapshot, RootConstant, SmiConstant, Switch, TaggedIndexConstant, TrustedConstant, Uint32Constant,
    UnconditionalControlNode, ValueNode, kNoVreg, value_representation,
};
use crate::src::maglev::maglev_phase::kRegAlloc;
use crate::src::maglev::maglev_regalloc_data::{
    AllocatableRegisters_Register, AllocatableRegisters_XMMRegister, LoadMergeState_ValueNode_ptr_ptr, RegisterMerge,
    RegisterStateFlags,
};
use crate::src::maglev::maglev_regalloc_node_info::{
    GetRegisterHint_Register, GetRegisterHint_XMMRegister, InputLocation, RegallocNodeInfo, RegallocValueNodeInfo,
    ValueLocation,
};
use crate::src::roots::roots::RootIndex;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneMap_HeapObjectRef_9652, ZoneMap_HeapObjectRef_HeapConstant_ptr, ZoneMap_RootIndex_RootConstant_ptr,
    ZoneMap_i32_Int32Constant_ptr, ZoneMap_i32_SmiConstant_ptr, ZoneMap_i32_TaggedIndexConstant_ptr,
    ZoneMap_isize_IntPtrConstant_ptr, ZoneMap_u32_Uint32Constant_ptr, ZoneMap_usize_Float64Constant_ptr,
    ZoneMap_usize_HeapConstant_ptr, ZoneMap_usize_HoleyFloat64Constant_ptr, ZoneVector_BlockPatch,
    ZoneVector_InitialValue_ptr, internal_ZoneVector_BasicBlock_ptr_8d3f0, internal_ZoneVector_Node_ptr_61005,
};
use crate::src::zone::zone_list::ZoneList_ValueNode_ptr;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::flat_hash_map_u32_2581;

pub const initialized_node: RegisterStateFlags = RegisterStateFlags { is_initialized: true, is_merge: false };

pub const initialized_merge: RegisterStateFlags = RegisterStateFlags { is_initialized: true, is_merge: true };

// A target is a fallthrough of a control node if its ID is the next ID
// after the control node.
//
// TODO(leszeks): Consider using the block iterator instead.
pub unsafe fn IsTargetOfNodeFallthrough(node: *mut ControlNode, target: *mut BasicBlock) -> bool {
    NodeBase::id(node as *const NodeBase).wrapping_add(1) == BasicBlock::first_id(target)
}

pub unsafe fn NearestPostDominatingHole(node: *mut ControlNode) -> *mut ControlNode {
    // Conditional control nodes don't cause holes themselves. So, the nearest
    // post-dominating hole is the conditional control node's next post-dominating
    // hole.
    if NodeBase::Is_BranchControlNode(node as *const NodeBase) {
        return ControlNode::next_post_dominating_hole(node);
    }
    // If the node is a Jump, it may be a hole, but only if it is not a
    // fallthrough (jump to the immediately next block). Otherwise, it will point
    // to the nearest post-dominating hole in its own "next" field.
    if NodeBase::Is_Jump(node as *const NodeBase) || NodeBase::Is_CheckpointedJump(node as *const NodeBase) {
        let mut target = std::ptr::null_mut::<BasicBlock>();
        let jmp = NodeBase::TryCast_Jump(node as *mut NodeBase);
        if !jmp.is_null() {
            target = UnconditionalControlNode::target(&raw const (*jmp).base.base.base.base);
        } else {
            target = UnconditionalControlNode::target(
                &raw const (*NodeBase::Cast_CheckpointedJump(node as *mut NodeBase)).base.base.base.base,
            );
        }
        if IsTargetOfNodeFallthrough(node, target) {
            return ControlNode::next_post_dominating_hole(node);
        }
    }
    // If the node is a Switch, it can only have a hole if there is no
    // fallthrough.
    let _switch = NodeBase::TryCast_Switch(node as *mut NodeBase);
    if !_switch.is_null() {
        if Switch::has_fallthrough(_switch) {
            return ControlNode::next_post_dominating_hole(&raw const (*_switch).base.base.base.base);
        }
    }
    node
}

pub unsafe fn HighestPostDominatingHole(mut first: *mut ControlNode, mut second: *mut ControlNode) -> *mut ControlNode {
    // As long as there's no merge-point.
    while first != second {
        // Walk the highest branch to find where it goes.
        if NodeBase::id(first as *const NodeBase) > NodeBase::id(second as *const NodeBase) {
            swap_ControlNode_ptr(&raw mut first, &raw mut second);
        }
        // If the first branch terminates or jumps back, we've found highest
        // reachable control-node of the longest branch (the second control
        // node).
        if NodeBase::Is_TerminalControlNode(first as *const NodeBase) || NodeBase::Is_JumpLoop(first as *const NodeBase)
        {
            return second;
        }
        // Continue one step along the highest branch. This may cross over the
        // lowest branch in case it returns or loops. If labelled blocks are
        // involved such swapping of which branch is the highest branch can
        // occur multiple times until a return/jumploop/merge is discovered.
        first = ControlNode::next_post_dominating_hole(first);
    }
    // Once the branches merged, we've found the gap-chain that's relevant
    // for the control node.
    first
}

pub unsafe fn HighestPostDominatingHole_16(holes: *mut SmallVector_ControlNode_ptr_16) -> *mut ControlNode {
    // Sort them from highest to shortest.
    sort_ControlNode_ptr_ptr_Lambda(
        SmallVector_ControlNode_ptr_16::begin(holes),
        SmallVector_ControlNode_ptr_16::end(holes),
        HighestPostDominatingHole_16_Lambda { _empty: 0 },
    );
    // Find the highest post dominating hole.
    let mut post_dominating_hole = *SmallVector_ControlNode_ptr_16::back(holes);
    SmallVector_ControlNode_ptr_16::pop_back(holes, 1);
    while SmallVector_ControlNode_ptr_16::size(holes) > 0 {
        let next_hole = *SmallVector_ControlNode_ptr_16::back(holes);
        SmallVector_ControlNode_ptr_16::pop_back(holes, 1);
        post_dominating_hole = HighestPostDominatingHole(post_dominating_hole, next_hole);
    }
    post_dominating_hole
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HighestPostDominatingHole_16_Lambda {
    pub _empty: u8,
}

impl HighestPostDominatingHole_16_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, first: *mut ControlNode, second: *mut ControlNode) -> bool {
        NodeBase::id(first as *const NodeBase) > NodeBase::id(second as *const NodeBase)
    }
}

pub unsafe fn IsLiveAtTarget(node: *mut ValueNode, source: *mut ControlNode, target: *mut BasicBlock) -> bool {
    // If we're looping, a value can only be live if it was live before the loop.
    if NodeBase::id(BasicBlock::control_node(target) as *const NodeBase) <= NodeBase::id(source as *const NodeBase) {
        // Gap moves may already be inserted in the target, so skip over those.
        return NodeBase::id(&raw const (*node).base.base) < BasicBlock::FirstNonGapMoveId(target);
    }
    // Drop all values on resumable loop headers.
    if BasicBlock::is_loop(target) && MergePointInterpreterFrameState::is_resumable_loop(BasicBlock::state(target)) {
        return false;
    }
    // TODO(verwaest): This should be true but isn't because we don't yet
    // eliminate dead code.
    // DCHECK_GT(node->next_use, source->id());
    // TODO(verwaest): Since we don't support deopt yet we can only deal with
    // direct branches. Add support for holes.
    ValueNode::live_range(node).end >= BasicBlock::first_id(target)
}

pub unsafe fn IsDeadNodeToSkip(node: *mut Node) -> bool {
    if !NodeBase::Is_ValueNode(node as *const NodeBase) {
        return false;
    }
    // TODO(victorgomes): Ideally the graph should not have identity nodes!
    if NodeBase::Is_Identity(node as *const NodeBase) {
        return true;
    }
    let value = NodeBase::Cast_ValueNode(node as *mut NodeBase);
    RegallocValueNodeInfo::has_no_more_uses(ValueNode::regalloc_info(value))
        && !NodeBase::properties(&raw const (*value).base.base).is_required_when_unused()
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn ApplyPatches(this: *mut Self, block: *mut BasicBlock) {
        // TODO(verwaest): Perhaps don't actually merge these in but let the code
        // generator pick up the gap moves from a separate list.
        let mut diff = ZoneVector_BlockPatch::size(&raw const (*this).patches_);
        if diff == 0 {
            return;
        }
        internal_ZoneVector_Node_ptr_61005::resize(
            BasicBlock::nodes(block),
            internal_ZoneVector_Node_ptr_61005::size(BasicBlock::nodes(block)).wrapping_add(diff),
        );
        let mut patches_it: *mut StraightForwardRegisterAllocator_BlockPatch =
            ZoneVector_BlockPatch::end(&raw mut (*this).patches_).sub(1);
        let mut node_it: *mut *mut Node = internal_ZoneVector_Node_ptr_61005::end(BasicBlock::nodes(block))
            .sub(1)
            .offset((diff as isize).wrapping_neg());
        while node_it >= internal_ZoneVector_Node_ptr_61005::begin(BasicBlock::nodes(block)) {
            *node_it.add(diff) = *node_it;
            while (*patches_it).diff
                == rt::ptr_diff(node_it, internal_ZoneVector_Node_ptr_61005::begin(BasicBlock::nodes(block)))
            {
                diff = diff.wrapping_sub(1);
                *node_it.add(diff) = (*patches_it).new_node;
                if diff == 0 {
                    ZoneVector_BlockPatch::resize(&raw mut (*this).patches_, 0);
                    return;
                }
                patches_it = patches_it.sub(1);
            }
            node_it = node_it.sub(1);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn GetCurrentState(ret: *mut ProcessingState, this: *mut Self) {
        *ret = ProcessingState::new((*this).graph_, (*this).current_block_id_, ProcessingState::kNoNodeIndex);
    }

    pub unsafe fn ctor(
        this: *mut Self,
        compilation_info: *mut MaglevCompilationInfo,
        graph: *mut Graph,
        regalloc_info: *mut RegallocBlockInfo,
    ) {
        RegisterFrameState_Register::ctor(&raw mut (*this).general_registers_);
        RegisterFrameState_XMMRegister::ctor(&raw mut (*this).double_registers_);
        (*this).untagged_ = StraightForwardRegisterAllocator_SpillSlots::new();
        (*this).tagged_ = StraightForwardRegisterAllocator_SpillSlots::new();
        (*this).compilation_info_ = compilation_info;
        (*this).printing_visitor_ = unique_ptr_MaglevPrintingVisitor::new_676f();
        (*this).graph_ = graph;
        (*this).patches_ = ZoneVector_BlockPatch::new(MaglevCompilationInfo::zone((*this).compilation_info_));
        (*this).regalloc_info_ = regalloc_info;
        Self::ComputePostDominatingHoles(this);
        Self::AllocateRegisters(this);
        let mut tagged_stack_slots = (*this).tagged_.top as u32;
        let mut untagged_stack_slots = (*this).untagged_.top as u32;
        if Graph::is_osr((*this).graph_) {
            // Fix our stack frame to be compatible with the source stack frame of this
            // OSR transition:
            // 1) Ensure the section with tagged slots is big enough to receive all
            //    live OSR-in values.
            let range_1: *mut ZoneVector_InitialValue_ptr = Graph::osr_values((*this).graph_);
            for val in
                rt::values(ZoneVector_InitialValue_ptr::begin(range_1), ZoneVector_InitialValue_ptr::end(range_1))
            {
                // If an OSR value has no uses, then the node was removed from the graph.
                if InitialValue::is_unused(val) {
                    continue;
                }
                if (*ValueLocation::operand(Node::result(val as *mut Node))).IsAllocated()
                    && InitialValue::stack_slot_const(val) >= tagged_stack_slots
                {
                    tagged_stack_slots = InitialValue::stack_slot_const(val).wrapping_add(1);
                }
            }
            // 2) Ensure we never have to shrink stack frames when OSR'ing into Maglev.
            //    We don't grow tagged slots or they might end up being uninitialized.
            let source_frame_size = Graph::min_maglev_stackslots_for_unoptimized_frame_size((*this).graph_);
            let target_frame_size: u32 = tagged_stack_slots.wrapping_add(untagged_stack_slots);
            if source_frame_size > target_frame_size {
                untagged_stack_slots =
                    untagged_stack_slots.wrapping_add(source_frame_size.wrapping_sub(target_frame_size));
            }
        }
        Graph::set_tagged_stack_slots((*this).graph_, tagged_stack_slots);
        Graph::set_untagged_stack_slots((*this).graph_, untagged_stack_slots);
    }

    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_MaglevPrintingVisitor::dtor(&raw mut (*this).printing_visitor_);
        StraightForwardRegisterAllocator_SpillSlots::dtor(&raw mut (*this).tagged_);
        StraightForwardRegisterAllocator_SpillSlots::dtor(&raw mut (*this).untagged_);
    }

    // Compute, for all forward control nodes (i.e. excluding Return and JumpLoop) a
    // tree of post-dominating control flow holes.
    //
    // Control flow which interrupts linear control flow fallthrough for basic
    // blocks is considered to introduce a control flow "hole".
    //
    //                   A──────┐                │
    //                   │ Jump │                │
    //                   └──┬───┘                │
    //                  {   │  B──────┐          │
    //     Control flow {   │  │ Jump │          │ Linear control flow
    //     hole after A {   │  └─┬────┘          │
    //                  {   ▼    ▼ Fallthrough   │
    //                     C──────┐              │
    //                     │Return│              │
    //                     └──────┘              ▼
    //
    // It is interesting, for each such hole, to know what the next hole will be
    // that we will unconditionally reach on our way to an exit node. Such
    // subsequent holes are in "post-dominators" of the current block.
    //
    // As an example, consider the following CFG, with the annotated holes. The
    // post-dominating hole tree is the transitive closure of the post-dominator
    // tree, up to nodes which are holes (in this example, A, D, F and H).
    //
    //                       CFG               Immediate       Post-dominating
    //                                      post-dominators          holes
    //                   A──────┐
    //                   │ Jump │               A                 A
    //                   └──┬───┘               │                 │
    //                  {   │  B──────┐         │                 │
    //     Control flow {   │  │ Jump │         │   B             │       B
    //     hole after A {   │  └─┬────┘         │   │             │       │
    //                  {   ▼    ▼              │   │             │       │
    //                     C──────┐             │   │             │       │
    //                     │Branch│             └►C◄┘             │   C   │
    //                     └┬────┬┘               │               │   │   │
    //                      ▼    │                │               │   │   │
    //                   D──────┐│                │               │   │   │
    //                   │ Jump ││              D │               │ D │   │
    //                   └──┬───┘▼              │ │               │ │ │   │
    //                  {   │  E──────┐         │ │               │ │ │   │
    //     Control flow {   │  │ Jump │         │ │ E             │ │ │ E │
    //     hole after D {   │  └─┬────┘         │ │ │             │ │ │ │ │
    //                  {   ▼    ▼              │ │ │             │ │ │ │ │
    //                     F──────┐             │ ▼ │             │ │ ▼ │ │
    //                     │ Jump │             └►F◄┘             └─┴►F◄┴─┘
    //                     └─────┬┘               │                   │
    //                  {        │  G──────┐      │                   │
    //     Control flow {        │  │ Jump │      │ G                 │ G
    //     hole after F {        │  └─┬────┘      │ │                 │ │
    //                  {        ▼    ▼           │ │                 │ │
    //                          H──────┐          ▼ │                 ▼ │
    //                          │Return│          H◄┘                 H◄┘
    //                          └──────┘
    //
    // Since we only care about forward control, loop jumps are treated the same as
    // returns -- they terminate the post-dominating hole chain.
    //
    pub unsafe fn ComputePostDominatingHoles(this: *mut Self) {
        // For all blocks, find the list of jumps that jump over code unreachable from
        // the block. Such a list of jumps terminates in return or jumploop.
        let range_1 = Reversed_Graph((*this).graph_);
        let mut begin_1: reverse_iterator_const_BasicBlock_ptr_ptr = range_1.begin();
        let end_1: reverse_iterator_const_BasicBlock_ptr_ptr = range_1.end();
        while op_ne_a3aa(begin_1, end_1) {
            'next: {
                let block = *begin_1.op_deref();
                let control = BasicBlock::control_node(block);
                let unconditional_control = NodeBase::TryCast_UnconditionalControlNode(control as *mut NodeBase);
                if !unconditional_control.is_null() {
                    // If the current control node is a jump, prepend it to the list of jumps
                    // at the target.
                    ControlNode::set_next_post_dominating_hole(
                        control,
                        NearestPostDominatingHole(BasicBlock::control_node(UnconditionalControlNode::target(
                            unconditional_control,
                        ))),
                    );
                } else {
                    let branch = NodeBase::TryCast_BranchControlNode(control as *mut NodeBase);
                    if !branch.is_null() {
                        let first =
                            NearestPostDominatingHole(BasicBlock::control_node(BranchControlNode::if_true(branch)));
                        let second =
                            NearestPostDominatingHole(BasicBlock::control_node(BranchControlNode::if_false(branch)));
                        ControlNode::set_next_post_dominating_hole(control, HighestPostDominatingHole(first, second));
                    } else {
                        let switch_node = NodeBase::TryCast_Switch(control as *mut NodeBase);
                        if !switch_node.is_null() {
                            let num_targets: i32 = Switch::size(switch_node)
                                .wrapping_add(if Switch::has_fallthrough(switch_node) { 1 } else { 0 });
                            if num_targets == 1 {
                                ControlNode::set_next_post_dominating_hole(
                                    control,
                                    NearestPostDominatingHole(BasicBlock::control_node(BasicBlockRef::block_ptr(
                                        Switch::targets(switch_node).add(0),
                                    ))),
                                );
                                break 'next;
                            }
                            // Calculate the post dominating hole for each target.
                            rt::large!(holes, SmallVector_ControlNode_ptr_16);
                            SmallVector_ControlNode_ptr_16::ctor(
                                holes,
                                num_targets as usize,
                                rt::zeroed!(allocator_ControlNode_ptr),
                            );
                            let _holes = rt::guard(holes);
                            let mut i: i32 = 0;
                            while i < Switch::size(switch_node) {
                                *SmallVector_ControlNode_ptr_16::op_index(holes, i as usize) =
                                    NearestPostDominatingHole(BasicBlock::control_node(BasicBlockRef::block_ptr(
                                        Switch::targets(switch_node).offset(i as isize),
                                    )));
                                i = i.wrapping_add(1);
                            }
                            if Switch::has_fallthrough(switch_node) {
                                *SmallVector_ControlNode_ptr_16::op_index(holes, Switch::size(switch_node) as usize) =
                                    NearestPostDominatingHole(BasicBlock::control_node(Switch::fallthrough(
                                        switch_node,
                                    )));
                            }
                            ControlNode::set_next_post_dominating_hole(control, HighestPostDominatingHole_16(holes));
                        }
                    }
                }
            }
            reverse_iterator_const_BasicBlock_ptr_ptr::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn PrintLiveRegs(this: *const Self) {
        let mut first: bool = true;
        let mut print = StraightForwardRegisterAllocator_PrintLiveRegs_Lambda { first: &raw mut first, this_: this };
        RegisterFrameState_Register::maglev_ForEachUsedRegister_Lambda_ref_Lambda_ref_const_86_6f6c9(
            &raw const (*this).general_registers_,
            &raw mut print,
        );
        RegisterFrameState_XMMRegister::maglev_ForEachUsedRegister_Lambda_ref_Lambda_ref_const_86_b3ecc(
            &raw const (*this).double_registers_,
            &raw mut print,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StraightForwardRegisterAllocator_PrintLiveRegs_Lambda {
    pub first: *mut bool,
    pub this_: *const StraightForwardRegisterAllocator,
}

impl StraightForwardRegisterAllocator_PrintLiveRegs_Lambda {
    #[inline]
    pub unsafe fn call_Register(this: *const Self, reg: Register, node: *mut ValueNode) {
        if *(*this).first {
            *(*this).first = false;
        } else {
            op_shl_char_traits_i8_i8_ptr(
                MaglevPrintingVisitor::os((*(*this).this_).printing_visitor_.op_arrow()),
                c", ".as_ptr(),
            );
        }
        ostream::op_shl_u32(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_Register_const_i8_ptr(
                    MaglevPrintingVisitor::os((*(*this).this_).printing_visitor_.op_arrow()),
                    reg,
                ),
                c"=v".as_ptr(),
            ),
            NodeBase::id(&raw const (*node).base.base),
        );
    }

    #[inline]
    pub unsafe fn call_XMMRegister(this: *const Self, reg: XMMRegister, node: *mut ValueNode) {
        if *(*this).first {
            *(*this).first = false;
        } else {
            op_shl_char_traits_i8_i8_ptr(
                MaglevPrintingVisitor::os((*(*this).this_).printing_visitor_.op_arrow()),
                c", ".as_ptr(),
            );
        }
        ostream::op_shl_u32(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_XMMRegister_const_i8_ptr(
                    MaglevPrintingVisitor::os((*(*this).this_).printing_visitor_.op_arrow()),
                    reg,
                ),
                c"=v".as_ptr(),
            ),
            NodeBase::id(&raw const (*node).base.base),
        );
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn AllocateRegisters(this: *mut Self) {
        if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
            let p_1 = rt::operator_new(size_of::<MaglevPrintingVisitor>()) as *mut MaglevPrintingVisitor;
            MaglevPrintingVisitor::ctor(p_1, cout.p(), (*this).graph_, kRegAlloc);
            unique_ptr_MaglevPrintingVisitor::reset(&raw mut (*this).printing_visitor_, p_1);
            MaglevPrintingVisitor::PreProcessGraph((*this).printing_visitor_.op_arrow(), (*this).graph_);
        }
        // LINT.IfChange(maglev_constant_nodes)
        let range_1: *mut ZoneMap_HeapObjectRef_HeapConstant_ptr = Graph::heap_constants((*this).graph_);
        let mut begin_1 = map_HeapObjectRef_8da3::begin(range_1 as *mut map_HeapObjectRef_8da3);
        let end_1 = map_HeapObjectRef_8da3::end(range_1 as *mut map_HeapObjectRef_8da3);
        while op_ne___map_iterator_6d94_ref(begin_1, end_1) {
            let parts: *const pair_3580 = __map_iterator_6d94::op_deref(&raw const begin_1);
            let ref_: *const HeapObjectRef = get_0_b546(parts);
            let constant: *const *mut HeapConstant = get_1_c351(parts);
            RegallocValueNodeInfo::SetConstantLocation(ValueNode::regalloc_info(
                &raw const (**constant).base.base.base.base,
            ));
            __map_iterator_6d94::op_inc(&raw mut begin_1);
        }
        let range_2: *mut ZoneMap_RootIndex_RootConstant_ptr = Graph::root((*this).graph_);
        let mut begin_2 = map_RootIndex_a9c6::begin(range_2 as *mut map_RootIndex_a9c6);
        let end_2 = map_RootIndex_a9c6::end(range_2 as *mut map_RootIndex_a9c6);
        while op_ne___map_iterator_d85a_ref(begin_2, end_2) {
            let parts_2: *const pair_const_RootIndex_RootConstant_ptr =
                __map_iterator_d85a::op_deref(&raw const begin_2);
            let index: *const RootIndex = get_0_131a(parts_2);
            let constant: *const *mut RootConstant = get_1_5874(parts_2);
            RegallocValueNodeInfo::SetConstantLocation(ValueNode::regalloc_info(*constant as *const ValueNode));
            __map_iterator_d85a::op_inc(&raw mut begin_2);
        }
        let range_3: *mut ZoneMap_i32_SmiConstant_ptr = Graph::smi((*this).graph_);
        let mut begin_3 = map_i32_62c8::begin(range_3 as *mut map_i32_62c8);
        let end_3 = map_i32_62c8::end(range_3 as *mut map_i32_62c8);
        while op_ne___map_iterator_9c8f_ref(begin_3, end_3) {
            let parts_3: *const pair_const_i32_SmiConstant_ptr = __map_iterator_9c8f::op_deref(&raw const begin_3);
            let value: *const i32 = get_0_const_i32_SmiConstant_ptr(parts_3);
            let constant: *const *mut SmiConstant = get_1_const_i32_SmiConstant_ptr(parts_3);
            RegallocValueNodeInfo::SetConstantLocation(ValueNode::regalloc_info(
                &raw const (**constant).base.base.base.base,
            ));
            __map_iterator_9c8f::op_inc(&raw mut begin_3);
        }
        let range_4: *mut ZoneMap_i32_TaggedIndexConstant_ptr = Graph::tagged_index((*this).graph_);
        let mut begin_4 = map_i32_5a35::begin(range_4 as *mut map_i32_5a35);
        let end_4 = map_i32_5a35::end(range_4 as *mut map_i32_5a35);
        while op_ne___map_iterator_6a1d_ref(begin_4, end_4) {
            let parts_4: *const pair_const_i32_7628 = __map_iterator_6a1d::op_deref(&raw const begin_4);
            let value: *const i32 = get_0_const_i32_535d(parts_4);
            let constant: *const *mut TaggedIndexConstant = get_1_const_i32_189b(parts_4);
            RegallocValueNodeInfo::SetConstantLocation(ValueNode::regalloc_info(
                &raw const (**constant).base.base.base.base,
            ));
            __map_iterator_6a1d::op_inc(&raw mut begin_4);
        }
        let range_5: *mut ZoneMap_i32_Int32Constant_ptr = Graph::int32((*this).graph_);
        let mut begin_5 = map_i32_ae10::begin(range_5 as *mut map_i32_ae10);
        let end_5 = map_i32_ae10::end(range_5 as *mut map_i32_ae10);
        while op_ne___map_iterator_0f06_ref(begin_5, end_5) {
            let parts_5: *const pair_const_i32_Int32Constant_ptr = __map_iterator_0f06::op_deref(&raw const begin_5);
            let value: *const i32 = get_0_const_i32_Int32Constant_ptr(parts_5);
            let constant: *const *mut Int32Constant = get_1_const_i32_Int32Constant_ptr(parts_5);
            RegallocValueNodeInfo::SetConstantLocation(ValueNode::regalloc_info(*constant as *const ValueNode));
            __map_iterator_0f06::op_inc(&raw mut begin_5);
        }
        let range_6: *mut ZoneMap_u32_Uint32Constant_ptr = Graph::uint32((*this).graph_);
        let mut begin_6 = map_u32_07c7::begin(range_6 as *mut map_u32_07c7);
        let end_6 = map_u32_07c7::end(range_6 as *mut map_u32_07c7);
        while op_ne___map_iterator_6750_ref(begin_6, end_6) {
            let parts_6: *const pair_const_u32_Uint32Constant_ptr = __map_iterator_6750::op_deref(&raw const begin_6);
            let value: *const u32 = get_0_const_u32_Uint32Constant_ptr(parts_6);
            let constant: *const *mut Uint32Constant = get_1_const_u32_Uint32Constant_ptr(parts_6);
            RegallocValueNodeInfo::SetConstantLocation(ValueNode::regalloc_info(*constant as *const ValueNode));
            __map_iterator_6750::op_inc(&raw mut begin_6);
        }
        let range_7: *mut ZoneMap_isize_IntPtrConstant_ptr = Graph::intptr((*this).graph_);
        let mut begin_7 = map_isize_9533::begin(range_7 as *mut map_isize_9533);
        let end_7 = map_isize_9533::end(range_7 as *mut map_isize_9533);
        while op_ne___map_iterator_8b3f_ref(begin_7, end_7) {
            let parts_7: *const pair_const_isize_IntPtrConstant_ptr = __map_iterator_8b3f::op_deref(&raw const begin_7);
            let value: *const isize = get_0_const_isize_IntPtrConstant_ptr(parts_7);
            let constant: *const *mut IntPtrConstant = get_1_const_isize_IntPtrConstant_ptr(parts_7);
            RegallocValueNodeInfo::SetConstantLocation(ValueNode::regalloc_info(
                &raw const (**constant).base.base.base.base,
            ));
            __map_iterator_8b3f::op_inc(&raw mut begin_7);
        }
        let range_8: *mut ZoneMap_usize_Float64Constant_ptr = Graph::float64((*this).graph_);
        let mut begin_8 = map_usize_29e5::begin(range_8 as *mut map_usize_29e5);
        let end_8 = map_usize_29e5::end(range_8 as *mut map_usize_29e5);
        while op_ne___map_iterator_311d_ref(begin_8, end_8) {
            let parts_8: *const pair_const_usize_Float64Constant_ptr =
                __map_iterator_311d::op_deref(&raw const begin_8);
            let value: *const usize = get_0_const_usize_1660(parts_8);
            let constant: *const *mut Float64Constant = get_1_const_usize_2a7b(parts_8);
            RegallocValueNodeInfo::SetConstantLocation(ValueNode::regalloc_info(
                &raw const (**constant).base.base.base.base,
            ));
            __map_iterator_311d::op_inc(&raw mut begin_8);
        }
        let range_9: *mut ZoneMap_usize_HoleyFloat64Constant_ptr = Graph::holey_float64((*this).graph_);
        let mut begin_9 = map_usize_4ac8::begin(range_9 as *mut map_usize_4ac8);
        let end_9 = map_usize_4ac8::end(range_9 as *mut map_usize_4ac8);
        while op_ne___map_iterator_24ac_ref(begin_9, end_9) {
            let parts_9: *const pair_const_usize_70c8 = __map_iterator_24ac::op_deref(&raw const begin_9);
            let value: *const usize = get_0_const_usize_c1db(parts_9);
            let constant: *const *mut HoleyFloat64Constant = get_1_const_usize_d931(parts_9);
            RegallocValueNodeInfo::SetConstantLocation(ValueNode::regalloc_info(
                &raw const (**constant).base.base.base.base,
            ));
            __map_iterator_24ac::op_inc(&raw mut begin_9);
        }
        let range_10: *mut ZoneMap_usize_HeapConstant_ptr = Graph::heap_number((*this).graph_);
        let mut begin_10 = map_usize_1d63::begin(range_10 as *mut map_usize_1d63);
        let end_10 = map_usize_1d63::end(range_10 as *mut map_usize_1d63);
        while op_ne___map_iterator_8796_ref(begin_10, end_10) {
            let parts_10: *const pair_const_usize_HeapConstant_ptr = __map_iterator_8796::op_deref(&raw const begin_10);
            let value: *const usize = get_0_const_usize_HeapConstant_ptr(parts_10);
            let constant: *const *mut HeapConstant = get_1_const_usize_HeapConstant_ptr(parts_10);
            RegallocValueNodeInfo::SetConstantLocation(ValueNode::regalloc_info(
                &raw const (**constant).base.base.base.base,
            ));
            __map_iterator_8796::op_inc(&raw mut begin_10);
        }
        let range_11: *mut ZoneMap_HeapObjectRef_9652 = Graph::trusted_constants((*this).graph_);
        let mut begin_11 = map_HeapObjectRef_9a85::begin(range_11 as *mut map_HeapObjectRef_9a85);
        let end_11 = map_HeapObjectRef_9a85::end(range_11 as *mut map_HeapObjectRef_9a85);
        while op_ne___map_iterator_7cb0_ref(begin_11, end_11) {
            let parts_11: *const pair_2ce0 = __map_iterator_7cb0::op_deref(&raw const begin_11);
            let ref_: *const HeapObjectRef = get_0_f61d(parts_11);
            let constant: *const *mut TrustedConstant = get_1_4a96(parts_11);
            RegallocValueNodeInfo::SetConstantLocation(ValueNode::regalloc_info(
                &raw const (**constant).base.base.base.base,
            ));
            __map_iterator_7cb0::op_inc(&raw mut begin_11);
        }
        (*this).current_block_id_ = 0;
        while (*this).current_block_id_ < Graph::num_blocks((*this).graph_) {
            let block = *internal_ZoneVector_BasicBlock_ptr_8d3f0::op_index(
                Graph::blocks((*this).graph_),
                (*this).current_block_id_ as usize,
            );
            (*this).current_node_ = std::ptr::null_mut::<NodeBase>();
            // Restore mergepoint state.
            if BasicBlock::has_state(block) {
                if MergePointInterpreterFrameState::is_exception_handler(BasicBlock::state(block))
                    || MergePointInterpreterFrameState::IsUnreachableByForwardEdge(BasicBlock::state(block))
                {
                    // Exceptions and loops only reachable from a JumpLoop (i.e., resumable
                    // loops with no fall-through edge) start with a blank state of register
                    // values.
                    Self::ClearRegisterValues(this);
                } else {
                    Self::InitializeRegisterValues(
                        this,
                        MergePointInterpreterFrameState::register_state(BasicBlock::state(block)),
                    );
                }
            } else if BasicBlock::is_edge_split_block(block) {
                Self::InitializeRegisterValues(this, BasicBlock::edge_split_block_register_state(block));
            }
            if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                MaglevPrintingVisitor::PreProcessBasicBlock((*this).printing_visitor_.op_arrow(), block);
                op_shl_char_traits_i8_i8_ptr(
                    MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                    c"live regs: ".as_ptr(),
                );
                Self::PrintLiveRegs(this);
                let mut control = NearestPostDominatingHole(BasicBlock::control_node(block));
                if !NodeBase::Is_JumpLoop(control as *const NodeBase) {
                    op_shl_char_traits_i8_i8_ptr(
                        MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                        c"\n[holes:".as_ptr(),
                    );
                    loop {
                        if NodeBase::Is_JumpLoop(control as *const NodeBase) {
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_u32(
                                    op_shl_char_traits_i8_i8_ptr(
                                        MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                                        c" ".as_ptr(),
                                    ),
                                    NodeBase::id(control as *const NodeBase),
                                ),
                                c"↰".as_ptr(),
                            );
                            break;
                        } else if NodeBase::Is_UnconditionalControlNode(control as *const NodeBase) {
                            let target = UnconditionalControlNode::target(NodeBase::Cast_UnconditionalControlNode(
                                control as *mut NodeBase,
                            ));
                            ostream::op_shl_u32(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_u32(
                                        op_shl_char_traits_i8_i8_ptr(
                                            MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                                            c" ".as_ptr(),
                                        ),
                                        NodeBase::id(control as *const NodeBase),
                                    ),
                                    c"-".as_ptr(),
                                ),
                                BasicBlock::first_id(target),
                            );
                            control = ControlNode::next_post_dominating_hole(control);
                            continue;
                        } else if NodeBase::Is_Switch(control as *const NodeBase) {
                            let _switch = NodeBase::Cast_Switch(control as *mut NodeBase);
                            let first_target = BasicBlockRef::block_ptr(Switch::targets(_switch).add(0));
                            ostream::op_shl_u32(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_u32(
                                        op_shl_char_traits_i8_i8_ptr(
                                            MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                                            c" ".as_ptr(),
                                        ),
                                        NodeBase::id(control as *const NodeBase),
                                    ),
                                    c"-".as_ptr(),
                                ),
                                BasicBlock::first_id(first_target),
                            );
                            control = ControlNode::next_post_dominating_hole(control);
                            continue;
                        } else if NodeBase::Is_Return(control as *const NodeBase) {
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_u32(
                                    op_shl_char_traits_i8_i8_ptr(
                                        MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                                        c" ".as_ptr(),
                                    ),
                                    NodeBase::id(control as *const NodeBase),
                                ),
                                c".".as_ptr(),
                            );
                            break;
                        } else if NodeBase::Is_TerminalControlNode(control as *const NodeBase) {
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_u32(
                                    op_shl_char_traits_i8_i8_ptr(
                                        MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                                        c" ".as_ptr(),
                                    ),
                                    NodeBase::id(control as *const NodeBase),
                                ),
                                c"✖️".as_ptr(),
                            );
                            break;
                        }
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    op_shl_char_traits_i8_i8_ptr(
                        MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                        c"]".as_ptr(),
                    );
                }
                ostream::__Cr_op_shl_fn_54236(
                    MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                    Some(endl_i8_char_traits_i8),
                );
            }
            // Activate phis.
            if BasicBlock::has_phi(block) {
                let phis: *mut ThreadedListBase_Phi_EmptyBase = BasicBlock::phis(block);
                // Firstly, make the phi live, and try to assign it to an input
                // location.
                let mut phi_it = ThreadedListBase_Phi_EmptyBase::begin(phis);
                while !{
                    let a_2 = ThreadedListBase_Phi_EmptyBase::end(phis);
                    phi_it.op_eq(a_2)
                } {
                    let phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut phi_it);
                    if !ValueNode::has_valid_live_range(phi as *const ValueNode) {
                        // We might still have left over dead Phis, due to phis being kept
                        // alive by deopts that the representation analysis dropped. Clear
                        // them out now.
                        phi_it = ThreadedListBase_Phi_EmptyBase::RemoveAt(phis, phi_it);
                    } else {
                        RegallocValueNodeInfo::SetNoSpill(ValueNode::regalloc_info(phi as *const ValueNode));
                        Self::TryAllocateToInput(this, phi);
                        ThreadedListBase_Phi_EmptyBase_Iterator_::op_inc(&raw mut phi_it);
                    }
                }
                if BasicBlock::is_exception_handler_block(block) {
                    // If we are in exception handler block, then we find the ExceptionPhi
                    // (the first one by default) that is marked with the
                    // virtual_accumulator and force kReturnRegister0. This corresponds to
                    // the exception message object.
                    let mut begin_12 = ThreadedListBase_Phi_EmptyBase::begin(phis);
                    let end_12 = ThreadedListBase_Phi_EmptyBase::end(phis);
                    while !begin_12.op_eq(end_12) {
                        let phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut begin_12);
                        if Phi::owner(phi)
                            .op_eq(crate::src::interpreter::bytecode_register::Register::virtual_accumulator())
                        {
                            if !RegallocValueNodeInfo::has_no_more_uses(ValueNode::regalloc_info(
                                phi as *const ValueNode,
                            )) {
                                ValueLocation::SetAllocated_AllocatedOperand(
                                    Node::result(phi as *mut Node),
                                    Self::ForceAllocate(this, kReturnRegister0, phi as *mut ValueNode),
                                );
                                if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                                    {
                                        let mut t_5 = rt::room!(ProcessingState);
                                        MaglevPrintingVisitor::Process((*this).printing_visitor_.op_arrow(), phi, {
                                            Self::GetCurrentState(&raw mut t_5, this);
                                            &raw mut t_5
                                        })
                                    };
                                    ostream::__Cr_op_shl_fn_54236(
                                        op_shl_InstructionOperand_ref(
                                            op_shl_char_traits_i8_i8_ptr(
                                                MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                                                c"phi (exception message object) ".as_ptr(),
                                            ),
                                            ValueLocation::operand(Node::result(phi as *mut Node)),
                                        ),
                                        Some(endl_i8_char_traits_i8),
                                    );
                                }
                            }
                        }
                        ThreadedListBase_Phi_EmptyBase_Iterator_::op_inc(&raw mut begin_12);
                    }
                }
                // Secondly try to assign the phi to a free register.
                let mut begin_13 = ThreadedListBase_Phi_EmptyBase::begin(phis);
                let end_13 = ThreadedListBase_Phi_EmptyBase::end(phis);
                while !begin_13.op_eq(end_13) {
                    'next: {
                        let phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut begin_13);
                        if (*ValueLocation::operand(Node::result(phi as *mut Node))).IsAllocated() {
                            break 'next;
                        }
                        if ValueNode::use_double_register(phi as *const ValueNode) {
                            if !RegisterFrameState_XMMRegister::UnblockedFreeIsEmpty(
                                &raw const (*this).double_registers_,
                            ) {
                                let allocation = RegisterFrameState_XMMRegister::AllocateRegister(
                                    &raw mut (*this).double_registers_,
                                    phi as *mut ValueNode,
                                    RegallocValueNodeInfo::hint(ValueNode::regalloc_info(phi as *const ValueNode)),
                                );
                                ValueLocation::SetAllocated_AllocatedOperand_ref(
                                    Node::result(phi as *mut Node),
                                    allocation,
                                );
                                Self::SetLoopPhiRegisterHint_XMMRegister(
                                    this,
                                    phi,
                                    allocation.base.GetDoubleRegister(),
                                );
                                if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                                    {
                                        let mut t_6 = rt::room!(ProcessingState);
                                        MaglevPrintingVisitor::Process((*this).printing_visitor_.op_arrow(), phi, {
                                            Self::GetCurrentState(&raw mut t_6, this);
                                            &raw mut t_6
                                        })
                                    };
                                    ostream::__Cr_op_shl_fn_54236(
                                        op_shl_InstructionOperand_ref(
                                            op_shl_char_traits_i8_i8_ptr(
                                                MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                                                c"phi (new reg) ".as_ptr(),
                                            ),
                                            ValueLocation::operand(Node::result(phi as *mut Node)),
                                        ),
                                        Some(endl_i8_char_traits_i8),
                                    );
                                }
                            }
                        } else {
                            // We'll use a general purpose register for this Phi.
                            if !RegisterFrameState_Register::UnblockedFreeIsEmpty(&raw const (*this).general_registers_)
                            {
                                let allocation = RegisterFrameState_Register::AllocateRegister(
                                    &raw mut (*this).general_registers_,
                                    phi as *mut ValueNode,
                                    RegallocValueNodeInfo::hint(ValueNode::regalloc_info(phi as *const ValueNode)),
                                );
                                ValueLocation::SetAllocated_AllocatedOperand_ref(
                                    Node::result(phi as *mut Node),
                                    allocation,
                                );
                                Self::SetLoopPhiRegisterHint_Register(this, phi, allocation.base.GetRegister());
                                if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                                    {
                                        let mut t_7 = rt::room!(ProcessingState);
                                        MaglevPrintingVisitor::Process((*this).printing_visitor_.op_arrow(), phi, {
                                            Self::GetCurrentState(&raw mut t_7, this);
                                            &raw mut t_7
                                        })
                                    };
                                    ostream::__Cr_op_shl_fn_54236(
                                        op_shl_InstructionOperand_ref(
                                            op_shl_char_traits_i8_i8_ptr(
                                                MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                                                c"phi (new reg) ".as_ptr(),
                                            ),
                                            ValueLocation::operand(Node::result(phi as *mut Node)),
                                        ),
                                        Some(endl_i8_char_traits_i8),
                                    );
                                }
                            }
                        }
                    }
                    ThreadedListBase_Phi_EmptyBase_Iterator_::op_inc(&raw mut begin_13);
                }
                // Finally just use a stack slot.
                let mut begin_14 = ThreadedListBase_Phi_EmptyBase::begin(phis);
                let end_14 = ThreadedListBase_Phi_EmptyBase::end(phis);
                while !begin_14.op_eq(end_14) {
                    'next: {
                        let phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut begin_14);
                        if (*ValueLocation::operand(Node::result(phi as *mut Node))).IsAllocated() {
                            break 'next;
                        }
                        Self::AllocateSpillSlot(this, phi as *mut ValueNode);
                        // TODO(verwaest): Will this be used at all?
                        ValueLocation::SetAllocated_AllocatedOperand(
                            Node::result(phi as *mut Node),
                            RegallocValueNodeInfo::spill_slot(ValueNode::regalloc_info(phi as *const ValueNode)),
                        );
                        if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                            {
                                let mut t_9 = rt::room!(ProcessingState);
                                MaglevPrintingVisitor::Process((*this).printing_visitor_.op_arrow(), phi, {
                                    Self::GetCurrentState(&raw mut t_9, this);
                                    &raw mut t_9
                                })
                            };
                            ostream::__Cr_op_shl_fn_54236(
                                op_shl_InstructionOperand_ref(
                                    op_shl_char_traits_i8_i8_ptr(
                                        MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                                        c"phi (stack) ".as_ptr(),
                                    ),
                                    ValueLocation::operand(Node::result(phi as *mut Node)),
                                ),
                                Some(endl_i8_char_traits_i8),
                            );
                        }
                    }
                    ThreadedListBase_Phi_EmptyBase_Iterator_::op_inc(&raw mut begin_14);
                }
                if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                    op_shl_char_traits_i8_i8_ptr(
                        MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                        c"live regs: ".as_ptr(),
                    );
                    Self::PrintLiveRegs(this);
                    ostream::__Cr_op_shl_fn_54236(
                        MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                        Some(endl_i8_char_traits_i8),
                    );
                }
                RegisterFrameState_Register::clear_blocked(&raw mut (*this).general_registers_);
                RegisterFrameState_XMMRegister::clear_blocked(&raw mut (*this).double_registers_);
            }
            Self::VerifyRegisterState(this);
            (*this).node_it_ = internal_ZoneVector_Node_ptr_61005::begin(BasicBlock::nodes(block));
            while (*this).node_it_ != internal_ZoneVector_Node_ptr_61005::end(BasicBlock::nodes(block)) {
                'next: {
                    let node = *(*this).node_it_;
                    if node.is_null() {
                        break 'next;
                    }
                    if IsDeadNodeToSkip(node) {
                        // We remove unused pure nodes.
                        if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_PrintNodeLabel_ref(
                                    op_shl_char_traits_i8_i8_ptr(
                                        MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                                        c"Removing unused node ".as_ptr(),
                                    ),
                                    &PrintNodeLabel::new(node as *const NodeBase),
                                ),
                                c"\n".as_ptr(),
                            );
                        }
                        if !NodeBase::Is_Identity(node as *const NodeBase) {
                            NodeBase::maglev_ForAllInputsInRegallocAssignmentOrder_Lambda_Lambda_ref_12115_2f95e(
                                node as *mut NodeBase,
                                &mut StraightForwardRegisterAllocator_AllocateRegisters_Lambda { this_: this },
                            );
                        }
                        *(*this).node_it_ = std::ptr::null_mut::<Node>();
                        break 'next;
                    }
                    Self::AllocateNode(this, node as *mut NodeBase);
                }
                (*this).node_it_ = (*this).node_it_.add(1);
            }
            Self::AllocateControlNode(this, BasicBlock::control_node(block), block);
            Self::ApplyPatches(this, block);
            (*this).current_block_id_ = (*this).current_block_id_.wrapping_add(1);
        }
        // Clean up remaining register allocations at the end
        Self::ClearRegisters(this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StraightForwardRegisterAllocator_AllocateRegisters_Lambda {
    pub this_: *mut StraightForwardRegisterAllocator,
}

impl StraightForwardRegisterAllocator_AllocateRegisters_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: NodeBase_InputAllocationPolicy, input: Input) {
        StraightForwardRegisterAllocator::UpdateUse((*this).this_, input);
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn FreeRegistersUsedBy(this: *mut Self, node: *mut ValueNode) {
        if ValueNode::use_double_register(node) {
            RegisterFrameState_XMMRegister::FreeRegistersUsedBy(&raw mut (*this).double_registers_, node);
        } else {
            RegisterFrameState_Register::FreeRegistersUsedBy(&raw mut (*this).general_registers_, node);
        }
    }

    pub unsafe fn UpdateUse_ValueNode_ptr(this: *mut Self, node: *mut ValueNode, input_location: *mut InputLocation) {
        if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_PrintNodeLabel_ref(
                    op_shl_char_traits_i8_i8_ptr(
                        MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                        c"Using ".as_ptr(),
                    ),
                    &PrintNodeLabel::new(&raw const (*node).base.base),
                ),
                c"...\n".as_ptr(),
            );
        }
        let node_info = ValueNode::regalloc_info(node);
        // Update the next use.
        RegallocValueNodeInfo::advance_next_use(node_info, (*input_location).next_use_id());
        if !RegallocValueNodeInfo::has_no_more_uses(node_info) {
            return;
        }
        if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_PrintNodeLabel_ref(
                    op_shl_char_traits_i8_i8_ptr(
                        MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                        c"  freeing ".as_ptr(),
                    ),
                    &PrintNodeLabel::new(&raw const (*node).base.base),
                ),
                c"\n".as_ptr(),
            );
        }
        // If a value is dead, make sure it's cleared.
        Self::FreeRegistersUsedBy(this, node);
        // If the stack slot is a local slot, free it so it can be reused.
        if RegallocValueNodeInfo::is_spilled(node_info) {
            let slot = RegallocValueNodeInfo::spill_slot(node_info);
            if slot.base.index() > 0 {
                let slots: *mut StraightForwardRegisterAllocator_SpillSlots =
                    if slot.base.representation() == machine_representation::kTagged {
                        &raw mut (*this).tagged_
                    } else {
                        &raw mut (*this).untagged_
                    };
                let mut double_slot =
                    IsDoubleRepresentation(NodeBase::properties(&raw const (*node).base.base).value_representation());
                vector_SpillSlotInfo::emplace_back_i32_u32_bool_ref(
                    &raw mut (*slots).free_slots,
                    &mut slot.base.index(),
                    &mut ValueNode::live_range(node).end,
                    &raw mut double_slot,
                );
            }
        }
    }

    pub unsafe fn AllocateEagerDeopt(this: *mut Self, deopt_info: *const EagerDeoptInfo) {
        let mut input = DeoptInfo::input_locations(deopt_info as *const DeoptInfo);
        EagerDeoptInfo::ForEachInput_Lambda_const(
            deopt_info,
            &mut StraightForwardRegisterAllocator_AllocateEagerDeopt_Lambda { this_: this, input: &raw mut input },
        );
        let _cmp = CmpEQImpl_f9cc(input, DeoptInfo::input_locations_end(deopt_info as *const DeoptInfo));
        rt::check!(_cmp, V8_Fatal, c"input == deopt_info.input_locations_end()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StraightForwardRegisterAllocator_AllocateEagerDeopt_Lambda {
    pub this_: *mut StraightForwardRegisterAllocator,
    pub input: *mut *mut InputLocation,
}

impl StraightForwardRegisterAllocator_AllocateEagerDeopt_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        let node_info = ValueNode::regalloc_info(node);
        // We might have dropped this node without spilling it. Spill it now.
        if !RegallocValueNodeInfo::has_register(node_info) && !RegallocValueNodeInfo::is_loadable(node_info) {
            StraightForwardRegisterAllocator::Spill((*this).this_, node);
        }
        ValueLocation::InjectLocation(
            *(*this).input as *mut ValueLocation,
            RegallocValueNodeInfo::allocation(node_info),
        );
        StraightForwardRegisterAllocator::UpdateUse_ValueNode_ptr((*this).this_, node, *(*this).input);
        *(*this).input = (*(*this).input).add(1);
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn AllocateLazyDeopt(this: *mut Self, deopt_info: *const LazyDeoptInfo) {
        let mut input = DeoptInfo::input_locations(deopt_info as *const DeoptInfo);
        LazyDeoptInfo::ForEachInput_Lambda_const(
            deopt_info,
            &mut StraightForwardRegisterAllocator_AllocateLazyDeopt_Lambda { this_: this, input: &raw mut input },
        );
        let _cmp = CmpEQImpl_f9cc(input, DeoptInfo::input_locations_end(deopt_info as *const DeoptInfo));
        rt::check!(_cmp, V8_Fatal, c"input == deopt_info.input_locations_end()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StraightForwardRegisterAllocator_AllocateLazyDeopt_Lambda {
    // Lazy deopts always need spilling, and should
    // always be loaded from their loadable slot.
    pub this_: *mut StraightForwardRegisterAllocator,
    pub input: *mut *mut InputLocation,
}

impl StraightForwardRegisterAllocator_AllocateLazyDeopt_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        // Lazy deopts always need spilling, and should
        // always be loaded from their loadable slot.
        StraightForwardRegisterAllocator::Spill((*this).this_, node);
        ValueLocation::InjectLocation(
            *(*this).input as *mut ValueLocation,
            RegallocValueNodeInfo::loadable_slot(ValueNode::regalloc_info(node)),
        );
        StraightForwardRegisterAllocator::UpdateUse_ValueNode_ptr((*this).this_, node, *(*this).input);
        *(*this).input = (*(*this).input).add(1);
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn AllocateNode(this: *mut Self, node: *mut NodeBase) {
        (*this).current_node_ = node;
        if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_PrintNodeLabel_ref(
                    op_shl_char_traits_i8_i8_ptr(
                        MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                        c"Allocating ".as_ptr(),
                    ),
                    &PrintNodeLabel::new(node),
                ),
                c" inputs...\n".as_ptr(),
            );
        }
        Self::AssignInputs(this, node);
        Self::VerifyInputs(this, node);
        if NodeBase::properties(node).is_call() {
            Self::SpillAndClearRegisters(this);
        }
        // Allocate node output.
        if NodeBase::Is_ValueNode(node) {
            if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                op_shl_char_traits_i8_i8_ptr(
                    MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                    c"Allocating result...\n".as_ptr(),
                );
            }
            Self::AllocateNodeResult(this, NodeBase::Cast_ValueNode(node));
        }
        // Eager deopts might happen after the node result has been set, so allocate
        // them after result allocation.
        if NodeBase::properties(node).can_eager_deopt() {
            if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                op_shl_char_traits_i8_i8_ptr(
                    MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                    c"Allocating eager deopt inputs...\n".as_ptr(),
                );
            }
            Self::AllocateEagerDeopt(this, NodeBase::eager_deopt_info(node));
        }
        // Lazy deopts are semantically after the node, so allocate them last.
        if NodeBase::properties(node).can_lazy_deopt() {
            if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                op_shl_char_traits_i8_i8_ptr(
                    MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                    c"Allocating lazy deopt inputs...\n".as_ptr(),
                );
            }
            // Ensure all values live from a throwing node across its catch block are
            // spilled so they can properly be merged after the catch block.
            if NodeBase::properties(node).can_throw() {
                let info = NodeBase::exception_handler_info(node);
                if ExceptionHandlerInfo::HasExceptionHandler(info)
                    && !ExceptionHandlerInfo::ShouldLazyDeopt(info)
                    && !NodeBase::properties(node).is_call()
                {
                    let mut block = ExceptionHandlerInfo::catch_block(info);
                    let mut spill =
                        StraightForwardRegisterAllocator_AllocateNode_Lambda { block: &raw mut block, this_: this };
                    RegisterFrameState_Register::maglev_ForEachUsedRegister_Lambda_ref_Lambda_ref_const_86_3c745(
                        &raw const (*this).general_registers_,
                        &raw mut spill,
                    );
                    RegisterFrameState_XMMRegister::maglev_ForEachUsedRegister_Lambda_ref_Lambda_ref_const_86_cff81(
                        &raw const (*this).double_registers_,
                        &raw mut spill,
                    );
                }
            }
            Self::AllocateLazyDeopt(this, NodeBase::lazy_deopt_info(node));
        }
        // Make sure to save snapshot after allocate eager deopt registers.
        if NodeBase::properties(node).needs_register_snapshot() {
            Self::SaveRegisterSnapshot(this, node);
        }
        if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
            {
                let mut t_1 = rt::room!(ProcessingState);
                MaglevPrintingVisitor::Process_NodeBase_ptr((*this).printing_visitor_.op_arrow(), node, {
                    Self::GetCurrentState(&raw mut t_1, this);
                    &raw mut t_1
                })
            };
            op_shl_char_traits_i8_i8_ptr(
                MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                c"live regs: ".as_ptr(),
            );
            Self::PrintLiveRegs(this);
            op_shl_char_traits_i8_i8_ptr(
                MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                c"\n".as_ptr(),
            );
        }
        RegisterFrameState_Register::clear_blocked(&raw mut (*this).general_registers_);
        RegisterFrameState_XMMRegister::clear_blocked(&raw mut (*this).double_registers_);
        Self::VerifyRegisterState(this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StraightForwardRegisterAllocator_AllocateNode_Lambda {
    pub block: *mut *mut BasicBlock,
    pub this_: *mut StraightForwardRegisterAllocator,
}

impl StraightForwardRegisterAllocator_AllocateNode_Lambda {
    #[inline]
    pub unsafe fn call_Register(this: *const Self, reg: Register, node: *mut ValueNode) {
        if ValueNode::live_range(node).end < BasicBlock::first_id(*(*this).block) {
            return;
        }
        StraightForwardRegisterAllocator::Spill((*this).this_, node);
    }

    #[inline]
    pub unsafe fn call_XMMRegister(this: *const Self, reg: XMMRegister, node: *mut ValueNode) {
        if ValueNode::live_range(node).end < BasicBlock::first_id(*(*this).block) {
            return;
        }
        StraightForwardRegisterAllocator::Spill((*this).this_, node);
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn DropRegisterValueAtEnd_Register(this: *mut Self, reg: Register, force_spill: bool) {
        let list: *mut RegisterFrameState_Register = Self::GetRegisterFrameState_Register(this);
        RegisterFrameState_Register::unblock(list, reg);
        if !RegisterFrameState_Register::free(list).has(reg) {
            let node = RegisterFrameState_Register::GetValue(list, reg);
            // If the register is not live after the current node, just remove its
            // value.
            if Self::IsCurrentNodeLastUseOf(this, node) {
                RegallocValueNodeInfo::RemoveRegister(ValueNode::regalloc_info(node), reg);
            } else {
                Self::DropRegisterValue_Register(this, list, reg, force_spill);
            }
            RegisterFrameState_Register::AddToFree(list, reg);
        }
    }

    pub unsafe fn DropRegisterValueAtEnd_XMMRegister(this: *mut Self, reg: XMMRegister, force_spill: bool) {
        let list: *mut RegisterFrameState_XMMRegister = Self::GetRegisterFrameState_XMMRegister(this);
        RegisterFrameState_XMMRegister::unblock(list, reg);
        if !RegisterFrameState_XMMRegister::free(list).has(reg) {
            let node = RegisterFrameState_XMMRegister::GetValue(list, reg);
            // If the register is not live after the current node, just remove its
            // value.
            if Self::IsCurrentNodeLastUseOf(this, node) {
                RegallocValueNodeInfo::RemoveRegister_XMMRegister(ValueNode::regalloc_info(node), reg);
            } else {
                Self::DropRegisterValue_XMMRegister_RegisterFrameState_XMMRegister_ref_XMMRegister_(
                    this,
                    list,
                    reg,
                    force_spill,
                );
            }
            RegisterFrameState_XMMRegister::AddToFree(list, reg);
        }
    }

    pub unsafe fn AllocateNodeResult(this: *mut Self, node: *mut ValueNode) {
        RegallocValueNodeInfo::SetNoSpill(ValueNode::regalloc_info(node));
        let operand =
            UnallocatedOperand::cast_InstructionOperand_ref(ValueLocation::operand(Node::result(node as *mut Node)));
        if operand.basic_policy() as i32 == UnallocatedOperand::FIXED_SLOT as i32 {
            // Set the stack slot to exactly where the value is.
            let location = AllocatedOperand::new(
                LocationOperand::STACK_SLOT,
                ValueNode::GetMachineRepresentation(node),
                operand.fixed_slot_index(),
            );
            ValueLocation::SetAllocated_AllocatedOperand_ref(Node::result(node as *mut Node), location);
            RegallocValueNodeInfo::Spill(ValueNode::regalloc_info(node), location);
            let idx: i32 = operand.fixed_slot_index();
            if idx > 0 {
                rt::check!(ValueNode::is_tagged(node), V8_Fatal, c"node->is_tagged()");
                let _cmp = CmpGEImpl_i32_i32(idx, (*this).tagged_.top);
                rt::check!(_cmp, V8_Fatal, c"idx >= tagged_.top");
                let mut i = (*this).tagged_.top;
                while i < idx {
                    let mut double_slot = IsDoubleRepresentation(
                        NodeBase::properties(&raw const (*node).base.base).value_representation(),
                    );
                    vector_SpillSlotInfo::emplace_back_i32_ref_u32_bool_ref(
                        &raw mut (*this).tagged_.free_slots,
                        &raw mut i,
                        &mut ValueNode::live_range(node).start,
                        &raw mut double_slot,
                    );
                    i = i.wrapping_add(1);
                }
                (*this).tagged_.top = idx.wrapping_add(1);
            }
            return;
        }
        match operand.extended_policy() {
            UnallocatedOperand::FIXED_REGISTER => {
                let r = RegisterBase_Register_16::from_code(operand.fixed_register_index() as i8);
                Self::DropRegisterValueAtEnd_Register(this, r, false);
                ValueLocation::SetAllocated_AllocatedOperand(
                    Node::result(node as *mut Node),
                    Self::ForceAllocate(this, r, node),
                );
            }
            UnallocatedOperand::MUST_HAVE_REGISTER => {
                ValueLocation::SetAllocated_AllocatedOperand(
                    Node::result(node as *mut Node),
                    Self::AllocateRegisterAtEnd(this, node),
                );
            }
            UnallocatedOperand::SAME_AS_INPUT => {
                let input = NodeBase::input(&raw mut (*node).base.base, operand.input_index());
                ValueLocation::SetAllocated_AllocatedOperand(
                    Node::result(node as *mut Node),
                    Self::ForceAllocate_ConstInput(this, ConstInput::new(input), node),
                );
                // Clear any hint that (probably) comes from this constraint.
                if RegallocValueNodeInfo::has_hint(ValueNode::regalloc_info(node)) {
                    RegallocValueNodeInfo::clear_hint(ValueNode::regalloc_info(input.node()));
                }
            }
            UnallocatedOperand::FIXED_FP_REGISTER => {
                let r = RegisterBase_XMMRegister_16::from_code(operand.fixed_register_index() as i8);
                Self::DropRegisterValueAtEnd_XMMRegister(this, r, false);
                ValueLocation::SetAllocated_AllocatedOperand(
                    Node::result(node as *mut Node),
                    Self::ForceAllocate_XMMRegister_ValueNode_ptr(this, r, node),
                );
            }
            UnallocatedOperand::NONE => {}
            UnallocatedOperand::MUST_HAVE_SLOT
            | UnallocatedOperand::REGISTER_OR_SLOT
            | UnallocatedOperand::REGISTER_OR_SLOT_OR_CONSTANT => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        // Immediately kill the register use if the node doesn't have a valid
        // live-range.
        // TODO(verwaest): Remove once we can avoid allocating such registers.
        if !ValueNode::has_valid_live_range(node)
            && InstructionOperand::IsAnyRegister(ValueLocation::operand(Node::result(node as *mut Node)))
        {
            Self::FreeRegistersUsedBy(this, node);
        }
    }

    pub unsafe fn DropRegisterValue_Register(
        this: *mut Self,
        registers: *mut RegisterFrameState_Register,
        reg: Register,
        force_spill: bool,
    ) {
        let node = RegisterFrameState_Register::GetValue(registers, reg);
        if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_PrintNodeLabel_ref(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_Register_const_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                                c"  dropping ".as_ptr(),
                            ),
                            reg,
                        ),
                        c" value ".as_ptr(),
                    ),
                    &PrintNodeLabel::new(&raw const (*node).base.base),
                ),
                c"\n".as_ptr(),
            );
        }
        let mach_repr = ValueNode::GetMachineRepresentation(node);
        // Remove the register from the node's list.
        RegallocValueNodeInfo::RemoveRegister(ValueNode::regalloc_info(node), reg);
        // Return if the removed value already has another register or is loadable
        // from memory.
        if RegallocValueNodeInfo::has_register(ValueNode::regalloc_info(node))
            || RegallocValueNodeInfo::is_loadable(ValueNode::regalloc_info(node))
        {
            return;
        }
        // Try to move the value to another register. Do so without blocking that
        // register, as we may still want to use it elsewhere.
        if !RegisterFrameState_Register::UnblockedFreeIsEmpty(registers) && !force_spill {
            let mut target_reg: Register = RegisterFrameState_Register::unblocked_free(registers).first();
            let hint_reg = RegallocValueNodeInfo::GetRegisterHint_Register(ValueNode::regalloc_info(node));
            if hint_reg.base.is_valid() && RegisterFrameState_Register::unblocked_free(registers).has(hint_reg) {
                target_reg = hint_reg;
            }
            RegisterFrameState_Register::RemoveFromFree(registers, target_reg);
            RegisterFrameState_Register::SetValueWithoutBlocking(registers, target_reg, node);
            // Emit a gapmove.
            let source = AllocatedOperand::new(LocationOperand::REGISTER, mach_repr, reg.base.code() as i32);
            let target = AllocatedOperand::new(LocationOperand::REGISTER, mach_repr, target_reg.base.code() as i32);
            Self::AddMoveBeforeCurrentNode(this, node, source.base.base, target);
            return;
        }
        // If all else fails, spill the value.
        Self::Spill(this, node);
    }

    pub unsafe fn DropRegisterValue_XMMRegister_RegisterFrameState_XMMRegister_ref_XMMRegister_(
        this: *mut Self,
        registers: *mut RegisterFrameState_XMMRegister,
        reg: XMMRegister,
        force_spill: bool,
    ) {
        let node = RegisterFrameState_XMMRegister::GetValue(registers, reg);
        if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_PrintNodeLabel_ref(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_XMMRegister_const_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                                c"  dropping ".as_ptr(),
                            ),
                            reg,
                        ),
                        c" value ".as_ptr(),
                    ),
                    &PrintNodeLabel::new(&raw const (*node).base.base),
                ),
                c"\n".as_ptr(),
            );
        }
        let mach_repr = ValueNode::GetMachineRepresentation(node);
        // Remove the register from the node's list.
        RegallocValueNodeInfo::RemoveRegister_XMMRegister(ValueNode::regalloc_info(node), reg);
        // Return if the removed value already has another register or is loadable
        // from memory.
        if RegallocValueNodeInfo::has_register(ValueNode::regalloc_info(node))
            || RegallocValueNodeInfo::is_loadable(ValueNode::regalloc_info(node))
        {
            return;
        }
        // Try to move the value to another register. Do so without blocking that
        // register, as we may still want to use it elsewhere.
        if !RegisterFrameState_XMMRegister::UnblockedFreeIsEmpty(registers) && !force_spill {
            let mut target_reg: XMMRegister = RegisterFrameState_XMMRegister::unblocked_free(registers).first();
            let hint_reg = RegallocValueNodeInfo::GetRegisterHint_XMMRegister(ValueNode::regalloc_info(node));
            if hint_reg.base.is_valid() && RegisterFrameState_XMMRegister::unblocked_free(registers).has(hint_reg) {
                target_reg = hint_reg;
            }
            RegisterFrameState_XMMRegister::RemoveFromFree(registers, target_reg);
            RegisterFrameState_XMMRegister::SetValueWithoutBlocking(registers, target_reg, node);
            // Emit a gapmove.
            let source = AllocatedOperand::new(LocationOperand::REGISTER, mach_repr, reg.base.code() as i32);
            let target = AllocatedOperand::new(LocationOperand::REGISTER, mach_repr, target_reg.base.code() as i32);
            Self::AddMoveBeforeCurrentNode(this, node, source.base.base, target);
            return;
        }
        // If all else fails, spill the value.
        Self::Spill(this, node);
    }

    pub unsafe fn DropRegisterValue(this: *mut Self, reg: Register) {
        Self::DropRegisterValue_Register(this, &raw mut (*this).general_registers_, reg, false);
    }

    pub unsafe fn DropRegisterValue_XMMRegister(this: *mut Self, reg: XMMRegister) {
        Self::DropRegisterValue_XMMRegister_RegisterFrameState_XMMRegister_ref_XMMRegister_(
            this,
            &raw mut (*this).double_registers_,
            reg,
            false,
        );
    }

    pub unsafe fn InitializeBranchTargetPhis(this: *mut Self, predecessor_id: i32, target: *mut BasicBlock) {
        if !BasicBlock::has_phi(target) {
            return;
        }
        // Phi moves are emitted by resolving all phi moves as a single parallel move,
        // which means we shouldn't update register state as we go (as if we were
        // emitting a series of serialised moves) but rather take 'old' register
        // state as the phi input.
        let phis: *mut ThreadedListBase_Phi_EmptyBase = BasicBlock::phis(target);
        let mut phi_it = ThreadedListBase_Phi_EmptyBase::begin(phis);
        while !{
            let a_1 = ThreadedListBase_Phi_EmptyBase::end(phis);
            phi_it.op_eq(a_1)
        } {
            let phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut phi_it);
            if !ValueNode::has_valid_live_range(phi as *const ValueNode) {
                // We might still have left over dead Phis, due to phis being kept
                // alive by deopts that the representation analysis dropped. Clear
                // them out now.
                phi_it = ThreadedListBase_Phi_EmptyBase::RemoveAt(phis, phi_it);
            } else {
                let input = NodeBase::input(&raw mut (*phi).base.base, predecessor_id);
                ValueLocation::InjectLocation(
                    input.location() as *mut ValueLocation,
                    RegallocValueNodeInfo::allocation(ValueNode::regalloc_info(input.node())),
                );
                ThreadedListBase_Phi_EmptyBase_Iterator_::op_inc(&raw mut phi_it);
            }
        }
    }

    pub unsafe fn InitializeConditionalBranchTarget(
        this: *mut Self,
        control_node: *mut ConditionalControlNode,
        target: *mut BasicBlock,
    ) {
        if BasicBlock::has_state(target) {
            // Not a fall-through branch, copy the state over.
            Self::InitializeBranchTargetRegisterValues(this, control_node as *mut ControlNode, target);
            return;
        }
        if BasicBlock::is_edge_split_block(target) {
            Self::InitializeEmptyBlockRegisterValues(this, control_node as *mut ControlNode, target);
        }
    }

    pub unsafe fn AllocateControlNode(this: *mut Self, node: *mut ControlNode, block: *mut BasicBlock) {
        (*this).current_node_ = node as *mut NodeBase;
        if NodeBase::Is_Abort(node as *const NodeBase) {
            if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                {
                    let mut t_1 = rt::room!(ProcessingState);
                    MaglevPrintingVisitor::Process_ControlNode_ptr((*this).printing_visitor_.op_arrow(), node, {
                        Self::GetCurrentState(&raw mut t_1, this);
                        &raw mut t_1
                    })
                };
            }
        } else if NodeBase::Is_Deopt(node as *const NodeBase) {
            Self::AllocateEagerDeopt(this, NodeBase::eager_deopt_info(node as *mut NodeBase));
            if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                {
                    let mut t_2 = rt::room!(ProcessingState);
                    MaglevPrintingVisitor::Process_ControlNode_ptr((*this).printing_visitor_.op_arrow(), node, {
                        Self::GetCurrentState(&raw mut t_2, this);
                        &raw mut t_2
                    })
                };
            }
        } else if NodeBase::Is_Throw(node as *const NodeBase) {
            Self::AllocateNode(this, node as *mut NodeBase);
        } else {
            let unconditional = NodeBase::TryCast_UnconditionalControlNode(node as *mut NodeBase);
            if !unconditional.is_null() {
                let predecessor_id = BasicBlock::predecessor_id(block);
                let target = UnconditionalControlNode::target(unconditional);
                if BasicBlock::has_state(target) {
                    // Not a fallthrough.
                    Self::InitializeBranchTargetPhis(this, predecessor_id, target);
                    Self::MergeRegisterValues(this, unconditional as *mut ControlNode, target, predecessor_id);
                    if BasicBlock::has_phi(target) {
                        let range_1: *mut ThreadedListBase_Phi_EmptyBase = BasicBlock::phis(target);
                        let mut begin_1 = ThreadedListBase_Phi_EmptyBase::begin(range_1);
                        let end_1 = ThreadedListBase_Phi_EmptyBase::end(range_1);
                        while !begin_1.op_eq(end_1) {
                            let phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
                            Self::UpdateUse(this, NodeBase::input(&raw mut (*phi).base.base, predecessor_id));
                            ThreadedListBase_Phi_EmptyBase_Iterator_::op_inc(&raw mut begin_1);
                        }
                    }
                } else if BasicBlock::is_edge_split_block(target) {
                    // MaglevOptimizer can rewrite control flow when folding conditionals.
                    // This can make a spurious edge split block connected by unconditional
                    // jumps.
                    // TODO(victorgomes): consider eliminating those empty blocks before
                    // regalloc.
                    Self::InitializeEmptyBlockRegisterValues(this, node, target);
                }
                // For JumpLoops, now update the uses of any node used in, but not defined
                // in the loop. This makes sure that such nodes' lifetimes are extended to
                // the entire body of the loop. This must be after phi initialisation so
                // that value dropping in the phi initialisation doesn't think these
                // extended lifetime nodes are dead.
                let jump_loop = NodeBase::TryCast_JumpLoop(node as *mut NodeBase);
                if !jump_loop.is_null() {
                    let range_2 = JumpLoop::used_nodes(jump_loop);
                    for mut input_pair in rt::values(range_2.begin(), range_2.end()) {
                        let input_node = input_pair.first;
                        let input_location: *mut InputLocation = &raw mut input_pair.second;
                        if !RegallocValueNodeInfo::has_register(ValueNode::regalloc_info(input_node))
                            && !RegallocValueNodeInfo::is_loadable(ValueNode::regalloc_info(input_node))
                        {
                            // If the value isn't loadable by the end of a loop (this can happen
                            // e.g. when a deferred throw doesn't spill it, and an exception
                            // handler drops the value)
                            Self::Spill(this, input_node);
                        }
                        Self::UpdateUse_ValueNode_ptr(this, input_node, input_location);
                    }
                }
                if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                    {
                        let mut t_3 = rt::room!(ProcessingState);
                        MaglevPrintingVisitor::Process_ControlNode_ptr((*this).printing_visitor_.op_arrow(), node, {
                            Self::GetCurrentState(&raw mut t_3, this);
                            &raw mut t_3
                        })
                    };
                }
            } else {
                Self::AssignInputs(this, node as *mut NodeBase);
                Self::VerifyInputs(this, node as *mut NodeBase);
                if NodeBase::properties(node as *const NodeBase).is_call() {
                    Self::SpillAndClearRegisters(this);
                }
                RegisterFrameState_Register::clear_blocked(&raw mut (*this).general_registers_);
                RegisterFrameState_XMMRegister::clear_blocked(&raw mut (*this).double_registers_);
                Self::VerifyRegisterState(this);
                if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                    {
                        let mut t_4 = rt::room!(ProcessingState);
                        MaglevPrintingVisitor::Process_ControlNode_ptr((*this).printing_visitor_.op_arrow(), node, {
                            Self::GetCurrentState(&raw mut t_4, this);
                            &raw mut t_4
                        })
                    };
                }
                // Finally, initialize the merge states of branch targets, including the
                // fallthrough, with the final state after all allocation
                let conditional = NodeBase::TryCast_BranchControlNode(node as *mut NodeBase);
                if !conditional.is_null() {
                    Self::InitializeConditionalBranchTarget(
                        this,
                        conditional as *mut ConditionalControlNode,
                        BranchControlNode::if_true(conditional),
                    );
                    Self::InitializeConditionalBranchTarget(
                        this,
                        conditional as *mut ConditionalControlNode,
                        BranchControlNode::if_false(conditional),
                    );
                } else {
                    let control_node = NodeBase::TryCast_Switch(node as *mut NodeBase);
                    if !control_node.is_null() {
                        let targets = Switch::targets(control_node) as *const BasicBlockRef;
                        let mut i: i32 = 0;
                        while i < Switch::size(control_node) {
                            Self::InitializeConditionalBranchTarget(
                                this,
                                &raw mut (*control_node).base.base.base,
                                BasicBlockRef::block_ptr(targets.offset(i as isize)),
                            );
                            i = i.wrapping_add(1);
                        }
                        if Switch::has_fallthrough(control_node) {
                            Self::InitializeConditionalBranchTarget(
                                this,
                                &raw mut (*control_node).base.base.base,
                                Switch::fallthrough(control_node),
                            );
                        }
                    }
                }
            }
        }
        Self::VerifyRegisterState(this);
    }

    pub unsafe fn SetLoopPhiRegisterHint_Register(this: *mut Self, phi: *mut Phi, reg: Register) {
        let hint = UnallocatedOperand::new_ExtendedPolicy_i32_i32(
            UnallocatedOperand::FIXED_REGISTER,
            reg.base.code() as i32,
            kNoVreg,
        );
        let mut range_1 = NodeBase::inputs(&raw mut (*phi).base.base);
        let mut begin_1 = ranges_transform_view_iota_view_i32_i32_Lambda_c584e::begin(&raw mut range_1);
        let end_1 = ranges_transform_view_iota_view_i32_i32_Lambda_c584e::end(&raw mut range_1);
        while !ranges_op_eq___iterator_0_ref___iterator_0_ref_f41a5(begin_1, end_1) {
            let input: Input = begin_1.op_deref();
            if NodeBase::id(&raw const (*input.node()).base.base) > NodeBase::id(&raw const (*phi).base.base) {
                ValueNode::SetHint(input.node(), hint.base);
            }
            ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_7606a::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn SetLoopPhiRegisterHint_XMMRegister(this: *mut Self, phi: *mut Phi, reg: XMMRegister) {
        let hint = UnallocatedOperand::new_ExtendedPolicy_i32_i32(
            UnallocatedOperand::FIXED_FP_REGISTER,
            reg.base.code() as i32,
            kNoVreg,
        );
        let mut range_1 = NodeBase::inputs(&raw mut (*phi).base.base);
        let mut begin_1 = ranges_transform_view_iota_view_i32_i32_Lambda_c584e::begin(&raw mut range_1);
        let end_1 = ranges_transform_view_iota_view_i32_i32_Lambda_c584e::end(&raw mut range_1);
        while !ranges_op_eq___iterator_0_ref___iterator_0_ref_f41a5(begin_1, end_1) {
            let input: Input = begin_1.op_deref();
            if NodeBase::id(&raw const (*input.node()).base.base) > NodeBase::id(&raw const (*phi).base.base) {
                ValueNode::SetHint(input.node(), hint.base);
            }
            ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_7606a::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn TryAllocateToInput(this: *mut Self, phi: *mut Phi) {
        // Try allocate phis to a register used by any of the inputs.
        let mut range_1 = NodeBase::inputs(&raw mut (*phi).base.base);
        let mut begin_1 = ranges_transform_view_iota_view_i32_i32_Lambda_c584e::begin(&raw mut range_1);
        let end_1 = ranges_transform_view_iota_view_i32_i32_Lambda_c584e::end(&raw mut range_1);
        while !ranges_op_eq___iterator_0_ref___iterator_0_ref_f41a5(begin_1, end_1) {
            let input: Input = begin_1.op_deref();
            if InstructionOperand::IsRegister(input.operand()) {
                // We assume Phi nodes only point to tagged values, and so they use a
                // general register.
                let reg = ValueLocation::AssignedGeneralRegister(input.location() as *const ValueLocation);
                if RegisterFrameState_Register::unblocked_free(&raw const (*this).general_registers_).has(reg) {
                    ValueLocation::SetAllocated_AllocatedOperand(
                        Node::result(phi as *mut Node),
                        Self::ForceAllocate(this, reg, phi as *mut ValueNode),
                    );
                    Self::SetLoopPhiRegisterHint_Register(this, phi, reg);
                    if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                        {
                            let mut t_2 = rt::room!(ProcessingState);
                            MaglevPrintingVisitor::Process((*this).printing_visitor_.op_arrow(), phi, {
                                Self::GetCurrentState(&raw mut t_2, this);
                                &raw mut t_2
                            })
                        };
                        ostream::__Cr_op_shl_fn_54236(
                            op_shl_InstructionOperand_ref(
                                op_shl_char_traits_i8_i8_ptr(
                                    MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                                    c"phi (reuse) ".as_ptr(),
                                ),
                                input.operand(),
                            ),
                            Some(endl_i8_char_traits_i8),
                        );
                    }
                    return;
                }
            }
            ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_7606a::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn AddMoveBeforeCurrentNode(
        this: *mut Self,
        mut node: *mut ValueNode,
        source: InstructionOperand,
        mut target: AllocatedOperand,
    ) {
        let mut gap_move = std::ptr::null_mut::<Node>();
        if source.IsConstant() {
            if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_PrintNodeLabel_ref(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_InstructionOperand_ref(
                                op_shl_char_traits_i8_i8_ptr(
                                    MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                                    c"  constant gap move: ".as_ptr(),
                                ),
                                &raw const target.base.base,
                            ),
                            c" ← ".as_ptr(),
                        ),
                        &PrintNodeLabel::new(&raw const (*node).base.base),
                    ),
                    Some(endl_i8_char_traits_i8),
                );
            }
            gap_move = &raw mut (*NodeBase::New_ConstantGapMove_2bda(
                MaglevCompilationInfo::zone((*this).compilation_info_),
                0,
                &raw mut node,
                &raw mut target,
            ))
            .base
            .base
            .base
            .base;
        } else {
            if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_InstructionOperand_ref(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_PrintNodeLabel_ref(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_InstructionOperand_ref(
                                        op_shl_char_traits_i8_i8_ptr(
                                            MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                                            c"  gap move: ".as_ptr(),
                                        ),
                                        &raw const target.base.base,
                                    ),
                                    c" ← ".as_ptr(),
                                ),
                                &PrintNodeLabel::new(&raw const (*node).base.base),
                            ),
                            c":".as_ptr(),
                        ),
                        &raw const source,
                    ),
                    Some(endl_i8_char_traits_i8),
                );
            }
            gap_move = &raw mut (*NodeBase::New_GapMove_5488(
                MaglevCompilationInfo::zone((*this).compilation_info_),
                0,
                &mut AllocatedOperand::cast_InstructionOperand_ref(&raw const source),
                &raw mut target,
            ))
            .base
            .base
            .base
            .base;
        }
        NodeBase::set_regalloc_info(
            gap_move as *mut NodeBase,
            Zone::New_RegallocNodeInfo_Zone_ptr_i32(
                MaglevCompilationInfo::zone((*this).compilation_info_),
                &mut MaglevCompilationInfo::zone((*this).compilation_info_),
                &mut NodeBase::input_count(gap_move as *const NodeBase),
            ),
        );
        if MaglevCompilationInfo::has_graph_labeller((*this).compilation_info_) {
            MaglevGraphLabeller::RegisterNode(Self::graph_labeller(this), gap_move as *const NodeBase);
        }
        let block = *internal_ZoneVector_BasicBlock_ptr_8d3f0::op_index(
            Graph::blocks((*this).graph_),
            (*this).current_block_id_ as usize,
        );
        if (*this).node_it_ == internal_ZoneVector_Node_ptr_61005::end(BasicBlock::nodes(block)) {
            // We're at the control node, so append instead.
            internal_ZoneVector_Node_ptr_61005::internal_push_back_Node_ptr_ref_49493(
                BasicBlock::nodes(block),
                &raw const gap_move,
            );
            (*this).node_it_ = internal_ZoneVector_Node_ptr_61005::end(BasicBlock::nodes(block));
        } else {
            // We should not add any gap move before a GetSecondReturnedValue.
            ZoneVector_BlockPatch::emplace_back_isize_Node_ptr_ref(
                &raw mut (*this).patches_,
                &mut rt::ptr_diff(
                    (*this).node_it_,
                    internal_ZoneVector_Node_ptr_61005::begin(BasicBlock::nodes(block)),
                ),
                &raw mut gap_move,
            );
        }
    }

    pub unsafe fn Spill(this: *mut Self, node: *mut ValueNode) {
        if RegallocValueNodeInfo::is_loadable(ValueNode::regalloc_info(node)) {
            return;
        }
        Self::AllocateSpillSlot(this, node);
        if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
            ostream::__Cr_op_shl_fn_54236(
                op_shl_PrintNodeLabel_ref(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_InstructionOperand_ref(
                            op_shl_char_traits_i8_i8_ptr(
                                MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                                c"  spill: ".as_ptr(),
                            ),
                            &RegallocValueNodeInfo::spill_slot(ValueNode::regalloc_info(node)).base.base,
                        ),
                        c" ← ".as_ptr(),
                    ),
                    &PrintNodeLabel::new(&raw const (*node).base.base),
                ),
                Some(endl_i8_char_traits_i8),
            );
        }
    }

    pub unsafe fn AssignFixedInput(this: *mut Self, input: Input) {
        let operand = UnallocatedOperand::cast_InstructionOperand_ref(input.operand());
        let node: *mut ValueNode = input.node();
        let location = RegallocValueNodeInfo::allocation(ValueNode::regalloc_info(node));
        match operand.extended_policy() {
            UnallocatedOperand::MUST_HAVE_REGISTER => {
                // Allocated in AssignArbitraryRegisterInput.
                if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_PrintNodeLabel_ref(
                            op_shl_char_traits_i8_i8_ptr(
                                MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                                c"- ".as_ptr(),
                            ),
                            &PrintNodeLabel::new(&raw const (*input.node()).base.base),
                        ),
                        c" has arbitrary register\n".as_ptr(),
                    );
                }
                return;
            }
            UnallocatedOperand::REGISTER_OR_SLOT_OR_CONSTANT => {
                // Allocated in AssignAnyInput.
                if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_PrintNodeLabel_ref(
                            op_shl_char_traits_i8_i8_ptr(
                                MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                                c"- ".as_ptr(),
                            ),
                            &PrintNodeLabel::new(&raw const (*input.node()).base.base),
                        ),
                        c" has arbitrary location\n".as_ptr(),
                    );
                }
                return;
            }
            UnallocatedOperand::FIXED_REGISTER => {
                let reg = RegisterBase_Register_16::from_code(operand.fixed_register_index() as i8);
                ValueLocation::SetAllocated_AllocatedOperand(
                    input.location() as *mut ValueLocation,
                    Self::ForceAllocate(this, reg, node),
                );
            }
            UnallocatedOperand::FIXED_FP_REGISTER => {
                let reg = RegisterBase_XMMRegister_16::from_code(operand.fixed_register_index() as i8);
                ValueLocation::SetAllocated_AllocatedOperand(
                    input.location() as *mut ValueLocation,
                    Self::ForceAllocate_XMMRegister_ValueNode_ptr(this, reg, node),
                );
            }
            UnallocatedOperand::REGISTER_OR_SLOT
            | UnallocatedOperand::SAME_AS_INPUT
            | UnallocatedOperand::NONE
            | UnallocatedOperand::MUST_HAVE_SLOT => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_InstructionOperand_ref(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_PrintNodeLabel_ref(
                            op_shl_char_traits_i8_i8_ptr(
                                MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                                c"- ".as_ptr(),
                            ),
                            &PrintNodeLabel::new(&raw const (*input.node()).base.base),
                        ),
                        c" in forced ".as_ptr(),
                    ),
                    input.operand(),
                ),
                c"\n".as_ptr(),
            );
        }
        let allocated = AllocatedOperand::cast_InstructionOperand_ref(input.operand());
        if InstructionOperand::op_ne(&raw const location, &raw const allocated.base.base) {
            Self::AddMoveBeforeCurrentNode(this, node, location, allocated);
        }
        Self::UpdateUse(this, input);
        // Clear any hint that (probably) comes from this fixed use.
        RegallocValueNodeInfo::clear_hint(ValueNode::regalloc_info(input.node()));
    }

    pub unsafe fn MarkAsClobbered(this: *mut Self, node: *mut ValueNode, location: *const AllocatedOperand) {
        if ValueNode::use_double_register(node) {
            let reg: XMMRegister = (*location).base.GetDoubleRegister();
            Self::DropRegisterValue_XMMRegister(this, reg);
            RegisterFrameState_XMMRegister::AddToFree(&raw mut (*this).double_registers_, reg);
        } else {
            let reg: Register = (*location).base.GetRegister();
            Self::DropRegisterValue(this, reg);
            RegisterFrameState_Register::AddToFree(&raw mut (*this).general_registers_, reg);
        }
    }
}

pub unsafe fn SameAsInput(node: *mut ValueNode, input: Input) -> bool {
    let operand =
        UnallocatedOperand::cast_InstructionOperand_ref(ValueLocation::operand(Node::result(node as *mut Node)));
    operand.HasSameAsInputPolicy() && input.op_eq(NodeBase::input(&raw mut (*node).base.base, operand.input_index()))
}

pub unsafe fn InputHint(node: *mut NodeBase, input: Input) -> InstructionOperand {
    let value_node = NodeBase::TryCast_ValueNode(node);
    if value_node.is_null() {
        return *RegallocValueNodeInfo::hint(ValueNode::regalloc_info(input.node()));
    }
    if SameAsInput(value_node, input) {
        *RegallocValueNodeInfo::hint(ValueNode::regalloc_info(value_node))
    } else {
        *RegallocValueNodeInfo::hint(ValueNode::regalloc_info(input.node()))
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn AssignArbitraryRegisterInput(this: *mut Self, mut result_node: *mut NodeBase, mut input: Input) {
        // Already assigned in AssignFixedInput
        if !(*input.operand()).IsUnallocated() {
            return;
        }
        let operand = UnallocatedOperand::cast_InstructionOperand_ref(input.operand());
        if operand.extended_policy() as i32 == UnallocatedOperand::REGISTER_OR_SLOT_OR_CONSTANT as i32 {
            // Allocated in AssignAnyInput.
            return;
        }
        let mut node: *mut ValueNode = input.node();
        let mut is_clobbered = ValueLocation::Cloberred(input.location() as *mut ValueLocation);
        let location = StraightForwardRegisterAllocator_AssignArbitraryRegisterInput_Lambda::call(
            &StraightForwardRegisterAllocator_AssignArbitraryRegisterInput_Lambda {
                result_node: &raw mut result_node,
                input: &raw mut input,
                is_clobbered: &raw mut is_clobbered,
                node: &raw mut node,
                this_: this,
            },
        );
        ValueLocation::SetAllocated_AllocatedOperand_ref(input.location() as *mut ValueLocation, location);
        Self::UpdateUse(this, input);
        // Only need to mark the location as clobbered if the node wasn't already
        // killed by UpdateUse.
        if is_clobbered && !RegallocValueNodeInfo::has_no_more_uses(ValueNode::regalloc_info(node)) {
            Self::MarkAsClobbered(this, node, &raw const location);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StraightForwardRegisterAllocator_AssignArbitraryRegisterInput_Lambda {
    pub result_node: *mut *mut NodeBase,
    pub input: *mut Input,
    pub is_clobbered: *mut bool,
    pub node: *mut *mut ValueNode,
    pub this_: *mut StraightForwardRegisterAllocator,
}

impl StraightForwardRegisterAllocator_AssignArbitraryRegisterInput_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> AllocatedOperand {
        let mut existing_register_location = InstructionOperand::new();
        let hint = InputHint(*(*this).result_node, *(*this).input);
        if *(*this).is_clobbered {
            // For clobbered inputs, we want to pick a different register than
            // non-clobbered inputs, so that we don't clobber those.
            existing_register_location = if ValueNode::use_double_register(*(*this).node) {
                RegisterFrameState_XMMRegister::TryChooseUnblockedInputRegister(
                    &raw mut (*(*this).this_).double_registers_,
                    *(*this).node,
                )
            } else {
                RegisterFrameState_Register::TryChooseUnblockedInputRegister(
                    &raw mut (*(*this).this_).general_registers_,
                    *(*this).node,
                )
            };
        } else {
            let value_node = NodeBase::TryCast_ValueNode(*(*this).result_node);
            // Only use the hint if it helps with the result's allocation due to
            // same-as-input policy. Otherwise this doesn't affect regalloc.
            let result_hint: InstructionOperand = if !value_node.is_null() && SameAsInput(value_node, *(*this).input) {
                *RegallocValueNodeInfo::hint(ValueNode::regalloc_info(value_node))
            } else {
                InstructionOperand::new()
            };
            existing_register_location = if ValueNode::use_double_register(*(*this).node) {
                RegisterFrameState_XMMRegister::TryChooseInputRegister(
                    &raw mut (*(*this).this_).double_registers_,
                    *(*this).node,
                    &raw const result_hint,
                )
            } else {
                RegisterFrameState_Register::TryChooseInputRegister(
                    &raw mut (*(*this).this_).general_registers_,
                    *(*this).node,
                    &raw const result_hint,
                )
            };
        }
        // Reuse an existing register if possible.
        if existing_register_location.IsAnyLocationOperand() {
            if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_InstructionOperand_ref(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_PrintNodeLabel_ref(
                                    op_shl_char_traits_i8_i8_ptr(
                                        MaglevPrintingVisitor::os((*(*this).this_).printing_visitor_.op_arrow()),
                                        c"- ".as_ptr(),
                                    ),
                                    &PrintNodeLabel::new(&raw const (*(*(*this).input).node()).base.base),
                                ),
                                c" in ".as_ptr(),
                            ),
                            if *(*this).is_clobbered { c"clobbered ".as_ptr() } else { rt::EMPTY.as_ptr() },
                        ),
                        &raw const existing_register_location,
                    ),
                    c"\n".as_ptr(),
                );
            }
            return AllocatedOperand::cast_InstructionOperand_ref(&raw const existing_register_location);
        }
        // Otherwise, allocate a register for the node and load it in from there.
        let existing_location = RegallocValueNodeInfo::allocation(ValueNode::regalloc_info(*(*this).node));
        let allocation =
            StraightForwardRegisterAllocator::AllocateRegister((*this).this_, *(*this).node, &raw const hint);
        StraightForwardRegisterAllocator::AddMoveBeforeCurrentNode(
            (*this).this_,
            *(*this).node,
            existing_location,
            allocation,
        );
        if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_InstructionOperand_ref(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_InstructionOperand_ref(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_PrintNodeLabel_ref(
                                        op_shl_char_traits_i8_i8_ptr(
                                            MaglevPrintingVisitor::os((*(*this).this_).printing_visitor_.op_arrow()),
                                            c"- ".as_ptr(),
                                        ),
                                        &PrintNodeLabel::new(&raw const (*(*(*this).input).node()).base.base),
                                    ),
                                    c" in ".as_ptr(),
                                ),
                                if *(*this).is_clobbered { c"clobbered ".as_ptr() } else { rt::EMPTY.as_ptr() },
                            ),
                            &raw const allocation.base.base,
                        ),
                        c" ← ".as_ptr(),
                    ),
                    &RegallocValueNodeInfo::allocation(ValueNode::regalloc_info(*(*this).node)),
                ),
                c"\n".as_ptr(),
            );
        }
        allocation
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn AssignAnyInput(this: *mut Self, input: Input) {
        // Already assigned in AssignFixedInput or AssignArbitraryRegisterInput.
        if !(*input.operand()).IsUnallocated() {
            return;
        }
        let node: *mut ValueNode = input.node();
        let location = RegallocValueNodeInfo::allocation(ValueNode::regalloc_info(node));
        ValueLocation::InjectLocation(input.location() as *mut ValueLocation, location);
        if InstructionOperand::IsAnyRegister(&raw const location) {
            let allocation = AllocatedOperand::cast_InstructionOperand_ref(&raw const location);
            if InstructionOperand::IsDoubleRegister(&raw const allocation.base.base) {
                RegisterFrameState_XMMRegister::block(
                    &raw mut (*this).double_registers_,
                    allocation.base.GetDoubleRegister(),
                );
            } else {
                RegisterFrameState_Register::block(&raw mut (*this).general_registers_, allocation.base.GetRegister());
            }
        }
        if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_InstructionOperand_ref(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_PrintNodeLabel_ref(
                            op_shl_char_traits_i8_i8_ptr(
                                MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                                c"- ".as_ptr(),
                            ),
                            &PrintNodeLabel::new(&raw const (*input.node()).base.base),
                        ),
                        c" in original ".as_ptr(),
                    ),
                    &raw const location,
                ),
                c"\n".as_ptr(),
            );
        }
        Self::UpdateUse(this, input);
    }

    pub unsafe fn AssignInputs(this: *mut Self, node: *mut NodeBase) {
        // We allocate arbitrary register inputs after fixed inputs, since the fixed
        // inputs may clobber the arbitrarily chosen ones. Finally we assign the
        // location for the remaining inputs. Since inputs can alias a node, one of
        // the inputs could be assigned a register in AssignArbitraryRegisterInput
        // (and respectivelly its node location), therefore we wait until all
        // registers are allocated before assigning any location for these inputs.
        // TODO(dmercadier): consider using `ForAllInputsInRegallocAssignmentOrder` to
        // iterate the inputs. Since UseMarkingProcessor uses this helper to iterate
        // inputs, and it has to iterate them in the same order as this function,
        // using the iteration helper in both places would be better.
        let mut range_1 = NodeBase::inputs(node);
        let mut begin_1 = ranges_transform_view_iota_view_i32_i32_Lambda_c584e::begin(&raw mut range_1);
        let end_1 = ranges_transform_view_iota_view_i32_i32_Lambda_c584e::end(&raw mut range_1);
        while !ranges_op_eq___iterator_0_ref___iterator_0_ref_f41a5(begin_1, end_1) {
            let input: Input = begin_1.op_deref();
            Self::AssignFixedInput(this, input);
            ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_7606a::op_inc(&raw mut begin_1);
        }
        Self::AssignFixedTemporaries(this, node);
        let mut range_2 = NodeBase::inputs(node);
        let mut begin_2 = ranges_transform_view_iota_view_i32_i32_Lambda_c584e::begin(&raw mut range_2);
        let end_2 = ranges_transform_view_iota_view_i32_i32_Lambda_c584e::end(&raw mut range_2);
        while !ranges_op_eq___iterator_0_ref___iterator_0_ref_f41a5(begin_2, end_2) {
            let input: Input = begin_2.op_deref();
            Self::AssignArbitraryRegisterInput(this, node, input);
            ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_7606a::op_inc(&raw mut begin_2);
        }
        Self::AssignArbitraryTemporaries(this, node);
        let mut range_3 = NodeBase::inputs(node);
        let mut begin_3 = ranges_transform_view_iota_view_i32_i32_Lambda_c584e::begin(&raw mut range_3);
        let end_3 = ranges_transform_view_iota_view_i32_i32_Lambda_c584e::end(&raw mut range_3);
        while !ranges_op_eq___iterator_0_ref___iterator_0_ref_f41a5(begin_3, end_3) {
            let input: Input = begin_3.op_deref();
            Self::AssignAnyInput(this, input);
            ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_7606a::op_inc(&raw mut begin_3);
        }
    }

    pub unsafe fn VerifyInputs(this: *mut Self, node: *mut NodeBase) {}

    pub unsafe fn VerifyRegisterState(this: *mut Self) {}

    pub unsafe fn SpillRegisters(this: *mut Self) {
        let mut spill = StraightForwardRegisterAllocator_SpillRegisters_Lambda { this_: this };
        RegisterFrameState_Register::maglev_ForEachUsedRegister_Lambda_ref_Lambda_ref_const_86_9b156(
            &raw const (*this).general_registers_,
            &raw mut spill,
        );
        RegisterFrameState_XMMRegister::maglev_ForEachUsedRegister_Lambda_ref_Lambda_ref_const_86_0c1f5(
            &raw const (*this).double_registers_,
            &raw mut spill,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StraightForwardRegisterAllocator_SpillRegisters_Lambda {
    pub this_: *mut StraightForwardRegisterAllocator,
}

impl StraightForwardRegisterAllocator_SpillRegisters_Lambda {
    #[inline]
    pub unsafe fn call_Register(this: *const Self, reg: Register, node: *mut ValueNode) {
        StraightForwardRegisterAllocator::Spill((*this).this_, node);
    }

    #[inline]
    pub unsafe fn call_XMMRegister(this: *const Self, reg: XMMRegister, node: *mut ValueNode) {
        StraightForwardRegisterAllocator::Spill((*this).this_, node);
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn ClearRegisters_Register_0(this: *mut Self, registers: *mut RegisterFrameState_Register) {
        while RegisterFrameState_Register::used(registers).op_ne(RegisterFrameState_Register::empty(registers)) {
            let reg: Register = RegisterFrameState_Register::used(registers).first();
            let node = RegisterFrameState_Register::GetValue(registers, reg);
            if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_PrintNodeLabel_ref(
                        op_shl_char_traits_i8_i8_ptr(
                            MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                            c"  clearing registers with ".as_ptr(),
                        ),
                        &PrintNodeLabel::new(&raw const (*node).base.base),
                    ),
                    c"\n".as_ptr(),
                );
            }
            RegisterFrameState_Register::FreeRegistersUsedBy(registers, node);
        }
    }

    pub unsafe fn ClearRegisters_Register_1(this: *mut Self, registers: *mut RegisterFrameState_Register) {
        while RegisterFrameState_Register::used(registers).op_ne(RegisterFrameState_Register::empty(registers)) {
            let reg: Register = RegisterFrameState_Register::used(registers).first();
            let node = RegisterFrameState_Register::GetValue(registers, reg);
            if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_PrintNodeLabel_ref(
                        op_shl_char_traits_i8_i8_ptr(
                            MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                            c"  clearing registers with ".as_ptr(),
                        ),
                        &PrintNodeLabel::new(&raw const (*node).base.base),
                    ),
                    c"\n".as_ptr(),
                );
            }
            Self::Spill(this, node);
            RegisterFrameState_Register::FreeRegistersUsedBy(registers, node);
        }
    }

    pub unsafe fn ClearRegisters_XMMRegister_0(this: *mut Self, registers: *mut RegisterFrameState_XMMRegister) {
        while RegisterFrameState_XMMRegister::used(registers).op_ne(RegisterFrameState_XMMRegister::empty(registers)) {
            let reg: XMMRegister = RegisterFrameState_XMMRegister::used(registers).first();
            let node = RegisterFrameState_XMMRegister::GetValue(registers, reg);
            if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_PrintNodeLabel_ref(
                        op_shl_char_traits_i8_i8_ptr(
                            MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                            c"  clearing registers with ".as_ptr(),
                        ),
                        &PrintNodeLabel::new(&raw const (*node).base.base),
                    ),
                    c"\n".as_ptr(),
                );
            }
            RegisterFrameState_XMMRegister::FreeRegistersUsedBy(registers, node);
        }
    }

    pub unsafe fn ClearRegisters_XMMRegister_1(this: *mut Self, registers: *mut RegisterFrameState_XMMRegister) {
        while RegisterFrameState_XMMRegister::used(registers).op_ne(RegisterFrameState_XMMRegister::empty(registers)) {
            let reg: XMMRegister = RegisterFrameState_XMMRegister::used(registers).first();
            let node = RegisterFrameState_XMMRegister::GetValue(registers, reg);
            if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_PrintNodeLabel_ref(
                        op_shl_char_traits_i8_i8_ptr(
                            MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                            c"  clearing registers with ".as_ptr(),
                        ),
                        &PrintNodeLabel::new(&raw const (*node).base.base),
                    ),
                    c"\n".as_ptr(),
                );
            }
            Self::Spill(this, node);
            RegisterFrameState_XMMRegister::FreeRegistersUsedBy(registers, node);
        }
    }

    pub unsafe fn SpillAndClearRegisters(this: *mut Self) {
        Self::SpillAndClearRegisters_Register(this, &raw mut (*this).general_registers_);
        Self::SpillAndClearRegisters_XMMRegister(this, &raw mut (*this).double_registers_);
    }

    pub unsafe fn ClearRegisters(this: *mut Self) {
        Self::ClearRegisters_Register_0(this, &raw mut (*this).general_registers_);
        Self::ClearRegisters_XMMRegister_0(this, &raw mut (*this).double_registers_);
    }

    pub unsafe fn SaveRegisterSnapshot(this: *mut Self, node: *mut NodeBase) {
        let mut snapshot = RegisterSnapshot::new();
        RegisterFrameState_Register::ForEachUsedRegister_Lambda(
            &raw const (*this).general_registers_,
            &mut StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1667 { snapshot: &raw mut snapshot },
        );
        snapshot.live_registers = RegisterFrameState_Register::used(&raw const (*this).general_registers_);
        snapshot.live_double_registers = RegisterFrameState_XMMRegister::used(&raw const (*this).double_registers_);
        // If a value node, then the result register is removed from the snapshot.
        let value_node = NodeBase::TryCast_ValueNode(node);
        if !value_node.is_null() {
            if ValueNode::use_double_register(value_node) {
                RegListBase_XMMRegister::clear(
                    &raw mut snapshot.live_double_registers,
                    ToDoubleRegister_ValueLocation_ref(Node::result(value_node as *mut Node)),
                );
            } else {
                let reg = ToRegister_ValueLocation_ref(Node::result(value_node as *mut Node));
                RegListBase_Register::clear(&raw mut snapshot.live_registers, reg);
                RegListBase_Register::clear(&raw mut snapshot.live_tagged_registers, reg);
            }
        }
        if NodeBase::properties(node).can_eager_deopt() {
            // If we eagerly deopt after a deferred call, the registers saved by the
            // runtime call might not include the inputs into the eager deopt. Here, we
            // make sure that all the eager deopt registers are included in the
            // snapshot.
            let mut input = DeoptInfo::input_locations(NodeBase::eager_deopt_info(node) as *const DeoptInfo);
            EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_65d9b(
                NodeBase::eager_deopt_info(node),
                &mut StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1692 {
                    input: &raw mut input,
                    snapshot: &raw mut snapshot,
                },
            );
            let _cmp = CmpEQImpl_f9cc(
                input,
                DeoptInfo::input_locations_end(NodeBase::eager_deopt_info(node) as *const DeoptInfo),
            );
            rt::check!(_cmp, V8_Fatal, c"input == node->eager_deopt_info()->input_locations_end()");
        }
        NodeBase::set_register_snapshot(node, snapshot);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1667 {
    pub snapshot: *mut RegisterSnapshot,
}

impl StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1667 {
    #[inline]
    pub unsafe fn call(this: *const Self, reg: Register, node: *mut ValueNode) {
        if NodeBase::properties(&raw const (*node).base.base).value_representation() == value_representation::kTagged {
            RegListBase_Register::set(&raw mut (*(*this).snapshot).live_tagged_registers, reg);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1692 {
    pub input: *mut *mut InputLocation,
    pub snapshot: *mut RegisterSnapshot,
}

impl StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1692 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        if ValueLocation::IsAnyRegister(*(*this).input as *const ValueLocation) {
            if ValueLocation::IsDoubleRegister(*(*this).input as *const ValueLocation) {
                RegListBase_XMMRegister::set(
                    &raw mut (*(*this).snapshot).live_double_registers,
                    ValueLocation::AssignedDoubleRegister(*(*this).input as *const ValueLocation),
                );
            } else {
                RegListBase_Register::set(
                    &raw mut (*(*this).snapshot).live_registers,
                    ValueLocation::AssignedGeneralRegister(*(*this).input as *const ValueLocation),
                );
                if ValueNode::is_tagged(node) {
                    RegListBase_Register::set(
                        &raw mut (*(*this).snapshot).live_tagged_registers,
                        ValueLocation::AssignedGeneralRegister(*(*this).input as *const ValueLocation),
                    );
                }
            }
        }
        *(*this).input = (*(*this).input).add(1);
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn AllocateSpillSlot(this: *mut Self, node: *mut ValueNode) {
        let mut free_slot: u32 = 0;
        let is_tagged: bool =
            NodeBase::properties(&raw const (*node).base.base).value_representation() == value_representation::kTagged;
        let slot_size: u32 = 1;
        let double_slot =
            IsDoubleRepresentation(NodeBase::properties(&raw const (*node).base.base).value_representation());
        let slots: *mut StraightForwardRegisterAllocator_SpillSlots =
            if is_tagged { &raw mut (*this).tagged_ } else { &raw mut (*this).untagged_ };
        let representation = ValueNode::GetMachineRepresentation(node);
        // TODO(victorgomes): We don't currently reuse double slots on arm.
        if !(*v8_flags.p()).maglev_reuse_stack_slots.to_bool()
            || slot_size > 1
            || vector_SpillSlotInfo::empty(&raw const (*slots).free_slots)
        {
            free_slot = ((*slots).top as u32).wrapping_add(slot_size).wrapping_sub(1);
            (*slots).top = ((*slots).top as u32).wrapping_add(slot_size) as i32;
        } else {
            let start = ValueNode::live_range(node).start;
            let mut it = upper_bound_105e(
                vector_SpillSlotInfo::begin(&raw mut (*slots).free_slots),
                vector_SpillSlotInfo::end(&raw mut (*slots).free_slots),
                &raw const start,
                StraightForwardRegisterAllocator_AllocateSpillSlot_Lambda { _empty: 0 },
            );
            // {it} points to the first invalid slot. Decrement it to get to the last
            // valid slot freed before {start}.
            let a_2 = vector_SpillSlotInfo::begin(&raw mut (*slots).free_slots);
            if !op_eq___wrap_iter_SpillSlotInfo_ptr_ref(it, a_2) {
                __wrap_iter_SpillSlotInfo_ptr::op_dec(&raw mut it);
            }
            // TODO(olivf): Currently we cannot mix double and normal stack slots since
            // the gap resolver treats them independently and cannot detect cycles via
            // shared slots.
            while !{
                let a_4 = vector_SpillSlotInfo::begin(&raw mut (*slots).free_slots);
                op_eq___wrap_iter_SpillSlotInfo_ptr_ref(it, a_4)
            } {
                if (*it.op_arrow()).double_slot == double_slot {
                    break;
                }
                __wrap_iter_SpillSlotInfo_ptr::op_dec(&raw mut it);
            }
            let a_6 = vector_SpillSlotInfo::begin(&raw mut (*slots).free_slots);
            if !op_eq___wrap_iter_SpillSlotInfo_ptr_ref(it, a_6) {
                let _cmp = CmpEQImpl_bool_bool(double_slot, (*it.op_arrow()).double_slot);
                rt::check!(_cmp, V8_Fatal, c"double_slot == it->double_slot");
                let _cmp = CmpGTImpl_u32_u32(start, (*it.op_arrow()).freed_at_position);
                rt::check!(_cmp, V8_Fatal, c"start > it->freed_at_position");
                free_slot = (*it.op_arrow()).slot_index;
                vector_SpillSlotInfo::erase(
                    &raw mut (*slots).free_slots,
                    __wrap_iter_const_SpillSlotInfo_ptr::new_SpillSlotInfo_ptr_0(it),
                );
            } else {
                let v_7 = (*slots).top;
                (*slots).top = v_7.wrapping_add(1);
                free_slot = v_7 as u32;
            }
        }
        RegallocValueNodeInfo::Spill(
            ValueNode::regalloc_info(node),
            AllocatedOperand::new(LocationOperand::STACK_SLOT, representation, free_slot as i32),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StraightForwardRegisterAllocator_AllocateSpillSlot_Lambda {
    pub _empty: u8,
}

impl StraightForwardRegisterAllocator_AllocateSpillSlot_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: u32, slot_info: StraightForwardRegisterAllocator_SpillSlotInfo) -> bool {
        slot_info.freed_at_position >= s
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn PickRegisterToFree_Register(this: *mut Self, reserved: RegListBase_Register) -> Register {
        let registers: *mut RegisterFrameState_Register = Self::GetRegisterFrameState_Register(this);
        if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
            op_shl_char_traits_i8_i8_ptr(
                MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                c"  need to free a register... ".as_ptr(),
            );
        }
        let mut furthest_use: i32 = 0;
        let mut best = RegisterBase_Register_16::no_reg();
        let range_1: RegListBase_Register =
            RegisterFrameState_Register::used(registers).op_sub_RegListBase_Register(reserved);
        let mut begin_1: RegListBase_Register_Iterator_ = range_1.begin();
        let end_1: RegListBase_Register_Iterator_ = range_1.end();
        while RegListBase_Register_Iterator_::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_Register_Iterator_::op_deref(&raw mut begin_1);
            let value = RegisterFrameState_Register::GetValue(registers, reg);
            // The cheapest register to clear is a register containing a value that's
            // contained in another register as well. Since we found the register while
            // looping over unblocked registers, we can simply use this register.
            if RegallocValueNodeInfo::num_registers(ValueNode::regalloc_info(value)) > 1 {
                best = reg;
                break;
            }
            let use_ = RegallocValueNodeInfo::current_next_use(ValueNode::regalloc_info(value)) as i32;
            if use_ > furthest_use {
                furthest_use = use_;
                best = reg;
            }
            RegListBase_Register_Iterator_::op_inc(&raw mut begin_1);
        }
        if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_Register_const_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                                c"  chose ".as_ptr(),
                            ),
                            best,
                        ),
                        c" with next use ".as_ptr(),
                    ),
                    furthest_use,
                ),
                c"\n".as_ptr(),
            );
        }
        best
    }

    pub unsafe fn PickRegisterToFree_XMMRegister(this: *mut Self, reserved: RegListBase_XMMRegister) -> XMMRegister {
        let registers: *mut RegisterFrameState_XMMRegister = Self::GetRegisterFrameState_XMMRegister(this);
        if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
            op_shl_char_traits_i8_i8_ptr(
                MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                c"  need to free a register... ".as_ptr(),
            );
        }
        let mut furthest_use: i32 = 0;
        let mut best = RegisterBase_XMMRegister_16::no_reg();
        let range_1: RegListBase_XMMRegister = RegisterFrameState_XMMRegister::used(registers).op_sub(reserved);
        let mut begin_1: RegListBase_XMMRegister_Iterator_ = range_1.begin();
        let end_1: RegListBase_XMMRegister_Iterator_ = range_1.end();
        while RegListBase_XMMRegister_Iterator_::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_XMMRegister_Iterator_::op_deref(&raw mut begin_1);
            let value = RegisterFrameState_XMMRegister::GetValue(registers, reg);
            // The cheapest register to clear is a register containing a value that's
            // contained in another register as well. Since we found the register while
            // looping over unblocked registers, we can simply use this register.
            if RegallocValueNodeInfo::num_registers(ValueNode::regalloc_info(value)) > 1 {
                best = reg;
                break;
            }
            let use_ = RegallocValueNodeInfo::current_next_use(ValueNode::regalloc_info(value)) as i32;
            if use_ > furthest_use {
                furthest_use = use_;
                best = reg;
            }
            RegListBase_XMMRegister_Iterator_::op_inc(&raw mut begin_1);
        }
        if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_XMMRegister_const_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                                c"  chose ".as_ptr(),
                            ),
                            best,
                        ),
                        c" with next use ".as_ptr(),
                    ),
                    furthest_use,
                ),
                c"\n".as_ptr(),
            );
        }
        best
    }

    pub unsafe fn FreeUnblockedRegister_Register(this: *mut Self, reserved: RegListBase_Register) -> Register {
        let registers: *mut RegisterFrameState_Register = Self::GetRegisterFrameState_Register(this);
        let best =
            Self::PickRegisterToFree_Register(this, RegisterFrameState_Register::blocked(registers).op_or(reserved));
        Self::DropRegisterValue_Register(this, registers, best, false);
        RegisterFrameState_Register::AddToFree(registers, best);
        best
    }

    pub unsafe fn FreeUnblockedRegister_XMMRegister(this: *mut Self, reserved: RegListBase_XMMRegister) -> XMMRegister {
        let registers: *mut RegisterFrameState_XMMRegister = Self::GetRegisterFrameState_XMMRegister(this);
        let best = Self::PickRegisterToFree_XMMRegister(
            this,
            RegisterFrameState_XMMRegister::blocked(registers).op_or(reserved),
        );
        Self::DropRegisterValue_XMMRegister_RegisterFrameState_XMMRegister_ref_XMMRegister_(
            this, registers, best, false,
        );
        RegisterFrameState_XMMRegister::AddToFree(registers, best);
        best
    }

    pub unsafe fn AllocateRegister(
        this: *mut Self,
        node: *mut ValueNode,
        hint: *const InstructionOperand,
    ) -> AllocatedOperand {
        let allocation = InstructionOperand::new();
        if ValueNode::use_double_register(node) {
            if RegisterFrameState_XMMRegister::UnblockedFreeIsEmpty(&raw const (*this).double_registers_) {
                Self::FreeUnblockedRegister_XMMRegister(this, RegListBase_XMMRegister::new());
            }
            RegisterFrameState_XMMRegister::AllocateRegister(&raw mut (*this).double_registers_, node, hint)
        } else {
            if RegisterFrameState_Register::UnblockedFreeIsEmpty(&raw const (*this).general_registers_) {
                Self::FreeUnblockedRegister_Register(this, RegListBase_Register::new());
            }
            RegisterFrameState_Register::AllocateRegister(&raw mut (*this).general_registers_, node, hint)
        }
    }

    pub unsafe fn IsCurrentNodeLastUseOf(this: *mut Self, node: *mut ValueNode) -> bool {
        ValueNode::live_range(node).end == NodeBase::id((*this).current_node_)
    }

    pub unsafe fn EnsureFreeRegisterAtEnd_Register(this: *mut Self, hint: *const InstructionOperand) {
        let registers: *mut RegisterFrameState_Register = Self::GetRegisterFrameState_Register(this);
        // If we still have free registers, pick one of those.
        if !RegisterFrameState_Register::unblocked_free(registers).is_empty() {
            return;
        }
        // If the current node is a last use of an input, pick a register containing
        // the input. Prefer the hint register if available.
        let hint_reg = GetRegisterHint_Register(hint);
        if !RegisterFrameState_Register::free(registers).has(hint_reg)
            && RegisterFrameState_Register::blocked(registers).has(hint_reg)
            && Self::IsCurrentNodeLastUseOf(this, RegisterFrameState_Register::GetValue(registers, hint_reg))
        {
            Self::DropRegisterValueAtEnd_Register(this, hint_reg, false);
            return;
        }
        // Only search in the used-blocked list, since we don't want to assign the
        // result register to a temporary (free + blocked).
        let range_1: RegListBase_Register = RegisterFrameState_Register::blocked(registers)
            .op_sub_RegListBase_Register(RegisterFrameState_Register::free(registers));
        let mut begin_1: RegListBase_Register_Iterator_ = range_1.begin();
        let end_1: RegListBase_Register_Iterator_ = range_1.end();
        while RegListBase_Register_Iterator_::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_Register_Iterator_::op_deref(&raw mut begin_1);
            if Self::IsCurrentNodeLastUseOf(this, RegisterFrameState_Register::GetValue(registers, reg)) {
                Self::DropRegisterValueAtEnd_Register(this, reg, false);
                return;
            }
            RegListBase_Register_Iterator_::op_inc(&raw mut begin_1);
        }
        // Pick any input-blocked register based on regular heuristics.
        let reg: Register = if (*hint).IsInvalid() {
            Self::PickRegisterToFree_Register(this, RegisterFrameState_Register::empty(registers))
        } else {
            GetRegisterHint_Register(hint)
        };
        Self::DropRegisterValueAtEnd_Register(this, reg, false);
    }

    pub unsafe fn EnsureFreeRegisterAtEnd_XMMRegister(this: *mut Self, hint: *const InstructionOperand) {
        let registers: *mut RegisterFrameState_XMMRegister = Self::GetRegisterFrameState_XMMRegister(this);
        // If we still have free registers, pick one of those.
        if !RegisterFrameState_XMMRegister::unblocked_free(registers).is_empty() {
            return;
        }
        // If the current node is a last use of an input, pick a register containing
        // the input. Prefer the hint register if available.
        let hint_reg = GetRegisterHint_XMMRegister(hint);
        if !RegisterFrameState_XMMRegister::free(registers).has(hint_reg)
            && RegisterFrameState_XMMRegister::blocked(registers).has(hint_reg)
            && Self::IsCurrentNodeLastUseOf(this, RegisterFrameState_XMMRegister::GetValue(registers, hint_reg))
        {
            Self::DropRegisterValueAtEnd_XMMRegister(this, hint_reg, false);
            return;
        }
        // Only search in the used-blocked list, since we don't want to assign the
        // result register to a temporary (free + blocked).
        let range_1: RegListBase_XMMRegister =
            RegisterFrameState_XMMRegister::blocked(registers).op_sub(RegisterFrameState_XMMRegister::free(registers));
        let mut begin_1: RegListBase_XMMRegister_Iterator_ = range_1.begin();
        let end_1: RegListBase_XMMRegister_Iterator_ = range_1.end();
        while RegListBase_XMMRegister_Iterator_::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_XMMRegister_Iterator_::op_deref(&raw mut begin_1);
            if Self::IsCurrentNodeLastUseOf(this, RegisterFrameState_XMMRegister::GetValue(registers, reg)) {
                Self::DropRegisterValueAtEnd_XMMRegister(this, reg, false);
                return;
            }
            RegListBase_XMMRegister_Iterator_::op_inc(&raw mut begin_1);
        }
        // Pick any input-blocked register based on regular heuristics.
        let reg: XMMRegister = if (*hint).IsInvalid() {
            Self::PickRegisterToFree_XMMRegister(this, RegisterFrameState_XMMRegister::empty(registers))
        } else {
            GetRegisterHint_XMMRegister(hint)
        };
        Self::DropRegisterValueAtEnd_XMMRegister(this, reg, false);
    }

    pub unsafe fn AllocateRegisterAtEnd(this: *mut Self, node: *mut ValueNode) -> AllocatedOperand {
        let hint = *RegallocValueNodeInfo::hint(ValueNode::regalloc_info(node));
        if ValueNode::use_double_register(node) {
            Self::EnsureFreeRegisterAtEnd_XMMRegister(this, &raw const hint);
            RegisterFrameState_XMMRegister::AllocateRegister(&raw mut (*this).double_registers_, node, &raw const hint)
        } else {
            Self::EnsureFreeRegisterAtEnd_Register(this, &raw const hint);
            RegisterFrameState_Register::AllocateRegister(&raw mut (*this).general_registers_, node, &raw const hint)
        }
    }

    pub unsafe fn ForceAllocate_Register(
        this: *mut Self,
        registers: *mut RegisterFrameState_Register,
        reg: Register,
        node: *mut ValueNode,
    ) -> AllocatedOperand {
        if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_PrintNodeLabel_ref(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_Register_const_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                                c"  forcing ".as_ptr(),
                            ),
                            reg,
                        ),
                        c" to ".as_ptr(),
                    ),
                    &PrintNodeLabel::new(&raw const (*node).base.base),
                ),
                c"...\n".as_ptr(),
            );
        }
        if RegisterFrameState_Register::free(registers).has(reg) {
            // If it's already free, remove it from the free list.
            RegisterFrameState_Register::RemoveFromFree(registers, reg);
        } else if RegisterFrameState_Register::GetValue(registers, reg) == node {
            RegisterFrameState_Register::block(registers, reg);
            return AllocatedOperand::new(
                LocationOperand::REGISTER,
                ValueNode::GetMachineRepresentation(node),
                reg.base.code() as i32,
            );
        } else {
            Self::DropRegisterValue_Register(this, registers, reg, false);
        }
        RegisterFrameState_Register::unblock(registers, reg);
        RegisterFrameState_Register::SetValue(registers, reg, node);
        AllocatedOperand::new(
            LocationOperand::REGISTER,
            ValueNode::GetMachineRepresentation(node),
            reg.base.code() as i32,
        )
    }

    pub unsafe fn ForceAllocate_XMMRegister_RegisterFrameState_XMMRegister_ref_XMMRegister_(
        this: *mut Self,
        registers: *mut RegisterFrameState_XMMRegister,
        reg: XMMRegister,
        node: *mut ValueNode,
    ) -> AllocatedOperand {
        if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_PrintNodeLabel_ref(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_XMMRegister_const_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                                c"  forcing ".as_ptr(),
                            ),
                            reg,
                        ),
                        c" to ".as_ptr(),
                    ),
                    &PrintNodeLabel::new(&raw const (*node).base.base),
                ),
                c"...\n".as_ptr(),
            );
        }
        if RegisterFrameState_XMMRegister::free(registers).has(reg) {
            // If it's already free, remove it from the free list.
            RegisterFrameState_XMMRegister::RemoveFromFree(registers, reg);
        } else if RegisterFrameState_XMMRegister::GetValue(registers, reg) == node {
            RegisterFrameState_XMMRegister::block(registers, reg);
            return AllocatedOperand::new(
                LocationOperand::REGISTER,
                ValueNode::GetMachineRepresentation(node),
                reg.base.code() as i32,
            );
        } else {
            Self::DropRegisterValue_XMMRegister_RegisterFrameState_XMMRegister_ref_XMMRegister_(
                this, registers, reg, false,
            );
        }
        RegisterFrameState_XMMRegister::unblock(registers, reg);
        RegisterFrameState_XMMRegister::SetValue(registers, reg, node);
        AllocatedOperand::new(
            LocationOperand::REGISTER,
            ValueNode::GetMachineRepresentation(node),
            reg.base.code() as i32,
        )
    }

    pub unsafe fn ForceAllocate(this: *mut Self, reg: Register, node: *mut ValueNode) -> AllocatedOperand {
        Self::ForceAllocate_Register(this, &raw mut (*this).general_registers_, reg, node)
    }

    pub unsafe fn ForceAllocate_XMMRegister_ValueNode_ptr(
        this: *mut Self,
        reg: XMMRegister,
        node: *mut ValueNode,
    ) -> AllocatedOperand {
        Self::ForceAllocate_XMMRegister_RegisterFrameState_XMMRegister_ref_XMMRegister_(
            this,
            &raw mut (*this).double_registers_,
            reg,
            node,
        )
    }

    pub unsafe fn ForceAllocate_ConstInput(
        this: *mut Self,
        input: ConstInput,
        node: *mut ValueNode,
    ) -> AllocatedOperand {
        if ValueLocation::IsDoubleRegister(input.location() as *const ValueLocation) {
            let reg = ValueLocation::AssignedDoubleRegister(input.location() as *const ValueLocation);
            Self::DropRegisterValueAtEnd_XMMRegister(this, reg, false);
            Self::ForceAllocate_XMMRegister_ValueNode_ptr(this, reg, node)
        } else {
            let reg = ValueLocation::AssignedGeneralRegister(input.location() as *const ValueLocation);
            Self::DropRegisterValueAtEnd_Register(this, reg, false);
            Self::ForceAllocate(this, reg, node)
        }
    }
}

pub unsafe fn OperandForNodeRegister_Register(node: *mut ValueNode, reg: Register) -> AllocatedOperand {
    AllocatedOperand::new(LocationOperand::REGISTER, ValueNode::GetMachineRepresentation(node), reg.base.code() as i32)
}

pub unsafe fn OperandForNodeRegister_XMMRegister(node: *mut ValueNode, reg: XMMRegister) -> AllocatedOperand {
    AllocatedOperand::new(LocationOperand::REGISTER, ValueNode::GetMachineRepresentation(node), reg.base.code() as i32)
}

impl RegisterFrameState_Register {
    pub unsafe fn TryChooseInputRegister(
        this: *mut Self,
        node: *mut ValueNode,
        hint: *const InstructionOperand,
    ) -> InstructionOperand {
        let result_registers = RegallocValueNodeInfo::result_registers_Register(ValueNode::regalloc_info(node));
        if result_registers.is_empty() {
            return InstructionOperand::new();
        }
        // Prefer to return an existing blocked register.
        let blocked_result_registers: RegListBase_Register = result_registers.op_and((*this).blocked_);
        if !blocked_result_registers.is_empty() {
            let mut reg = GetRegisterHint_Register(hint);
            if !blocked_result_registers.has(reg) {
                reg = blocked_result_registers.first();
            }
            return OperandForNodeRegister_Register(node, reg).base.base;
        }
        let mut reg: Register = result_registers.first();
        Self::block(this, reg);
        OperandForNodeRegister_Register(node, reg).base.base
    }
}

impl RegisterFrameState_XMMRegister {
    pub unsafe fn TryChooseInputRegister(
        this: *mut Self,
        node: *mut ValueNode,
        hint: *const InstructionOperand,
    ) -> InstructionOperand {
        let result_registers = RegallocValueNodeInfo::result_registers_XMMRegister(ValueNode::regalloc_info(node));
        if result_registers.is_empty() {
            return InstructionOperand::new();
        }
        // Prefer to return an existing blocked register.
        let blocked_result_registers: RegListBase_XMMRegister = result_registers.op_and((*this).blocked_);
        if !blocked_result_registers.is_empty() {
            let mut reg = GetRegisterHint_XMMRegister(hint);
            if !blocked_result_registers.has(reg) {
                reg = blocked_result_registers.first();
            }
            return OperandForNodeRegister_XMMRegister(node, reg).base.base;
        }
        let mut reg: XMMRegister = result_registers.first();
        Self::block(this, reg);
        OperandForNodeRegister_XMMRegister(node, reg).base.base
    }
}

impl RegisterFrameState_Register {
    pub unsafe fn TryChooseUnblockedInputRegister(this: *mut Self, node: *mut ValueNode) -> InstructionOperand {
        let result_excl_blocked: RegListBase_Register =
            RegallocValueNodeInfo::result_registers_Register(ValueNode::regalloc_info(node))
                .op_sub_RegListBase_Register((*this).blocked_);
        if result_excl_blocked.is_empty() {
            return InstructionOperand::new();
        }
        let reg: Register = result_excl_blocked.first();
        Self::block(this, reg);
        OperandForNodeRegister_Register(node, reg).base.base
    }
}

impl RegisterFrameState_XMMRegister {
    pub unsafe fn TryChooseUnblockedInputRegister(this: *mut Self, node: *mut ValueNode) -> InstructionOperand {
        let result_excl_blocked: RegListBase_XMMRegister =
            RegallocValueNodeInfo::result_registers_XMMRegister(ValueNode::regalloc_info(node))
                .op_sub((*this).blocked_);
        if result_excl_blocked.is_empty() {
            return InstructionOperand::new();
        }
        let reg: XMMRegister = result_excl_blocked.first();
        Self::block(this, reg);
        OperandForNodeRegister_XMMRegister(node, reg).base.base
    }
}

impl RegisterFrameState_Register {
    pub unsafe fn AllocateRegister(
        this: *mut Self,
        node: *mut ValueNode,
        hint: *const InstructionOperand,
    ) -> AllocatedOperand {
        let mut reg = GetRegisterHint_Register(hint);
        if !Self::unblocked_free(this).has(reg) {
            reg = Self::unblocked_free(this).first();
        }
        Self::RemoveFromFree(this, reg);
        // Allocation succeeded. This might have found an existing allocation.
        // Simply update the state anyway.
        Self::SetValue(this, reg, node);
        OperandForNodeRegister_Register(node, reg)
    }
}

impl RegisterFrameState_XMMRegister {
    pub unsafe fn AllocateRegister(
        this: *mut Self,
        node: *mut ValueNode,
        hint: *const InstructionOperand,
    ) -> AllocatedOperand {
        let mut reg = GetRegisterHint_XMMRegister(hint);
        if !Self::unblocked_free(this).has(reg) {
            reg = Self::unblocked_free(this).first();
        }
        Self::RemoveFromFree(this, reg);
        // Allocation succeeded. This might have found an existing allocation.
        // Simply update the state anyway.
        Self::SetValue(this, reg, node);
        OperandForNodeRegister_XMMRegister(node, reg)
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn AssignFixedTemporaries_Register(
        this: *mut Self,
        registers: *mut RegisterFrameState_Register,
        node: *mut NodeBase,
    ) {
        let fixed_temporaries = *RegallocNodeInfo::temporaries_Register(NodeBase::regalloc_info(node));
        // Make sure that any initially set temporaries are definitely free.
        let mut begin_1: RegListBase_Register_Iterator_ = fixed_temporaries.begin();
        let end_1: RegListBase_Register_Iterator_ = fixed_temporaries.end();
        while RegListBase_Register_Iterator_::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_Register_Iterator_::op_deref(&raw mut begin_1);
            if !RegisterFrameState_Register::free(registers).has(reg) {
                Self::DropRegisterValue_Register(this, registers, reg, false);
                RegisterFrameState_Register::AddToFree(registers, reg);
            }
            RegisterFrameState_Register::block(registers, reg);
            RegListBase_Register_Iterator_::op_inc(&raw mut begin_1);
        }
        if (*v8_flags.p()).trace_maglev_regalloc.to_bool() && !fixed_temporaries.is_empty() {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_Register(
                    op_shl_char_traits_i8_i8_ptr(
                        MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                        c"Fixed Temporaries: ".as_ptr(),
                    ),
                    fixed_temporaries,
                ),
                c"\n".as_ptr(),
            );
        }
        // After allocating the specific/fixed temporary registers, we empty the node
        // set, so that it is used to allocate only the arbitrary/available temporary
        // register that is going to be inserted in the scratch scope.
        *RegallocNodeInfo::temporaries_Register(NodeBase::regalloc_info(node)) = RegListBase_Register::new();
    }

    pub unsafe fn AssignFixedTemporaries_XMMRegister(
        this: *mut Self,
        registers: *mut RegisterFrameState_XMMRegister,
        node: *mut NodeBase,
    ) {
        let fixed_temporaries = *RegallocNodeInfo::temporaries_XMMRegister(NodeBase::regalloc_info(node));
        // Make sure that any initially set temporaries are definitely free.
        let mut begin_1: RegListBase_XMMRegister_Iterator_ = fixed_temporaries.begin();
        let end_1: RegListBase_XMMRegister_Iterator_ = fixed_temporaries.end();
        while RegListBase_XMMRegister_Iterator_::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_XMMRegister_Iterator_::op_deref(&raw mut begin_1);
            if !RegisterFrameState_XMMRegister::free(registers).has(reg) {
                Self::DropRegisterValue_XMMRegister_RegisterFrameState_XMMRegister_ref_XMMRegister_(
                    this, registers, reg, false,
                );
                RegisterFrameState_XMMRegister::AddToFree(registers, reg);
            }
            RegisterFrameState_XMMRegister::block(registers, reg);
            RegListBase_XMMRegister_Iterator_::op_inc(&raw mut begin_1);
        }
        if (*v8_flags.p()).trace_maglev_regalloc.to_bool() && !fixed_temporaries.is_empty() {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_XMMRegister(
                    op_shl_char_traits_i8_i8_ptr(
                        MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                        c"Fixed Double Temporaries: ".as_ptr(),
                    ),
                    fixed_temporaries,
                ),
                c"\n".as_ptr(),
            );
        }
        // After allocating the specific/fixed temporary registers, we empty the node
        // set, so that it is used to allocate only the arbitrary/available temporary
        // register that is going to be inserted in the scratch scope.
        *RegallocNodeInfo::temporaries_XMMRegister(NodeBase::regalloc_info(node)) = RegListBase_XMMRegister::new();
    }

    pub unsafe fn AssignFixedTemporaries(this: *mut Self, node: *mut NodeBase) {
        Self::AssignFixedTemporaries_Register(this, &raw mut (*this).general_registers_, node);
        Self::AssignFixedTemporaries_XMMRegister(this, &raw mut (*this).double_registers_, node);
    }
}

pub unsafe fn GetReservedRegisters_Register(node_base: *mut NodeBase) -> RegListBase_Register {
    if !NodeBase::Is_ValueNode(node_base) {
        return RegListBase_Register::new();
    }
    let node = NodeBase::Cast_ValueNode(node_base);
    let operand =
        UnallocatedOperand::cast_InstructionOperand_ref(ValueLocation::operand(Node::result(node as *mut Node)));
    let mut reserved = RegListBase_Register::new_initializer_list_Register(initializer_list_Register {
        __begin_: &[RegallocValueNodeInfo::GetRegisterHint_Register(ValueNode::regalloc_info(node))]
            as *const [Register; 1] as *const Register,
        __size_: 1,
    });
    if operand.basic_policy() as i32 == UnallocatedOperand::FIXED_SLOT as i32 {
        return reserved;
    }
    if operand.extended_policy() as i32 == UnallocatedOperand::FIXED_REGISTER as i32 {
        RegListBase_Register::set(
            &raw mut reserved,
            RegisterBase_Register_16::from_code(operand.fixed_register_index() as i8),
        );
    }
    reserved
}

pub unsafe fn GetReservedRegisters_XMMRegister(node_base: *mut NodeBase) -> RegListBase_XMMRegister {
    if !NodeBase::Is_ValueNode(node_base) {
        return RegListBase_XMMRegister::new();
    }
    let node = NodeBase::Cast_ValueNode(node_base);
    let operand =
        UnallocatedOperand::cast_InstructionOperand_ref(ValueLocation::operand(Node::result(node as *mut Node)));
    let mut reserved = RegListBase_XMMRegister::new_initializer_list_XMMRegister(initializer_list_XMMRegister {
        __begin_: &[RegallocValueNodeInfo::GetRegisterHint_XMMRegister(ValueNode::regalloc_info(node))]
            as *const [XMMRegister; 1] as *const XMMRegister,
        __size_: 1,
    });
    if operand.basic_policy() as i32 == UnallocatedOperand::FIXED_SLOT as i32 {
        return reserved;
    }
    if operand.extended_policy() as i32 == UnallocatedOperand::FIXED_FP_REGISTER as i32 {
        RegListBase_XMMRegister::set(
            &raw mut reserved,
            RegisterBase_XMMRegister_16::from_code(operand.fixed_register_index() as i8),
        );
    }
    reserved
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn AssignArbitraryTemporaries_Register(
        this: *mut Self,
        registers: *mut RegisterFrameState_Register,
        node: *mut NodeBase,
    ) {
        let num_temporaries_needed = NodeBase::num_temporaries_needed_Register(node) as i32;
        if num_temporaries_needed == 0 {
            return;
        }
        let mut temporaries = *RegallocNodeInfo::temporaries_Register(NodeBase::regalloc_info(node));
        let mut remaining_temporaries_needed = num_temporaries_needed;
        // If the node is a ValueNode with a fixed result register, we should not
        // assign a temporary to the result register, nor its hint.
        let reserved = GetReservedRegisters_Register(node);
        let range_1: RegListBase_Register =
            RegisterFrameState_Register::unblocked_free(registers).op_sub_RegListBase_Register(reserved);
        let mut begin_1: RegListBase_Register_Iterator_ = range_1.begin();
        let end_1: RegListBase_Register_Iterator_ = range_1.end();
        while RegListBase_Register_Iterator_::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_Register_Iterator_::op_deref(&raw mut begin_1);
            RegisterFrameState_Register::block(registers, reg);
            RegListBase_Register::set(&raw mut temporaries, reg);
            remaining_temporaries_needed = remaining_temporaries_needed.wrapping_sub(1);
            if remaining_temporaries_needed == 0 {
                break;
            }
            RegListBase_Register_Iterator_::op_inc(&raw mut begin_1);
        }
        // Free extra registers if necessary.
        for _ in 0..remaining_temporaries_needed {
            let reg = Self::FreeUnblockedRegister_Register(this, reserved);
            RegisterFrameState_Register::block(registers, reg);
            RegListBase_Register::set(&raw mut temporaries, reg);
        }
        *RegallocNodeInfo::temporaries_Register(NodeBase::regalloc_info(node)) = temporaries;
        if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_Register(
                    op_shl_char_traits_i8_i8_ptr(
                        MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                        c"Temporaries: ".as_ptr(),
                    ),
                    temporaries,
                ),
                c"\n".as_ptr(),
            );
        }
    }

    pub unsafe fn AssignArbitraryTemporaries_XMMRegister(
        this: *mut Self,
        registers: *mut RegisterFrameState_XMMRegister,
        node: *mut NodeBase,
    ) {
        let num_temporaries_needed = NodeBase::num_temporaries_needed_XMMRegister(node) as i32;
        if num_temporaries_needed == 0 {
            return;
        }
        let mut temporaries = *RegallocNodeInfo::temporaries_XMMRegister(NodeBase::regalloc_info(node));
        let mut remaining_temporaries_needed = num_temporaries_needed;
        // If the node is a ValueNode with a fixed result register, we should not
        // assign a temporary to the result register, nor its hint.
        let reserved = GetReservedRegisters_XMMRegister(node);
        let range_1: RegListBase_XMMRegister =
            RegisterFrameState_XMMRegister::unblocked_free(registers).op_sub(reserved);
        let mut begin_1: RegListBase_XMMRegister_Iterator_ = range_1.begin();
        let end_1: RegListBase_XMMRegister_Iterator_ = range_1.end();
        while RegListBase_XMMRegister_Iterator_::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_XMMRegister_Iterator_::op_deref(&raw mut begin_1);
            RegisterFrameState_XMMRegister::block(registers, reg);
            RegListBase_XMMRegister::set(&raw mut temporaries, reg);
            remaining_temporaries_needed = remaining_temporaries_needed.wrapping_sub(1);
            if remaining_temporaries_needed == 0 {
                break;
            }
            RegListBase_XMMRegister_Iterator_::op_inc(&raw mut begin_1);
        }
        // Free extra registers if necessary.
        for _ in 0..remaining_temporaries_needed {
            let reg = Self::FreeUnblockedRegister_XMMRegister(this, reserved);
            RegisterFrameState_XMMRegister::block(registers, reg);
            RegListBase_XMMRegister::set(&raw mut temporaries, reg);
        }
        *RegallocNodeInfo::temporaries_XMMRegister(NodeBase::regalloc_info(node)) = temporaries;
        if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_XMMRegister(
                    op_shl_char_traits_i8_i8_ptr(
                        MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                        c"Double Temporaries: ".as_ptr(),
                    ),
                    temporaries,
                ),
                c"\n".as_ptr(),
            );
        }
    }

    pub unsafe fn AssignArbitraryTemporaries(this: *mut Self, node: *mut NodeBase) {
        Self::AssignArbitraryTemporaries_Register(this, &raw mut (*this).general_registers_, node);
        Self::AssignArbitraryTemporaries_XMMRegister(this, &raw mut (*this).double_registers_, node);
    }

    pub unsafe fn maglev_ForEachMergePointRegisterState_Lambda_ref_MergePointRegisterState_ref_Lambda_ref_2107_6b112(
        this: *mut Self,
        merge_point_state: *mut MergePointRegisterState,
        f: *mut StraightForwardRegisterAllocator_InitializeRegisterValues_Lambda,
    ) {
        MergePointRegisterState::maglev_ForEachGeneralRegister_Lambda_Lambda_ref_264_12afb(
            merge_point_state,
            &mut maglev_StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_ref_Lambda_2110_ee8f7 {
                f,
                this_: this,
            },
        );
        MergePointRegisterState::maglev_ForEachDoubleRegister_Lambda_Lambda_ref_273_d721d(
            merge_point_state,
            &mut maglev_StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_ref_Lambda_2114_2c35c {
                f,
                this_: this,
            },
        );
    }

    pub unsafe fn maglev_ForEachMergePointRegisterState_Lambda_ref_MergePointRegisterState_ref_Lambda_ref_2107_08037(
        this: *mut Self,
        merge_point_state: *mut MergePointRegisterState,
        f: *mut StraightForwardRegisterAllocator_InitializeBranchTargetRegisterValues_Lambda,
    ) {
        MergePointRegisterState::maglev_ForEachGeneralRegister_Lambda_Lambda_ref_264_5133e(
            merge_point_state,
            &mut maglev_StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_ref_Lambda_2110_ae6de {
                f,
                this_: this,
            },
        );
        MergePointRegisterState::maglev_ForEachDoubleRegister_Lambda_Lambda_ref_273_b0ea4(
            merge_point_state,
            &mut maglev_StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_ref_Lambda_2114_bbc08 {
                f,
                this_: this,
            },
        );
    }

    pub unsafe fn maglev_ForEachMergePointRegisterState_Lambda_ref_MergePointRegisterState_ref_Lambda_ref_2107_4e3e1(
        this: *mut Self,
        merge_point_state: *mut MergePointRegisterState,
        f: *mut StraightForwardRegisterAllocator_InitializeEmptyBlockRegisterValues_Lambda,
    ) {
        MergePointRegisterState::maglev_ForEachGeneralRegister_Lambda_Lambda_ref_264_4ecd0(
            merge_point_state,
            &mut maglev_StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_ref_Lambda_2110_3da73 {
                f,
                this_: this,
            },
        );
        MergePointRegisterState::maglev_ForEachDoubleRegister_Lambda_Lambda_ref_273_6459c(
            merge_point_state,
            &mut maglev_StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_ref_Lambda_2114_3ed51 {
                f,
                this_: this,
            },
        );
    }

    pub unsafe fn maglev_ForEachMergePointRegisterState_Lambda_ref_MergePointRegisterState_ref_Lambda_ref_2107_354c3(
        this: *mut Self,
        merge_point_state: *mut MergePointRegisterState,
        f: *mut StraightForwardRegisterAllocator_MergeRegisterValues_Lambda,
    ) {
        MergePointRegisterState::maglev_ForEachGeneralRegister_Lambda_Lambda_ref_264_5be8b(
            merge_point_state,
            &mut maglev_StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_ref_Lambda_2110_e2391 {
                f,
                this_: this,
            },
        );
        MergePointRegisterState::maglev_ForEachDoubleRegister_Lambda_Lambda_ref_273_92b0e(
            merge_point_state,
            &mut maglev_StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_ref_Lambda_2114_01008 {
                f,
                this_: this,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_ref_Lambda_2110_ee8f7 {
    pub f: *mut StraightForwardRegisterAllocator_InitializeRegisterValues_Lambda,
    pub this_: *mut StraightForwardRegisterAllocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_ref_Lambda_2110_3da73 {
    pub f: *mut StraightForwardRegisterAllocator_InitializeEmptyBlockRegisterValues_Lambda,
    pub this_: *mut StraightForwardRegisterAllocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_ref_Lambda_2110_e2391 {
    pub f: *mut StraightForwardRegisterAllocator_MergeRegisterValues_Lambda,
    pub this_: *mut StraightForwardRegisterAllocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_ref_Lambda_2110_ae6de {
    pub f: *mut StraightForwardRegisterAllocator_InitializeBranchTargetRegisterValues_Lambda,
    pub this_: *mut StraightForwardRegisterAllocator,
}

impl maglev_StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_ref_Lambda_2110_ee8f7 {
    #[inline]
    pub unsafe fn call(this: *const Self, reg: Register, state: RegisterState) {
        StraightForwardRegisterAllocator_InitializeRegisterValues_Lambda::call_b26e(
            (*this).f,
            &raw mut (*(*this).this_).general_registers_,
            reg,
            state,
        );
    }
}

impl maglev_StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_ref_Lambda_2110_ae6de {
    #[inline]
    pub unsafe fn call(this: *const Self, reg: Register, state: *mut RegisterState) {
        StraightForwardRegisterAllocator_InitializeBranchTargetRegisterValues_Lambda::call_d8f8(
            (*this).f,
            &raw mut (*(*this).this_).general_registers_,
            reg,
            state,
        );
    }
}

impl maglev_StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_ref_Lambda_2110_3da73 {
    #[inline]
    pub unsafe fn call(this: *const Self, reg: Register, state: *mut RegisterState) {
        StraightForwardRegisterAllocator_InitializeEmptyBlockRegisterValues_Lambda::call_7464(
            (*this).f,
            &raw mut (*(*this).this_).general_registers_,
            reg,
            state,
        );
    }
}

impl maglev_StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_ref_Lambda_2110_e2391 {
    #[inline]
    pub unsafe fn call(this: *const Self, reg: Register, state: *mut RegisterState) {
        StraightForwardRegisterAllocator_MergeRegisterValues_Lambda::call_9fca(
            (*this).f,
            &raw mut (*(*this).this_).general_registers_,
            reg,
            state,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_ref_Lambda_2114_2c35c {
    pub f: *mut StraightForwardRegisterAllocator_InitializeRegisterValues_Lambda,
    pub this_: *mut StraightForwardRegisterAllocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_ref_Lambda_2114_3ed51 {
    pub f: *mut StraightForwardRegisterAllocator_InitializeEmptyBlockRegisterValues_Lambda,
    pub this_: *mut StraightForwardRegisterAllocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_ref_Lambda_2114_01008 {
    pub f: *mut StraightForwardRegisterAllocator_MergeRegisterValues_Lambda,
    pub this_: *mut StraightForwardRegisterAllocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct maglev_StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_ref_Lambda_2114_bbc08 {
    pub f: *mut StraightForwardRegisterAllocator_InitializeBranchTargetRegisterValues_Lambda,
    pub this_: *mut StraightForwardRegisterAllocator,
}

impl maglev_StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_ref_Lambda_2114_2c35c {
    #[inline]
    pub unsafe fn call(this: *const Self, reg: XMMRegister, state: RegisterState) {
        StraightForwardRegisterAllocator_InitializeRegisterValues_Lambda::call_bfbf(
            (*this).f,
            &raw mut (*(*this).this_).double_registers_,
            reg,
            state,
        );
    }
}

impl maglev_StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_ref_Lambda_2114_bbc08 {
    #[inline]
    pub unsafe fn call(this: *const Self, reg: XMMRegister, state: *mut RegisterState) {
        StraightForwardRegisterAllocator_InitializeBranchTargetRegisterValues_Lambda::call_3bd6(
            (*this).f,
            &raw mut (*(*this).this_).double_registers_,
            reg,
            state,
        );
    }
}

impl maglev_StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_ref_Lambda_2114_3ed51 {
    #[inline]
    pub unsafe fn call(this: *const Self, reg: XMMRegister, state: *mut RegisterState) {
        StraightForwardRegisterAllocator_InitializeEmptyBlockRegisterValues_Lambda::call_386e(
            (*this).f,
            &raw mut (*(*this).this_).double_registers_,
            reg,
            state,
        );
    }
}

impl maglev_StraightForwardRegisterAllocator_ForEachMergePointRegisterState_Lambda_ref_Lambda_2114_01008 {
    #[inline]
    pub unsafe fn call(this: *const Self, reg: XMMRegister, state: *mut RegisterState) {
        StraightForwardRegisterAllocator_MergeRegisterValues_Lambda::call_f345(
            (*this).f,
            &raw mut (*(*this).this_).double_registers_,
            reg,
            state,
        );
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn ClearRegisterValues(this: *mut Self) {
        let ClearRegisterState = StraightForwardRegisterAllocator_ClearRegisterValues_Lambda { _empty: 0 };
        StraightForwardRegisterAllocator_ClearRegisterValues_Lambda::call_RegisterFrameState_Register(
            &raw const ClearRegisterState,
            &raw mut (*this).general_registers_,
        );
        StraightForwardRegisterAllocator_ClearRegisterValues_Lambda::call_RegisterFrameState_XMMRegister(
            &raw const ClearRegisterState,
            &raw mut (*this).double_registers_,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StraightForwardRegisterAllocator_ClearRegisterValues_Lambda {
    pub _empty: u8,
}

impl StraightForwardRegisterAllocator_ClearRegisterValues_Lambda {
    #[inline]
    pub unsafe fn call_RegisterFrameState_Register(this: *const Self, registers: *mut RegisterFrameState_Register) {
        while !RegisterFrameState_Register::used(registers).is_empty() {
            let reg: Register = RegisterFrameState_Register::used(registers).first();
            let node = RegisterFrameState_Register::GetValue(registers, reg);
            RegisterFrameState_Register::FreeRegistersUsedBy(registers, node);
        }
    }

    #[inline]
    pub unsafe fn call_RegisterFrameState_XMMRegister(
        this: *const Self,
        registers: *mut RegisterFrameState_XMMRegister,
    ) {
        while !RegisterFrameState_XMMRegister::used(registers).is_empty() {
            let reg: XMMRegister = RegisterFrameState_XMMRegister::used(registers).first();
            let node = RegisterFrameState_XMMRegister::GetValue(registers, reg);
            RegisterFrameState_XMMRegister::FreeRegistersUsedBy(registers, node);
        }
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn InitializeRegisterValues(this: *mut Self, target_state: *mut MergePointRegisterState) {
        // First clear the register state.
        Self::ClearRegisterValues(this);
        // Then fill it in with target information.
        let mut fill = StraightForwardRegisterAllocator_InitializeRegisterValues_Lambda { _empty: 0 };
        Self::maglev_ForEachMergePointRegisterState_Lambda_ref_MergePointRegisterState_ref_Lambda_ref_2107_6b112(
            this,
            target_state,
            &raw mut fill,
        );
        // SetValue will have blocked registers, unblock them.
        RegisterFrameState_Register::clear_blocked(&raw mut (*this).general_registers_);
        RegisterFrameState_XMMRegister::clear_blocked(&raw mut (*this).double_registers_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StraightForwardRegisterAllocator_InitializeRegisterValues_Lambda {
    pub _empty: u8,
}

impl StraightForwardRegisterAllocator_InitializeRegisterValues_Lambda {
    #[inline]
    pub unsafe fn call_b26e(
        this: *const Self,
        registers: *mut RegisterFrameState_Register,
        reg: Register,
        state: RegisterState,
    ) {
        let mut node = std::ptr::null_mut::<ValueNode>();
        let mut merge = std::ptr::null_mut::<RegisterMerge>();
        LoadMergeState_ValueNode_ptr_ptr(state, &raw mut node, &raw mut merge);
        if !node.is_null() {
            RegisterFrameState_Register::RemoveFromFree(registers, reg);
            RegisterFrameState_Register::SetValue(registers, reg, node);
        }
    }

    #[inline]
    pub unsafe fn call_bfbf(
        this: *const Self,
        registers: *mut RegisterFrameState_XMMRegister,
        reg: XMMRegister,
        state: RegisterState,
    ) {
        let mut node = std::ptr::null_mut::<ValueNode>();
        let mut merge = std::ptr::null_mut::<RegisterMerge>();
        LoadMergeState_ValueNode_ptr_ptr(state, &raw mut node, &raw mut merge);
        if !node.is_null() {
            RegisterFrameState_XMMRegister::RemoveFromFree(registers, reg);
            RegisterFrameState_XMMRegister::SetValue(registers, reg, node);
        }
    }
}

impl StraightForwardRegisterAllocator {
    // If a node needs a register before the first call and after the last call of
    // the loop, initialize the merge state with a register for this node to avoid
    // an unnecessary spill + reload on every iteration.
    pub unsafe fn HoistLoopReloads_Register(
        this: *mut Self,
        target: *mut BasicBlock,
        registers: *mut RegisterFrameState_Register,
    ) {
        let info = raw_hash_set_1ad9::find_u32(
            &raw mut (*(*this).regalloc_info_).loop_info_.base.base,
            &BasicBlock::id(target),
        );
        if container_internal_op_eq_iterator_ref_iterator_ref_4191b(
            &raw const info,
            &raw_hash_set_1ad9::end(&raw mut (*(*this).regalloc_info_).loop_info_.base.base),
        ) {
            return;
        }
        let range_1: *mut ZoneList_ValueNode_ptr =
            &raw mut (*raw_hash_set_1ad9_iterator::op_arrow(&raw const info)).second.reload_hints_;
        for node in rt::values(ZoneList_ValueNode_ptr::begin(range_1), ZoneList_ValueNode_ptr::end(range_1)) {
            let node_info = ValueNode::regalloc_info(node);
            if RegisterFrameState_Register::free(registers).is_empty() {
                break;
            }
            if RegallocValueNodeInfo::has_register(node_info) {
                continue;
            }
            // The value is in a liveness hole, don't try to reload it.
            if !RegallocValueNodeInfo::is_loadable(node_info) {
                continue;
            }
            if ValueNode::use_double_register(node) || (!ValueNode::use_double_register(node) && false) {
                continue;
            }
            let mut target_reg = RegallocValueNodeInfo::GetRegisterHint_Register(node_info);
            if !RegisterFrameState_Register::free(registers).has(target_reg) {
                target_reg = RegisterFrameState_Register::free(registers).first();
            }
            let target_operand = AllocatedOperand::new(
                LocationOperand::REGISTER,
                ValueNode::GetMachineRepresentation(node),
                target_reg.base.code() as i32,
            );
            RegisterFrameState_Register::RemoveFromFree(registers, target_reg);
            RegisterFrameState_Register::SetValueWithoutBlocking(registers, target_reg, node);
            Self::AddMoveBeforeCurrentNode(this, node, RegallocValueNodeInfo::loadable_slot(node_info), target_operand);
        }
    }

    pub unsafe fn HoistLoopReloads_XMMRegister(
        this: *mut Self,
        target: *mut BasicBlock,
        registers: *mut RegisterFrameState_XMMRegister,
    ) {
        let info = raw_hash_set_1ad9::find_u32(
            &raw mut (*(*this).regalloc_info_).loop_info_.base.base,
            &BasicBlock::id(target),
        );
        if container_internal_op_eq_iterator_ref_iterator_ref_4191b(
            &raw const info,
            &raw_hash_set_1ad9::end(&raw mut (*(*this).regalloc_info_).loop_info_.base.base),
        ) {
            return;
        }
        let range_1: *mut ZoneList_ValueNode_ptr =
            &raw mut (*raw_hash_set_1ad9_iterator::op_arrow(&raw const info)).second.reload_hints_;
        for node in rt::values(ZoneList_ValueNode_ptr::begin(range_1), ZoneList_ValueNode_ptr::end(range_1)) {
            let node_info = ValueNode::regalloc_info(node);
            if RegisterFrameState_XMMRegister::free(registers).is_empty() {
                break;
            }
            if RegallocValueNodeInfo::has_register(node_info) {
                continue;
            }
            // The value is in a liveness hole, don't try to reload it.
            if !RegallocValueNodeInfo::is_loadable(node_info) {
                continue;
            }
            if !ValueNode::use_double_register(node) {
                continue;
            }
            let mut target_reg = RegallocValueNodeInfo::GetRegisterHint_XMMRegister(node_info);
            if !RegisterFrameState_XMMRegister::free(registers).has(target_reg) {
                target_reg = RegisterFrameState_XMMRegister::free(registers).first();
            }
            let target_operand = AllocatedOperand::new(
                LocationOperand::REGISTER,
                ValueNode::GetMachineRepresentation(node),
                target_reg.base.code() as i32,
            );
            RegisterFrameState_XMMRegister::RemoveFromFree(registers, target_reg);
            RegisterFrameState_XMMRegister::SetValueWithoutBlocking(registers, target_reg, node);
            Self::AddMoveBeforeCurrentNode(this, node, RegallocValueNodeInfo::loadable_slot(node_info), target_operand);
        }
    }

    // Same as above with spills: if the node does not need a register before the
    // first call and after the last call of the loop, keep it spilled in the merge
    // state to avoid an unnecessary reload + spill on every iteration.
    pub unsafe fn HoistLoopSpills(this: *mut Self, target: *mut BasicBlock) {
        let info = raw_hash_set_1ad9::find_u32(
            &raw mut (*(*this).regalloc_info_).loop_info_.base.base,
            &BasicBlock::id(target),
        );
        if container_internal_op_eq_iterator_ref_iterator_ref_4191b(
            &raw const info,
            &raw_hash_set_1ad9::end(&raw mut (*(*this).regalloc_info_).loop_info_.base.base),
        ) {
            return;
        }
        let range_1: *mut ZoneList_ValueNode_ptr =
            &raw mut (*raw_hash_set_1ad9_iterator::op_arrow(&raw const info)).second.spill_hints_;
        for node in rt::values(ZoneList_ValueNode_ptr::begin(range_1), ZoneList_ValueNode_ptr::end(range_1)) {
            let node_info = ValueNode::regalloc_info(node);
            if !RegallocValueNodeInfo::has_register(node_info) {
                continue;
            }
            // Do not move to a different register, the goal is to keep the value
            // spilled on the back-edge.
            let kForceSpill: bool = true;
            if ValueNode::use_double_register(node) {
                let range_2 = RegallocValueNodeInfo::result_registers_XMMRegister(node_info);
                let mut begin_2: RegListBase_XMMRegister_Iterator_ = range_2.begin();
                let end_2: RegListBase_XMMRegister_Iterator_ = range_2.end();
                while RegListBase_XMMRegister_Iterator_::op_ne(&raw mut begin_2, end_2) {
                    let reg = RegListBase_XMMRegister_Iterator_::op_deref(&raw mut begin_2);
                    Self::DropRegisterValueAtEnd_XMMRegister(this, reg, kForceSpill);
                    RegListBase_XMMRegister_Iterator_::op_inc(&raw mut begin_2);
                }
            } else {
                let range_3 = RegallocValueNodeInfo::result_registers_Register(node_info);
                let mut begin_3: RegListBase_Register_Iterator_ = range_3.begin();
                let end_3: RegListBase_Register_Iterator_ = range_3.end();
                while RegListBase_Register_Iterator_::op_ne(&raw mut begin_3, end_3) {
                    let reg = RegListBase_Register_Iterator_::op_deref(&raw mut begin_3);
                    Self::DropRegisterValueAtEnd_Register(this, reg, kForceSpill);
                    RegListBase_Register_Iterator_::op_inc(&raw mut begin_3);
                }
            }
        }
    }

    pub unsafe fn InitializeBranchTargetRegisterValues(
        this: *mut Self,
        mut source: *mut ControlNode,
        mut target: *mut BasicBlock,
    ) {
        let target_state = Zone::New_MergePointRegisterState(MaglevCompilationInfo::zone((*this).compilation_info_));
        let mut init = StraightForwardRegisterAllocator_InitializeBranchTargetRegisterValues_Lambda {
            source: &raw mut source,
            target: &raw mut target,
        };
        Self::HoistLoopReloads_Register(this, target, &raw mut (*this).general_registers_);
        Self::HoistLoopReloads_XMMRegister(this, target, &raw mut (*this).double_registers_);
        Self::HoistLoopSpills(this, target);
        Self::maglev_ForEachMergePointRegisterState_Lambda_ref_MergePointRegisterState_ref_Lambda_ref_2107_08037(
            this,
            target_state,
            &raw mut init,
        );
        MergePointInterpreterFrameState::set_register_state(BasicBlock::state(target), target_state);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StraightForwardRegisterAllocator_InitializeBranchTargetRegisterValues_Lambda {
    pub source: *mut *mut ControlNode,
    pub target: *mut *mut BasicBlock,
}

impl StraightForwardRegisterAllocator_InitializeBranchTargetRegisterValues_Lambda {
    #[inline]
    pub unsafe fn call_d8f8(
        this: *const Self,
        registers: *mut RegisterFrameState_Register,
        reg: Register,
        state: *mut RegisterState,
    ) {
        let mut node: *mut ValueNode = std::ptr::null_mut::<ValueNode>();
        if !RegisterFrameState_Register::free(registers).has(reg) {
            node = RegisterFrameState_Register::GetValue(registers, reg);
            if !IsLiveAtTarget(node, *(*this).source, *(*this).target) {
                node = std::ptr::null_mut::<ValueNode>();
            }
        }
        *state = RegisterState::new_void_ptr(node as *mut rt::c_void, initialized_node);
    }

    #[inline]
    pub unsafe fn call_3bd6(
        this: *const Self,
        registers: *mut RegisterFrameState_XMMRegister,
        reg: XMMRegister,
        state: *mut RegisterState,
    ) {
        let mut node: *mut ValueNode = std::ptr::null_mut::<ValueNode>();
        if !RegisterFrameState_XMMRegister::free(registers).has(reg) {
            node = RegisterFrameState_XMMRegister::GetValue(registers, reg);
            if !IsLiveAtTarget(node, *(*this).source, *(*this).target) {
                node = std::ptr::null_mut::<ValueNode>();
            }
        }
        *state = RegisterState::new_void_ptr(node as *mut rt::c_void, initialized_node);
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn InitializeEmptyBlockRegisterValues(
        this: *mut Self,
        mut source: *mut ControlNode,
        mut target: *mut BasicBlock,
    ) {
        let register_state = Zone::New_MergePointRegisterState(MaglevCompilationInfo::zone((*this).compilation_info_));
        let mut init = StraightForwardRegisterAllocator_InitializeEmptyBlockRegisterValues_Lambda {
            source: &raw mut source,
            target: &raw mut target,
        };
        Self::maglev_ForEachMergePointRegisterState_Lambda_ref_MergePointRegisterState_ref_Lambda_ref_2107_4e3e1(
            this,
            register_state,
            &raw mut init,
        );
        BasicBlock::set_edge_split_block_register_state(target, register_state);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StraightForwardRegisterAllocator_InitializeEmptyBlockRegisterValues_Lambda {
    pub source: *mut *mut ControlNode,
    pub target: *mut *mut BasicBlock,
}

impl StraightForwardRegisterAllocator_InitializeEmptyBlockRegisterValues_Lambda {
    #[inline]
    pub unsafe fn call_7464(
        this: *const Self,
        registers: *mut RegisterFrameState_Register,
        reg: Register,
        state: *mut RegisterState,
    ) {
        let mut node: *mut ValueNode = std::ptr::null_mut::<ValueNode>();
        if !RegisterFrameState_Register::free(registers).has(reg) {
            node = RegisterFrameState_Register::GetValue(registers, reg);
            if !IsLiveAtTarget(node, *(*this).source, *(*this).target) {
                node = std::ptr::null_mut::<ValueNode>();
            }
        }
        *state = RegisterState::new_void_ptr(node as *mut rt::c_void, initialized_node);
    }

    #[inline]
    pub unsafe fn call_386e(
        this: *const Self,
        registers: *mut RegisterFrameState_XMMRegister,
        reg: XMMRegister,
        state: *mut RegisterState,
    ) {
        let mut node: *mut ValueNode = std::ptr::null_mut::<ValueNode>();
        if !RegisterFrameState_XMMRegister::free(registers).has(reg) {
            node = RegisterFrameState_XMMRegister::GetValue(registers, reg);
            if !IsLiveAtTarget(node, *(*this).source, *(*this).target) {
                node = std::ptr::null_mut::<ValueNode>();
            }
        }
        *state = RegisterState::new_void_ptr(node as *mut rt::c_void, initialized_node);
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn MergeRegisterValues(
        this: *mut Self,
        mut control: *mut ControlNode,
        mut target: *mut BasicBlock,
        mut predecessor_id: i32,
    ) {
        if BasicBlock::is_edge_split_block(target) {
            Self::InitializeEmptyBlockRegisterValues(this, control, target);
            return;
        }
        if !MergePointInterpreterFrameState::has_register_state(BasicBlock::state(target)) {
            // This is the first block we're merging, initialize the values.
            Self::InitializeBranchTargetRegisterValues(this, control, target);
            return;
        }
        let target_state: *mut MergePointRegisterState =
            MergePointInterpreterFrameState::register_state(BasicBlock::state(target));
        if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
            op_shl_char_traits_i8_i8_ptr(
                MaglevPrintingVisitor::os((*this).printing_visitor_.op_arrow()),
                c"Merging registers...\n".as_ptr(),
            );
        }
        let mut predecessor_count =
            MergePointInterpreterFrameState::predecessor_count(BasicBlock::state(target)) as i32;
        let mut merge = StraightForwardRegisterAllocator_MergeRegisterValues_Lambda {
            control: &raw mut control,
            target: &raw mut target,
            this_: this,
            predecessor_id: &raw mut predecessor_id,
            predecessor_count: &raw mut predecessor_count,
        };
        Self::maglev_ForEachMergePointRegisterState_Lambda_ref_MergePointRegisterState_ref_Lambda_ref_2107_354c3(
            this,
            target_state,
            &raw mut merge,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StraightForwardRegisterAllocator_MergeRegisterValues_Lambda {
    pub control: *mut *mut ControlNode,
    pub target: *mut *mut BasicBlock,
    pub this_: *mut StraightForwardRegisterAllocator,
    pub predecessor_id: *mut i32,
    pub predecessor_count: *mut i32,
}

impl StraightForwardRegisterAllocator_MergeRegisterValues_Lambda {
    #[inline]
    pub unsafe fn call_9fca(
        this: *const Self,
        registers: *mut RegisterFrameState_Register,
        reg: Register,
        state: *mut RegisterState,
    ) {
        let mut node = std::ptr::null_mut::<ValueNode>();
        let mut merge = std::ptr::null_mut::<RegisterMerge>();
        LoadMergeState_ValueNode_ptr_ptr(*state, &raw mut node, &raw mut merge);
        // This isn't quite the right machine representation for Int32 nodes, but
        // those are stored in the same registers as Tagged nodes so in this case it
        // doesn't matter.
        let mach_repr: MachineRepresentation = machine_representation::kTagged;
        let register_info = AllocatedOperand::new(LocationOperand::REGISTER, mach_repr, reg.base.code() as i32);
        let mut incoming: *mut ValueNode = std::ptr::null_mut::<ValueNode>();
        if !RegisterFrameState_Register::free(registers).has(reg) {
            incoming = RegisterFrameState_Register::GetValue(registers, reg);
            if !IsLiveAtTarget(incoming, *(*this).control, *(*this).target) {
                if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_PrintNodeLabel_ref(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_Register_const_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(
                                        MaglevPrintingVisitor::os((*(*this).this_).printing_visitor_.op_arrow()),
                                        c"  ".as_ptr(),
                                    ),
                                    reg,
                                ),
                                c" - incoming node ".as_ptr(),
                            ),
                            &PrintNodeLabel::new(&raw const (*incoming).base.base),
                        ),
                        c" dead at target\n".as_ptr(),
                    );
                }
                incoming = std::ptr::null_mut::<ValueNode>();
            }
        }
        if incoming == node {
            // We're using the same register as the target already has. If registers
            // are merged, add input information.
            if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                if !node.is_null() {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_PrintNodeLabel_ref(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_Register_const_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(
                                        MaglevPrintingVisitor::os((*(*this).this_).printing_visitor_.op_arrow()),
                                        c"  ".as_ptr(),
                                    ),
                                    reg,
                                ),
                                c" - incoming node same as node: ".as_ptr(),
                            ),
                            &PrintNodeLabel::new(&raw const (*node).base.base),
                        ),
                        c"\n".as_ptr(),
                    );
                }
            }
            if !merge.is_null() {
                *RegisterMerge::operand(merge, *(*this).predecessor_id as usize) = register_info.base.base;
            }
            return;
        }
        if node.is_null() {
            // Don't load new nodes at loop headers.
            if NodeBase::Is_JumpLoop(*(*this).control as *const NodeBase) {
                return;
            }
        } else if !RegallocValueNodeInfo::is_loadable(ValueNode::regalloc_info(node))
            && !RegallocValueNodeInfo::has_register(ValueNode::regalloc_info(node))
        {
            // If we have a node already, but can't load it here, we must be in a
            // liveness hole for it, so nuke the merge state.
            // This can only happen for conversion nodes, as they can split and take
            // over the liveness of the node they are converting.
            // TODO(v8:7700): Overeager DCHECK.
            // DCHECK(node->is_conversion());
            if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_PrintNodeLabel_ref(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_Register_const_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    MaglevPrintingVisitor::os((*(*this).this_).printing_visitor_.op_arrow()),
                                    c"  ".as_ptr(),
                                ),
                                reg,
                            ),
                            c" - can't load ".as_ptr(),
                        ),
                        &PrintNodeLabel::new(&raw const (*node).base.base),
                    ),
                    c", dropping the merge\n".as_ptr(),
                );
            }
            rt::check!(
                !NodeBase::Is_JumpLoop(*(*this).control as *const NodeBase),
                V8_Fatal,
                c"!control->Is<JumpLoop>()"
            );
            *state = RegisterState::new_void_ptr(std::ptr::null_mut::<rt::c_void>(), initialized_node);
            return;
        }
        if !merge.is_null() {
            // The register is already occupied with a different node. Figure out
            // where that node is allocated on the incoming branch.
            *RegisterMerge::operand(merge, *(*this).predecessor_id as usize) =
                RegallocValueNodeInfo::allocation(ValueNode::regalloc_info(node));
            if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_InstructionOperand_ref(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_PrintNodeLabel_ref(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_Register_const_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            MaglevPrintingVisitor::os((*(*this).this_).printing_visitor_.op_arrow()),
                                            c"  ".as_ptr(),
                                        ),
                                        reg,
                                    ),
                                    c" - merge: loading ".as_ptr(),
                                ),
                                &PrintNodeLabel::new(&raw const (*node).base.base),
                            ),
                            c" from ".as_ptr(),
                        ),
                        &RegallocValueNodeInfo::allocation(ValueNode::regalloc_info(node)),
                    ),
                    c" \n".as_ptr(),
                );
            }
            if !incoming.is_null() {}
            return;
        }
        if node.is_null() && !RegallocValueNodeInfo::is_loadable(ValueNode::regalloc_info(incoming)) {
            // If the register is unallocated at the merge point, and the incoming
            // value isn't spilled, that means we must have seen it already in a
            // different register.
            // This maybe not be true for conversion nodes, as they can split and take
            // over the liveness of the node they are converting.
            // TODO(v8:7700): This DCHECK is overeager, {incoming} can be a Phi node
            // containing conversion nodes.
            // DCHECK_IMPLIES(!IsInRegister(target_state, incoming),
            //                incoming->is_conversion());
            if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_PrintNodeLabel_ref(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_Register_const_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    MaglevPrintingVisitor::os((*(*this).this_).printing_visitor_.op_arrow()),
                                    c"  ".as_ptr(),
                                ),
                                reg,
                            ),
                            c" - can't load incoming ".as_ptr(),
                        ),
                        &PrintNodeLabel::new(&raw const (*incoming).base.base),
                    ),
                    c", bailing out\n".as_ptr(),
                );
            }
            return;
        }
        let size: usize = size_of::<RegisterMerge>()
            .wrapping_add((*(*this).predecessor_count as usize).wrapping_mul(size_of::<AllocatedOperand>()));
        let buffer = Zone::Allocate_void_ptr(MaglevCompilationInfo::zone((*(*this).this_).compilation_info_), size);
        merge = rt::new_at(buffer as *mut RegisterMerge, rt::zeroed!(RegisterMerge));
        (*merge).node = if node.is_null() { incoming } else { node };
        // If the register is unallocated at the merge point, allocation so far
        // is the loadable slot for the incoming value. Otherwise all incoming
        // branches agree that the current node is in the register info.
        let info_so_far: InstructionOperand = if node.is_null() {
            RegallocValueNodeInfo::loadable_slot(ValueNode::regalloc_info(incoming))
        } else {
            register_info.base.base
        };
        // Initialize the entire array with info_so_far since we don't know in
        // which order we've seen the predecessors so far. Predecessors we
        // haven't seen yet will simply overwrite their entry later.
        let mut i: i32 = 0;
        while i < *(*this).predecessor_count {
            *RegisterMerge::operand(merge, i as usize) = info_so_far;
            i = i.wrapping_add(1);
        }
        // If the register is unallocated at the merge point, fill in the
        // incoming value. Otherwise find the merge-point node in the incoming
        // state.
        if node.is_null() {
            *RegisterMerge::operand(merge, *(*this).predecessor_id as usize) = register_info.base.base;
            if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_InstructionOperand_ref(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_PrintNodeLabel_ref(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_Register_const_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            MaglevPrintingVisitor::os((*(*this).this_).printing_visitor_.op_arrow()),
                                            c"  ".as_ptr(),
                                        ),
                                        reg,
                                    ),
                                    c" - new merge: loading new ".as_ptr(),
                                ),
                                &PrintNodeLabel::new(&raw const (*incoming).base.base),
                            ),
                            c" from ".as_ptr(),
                        ),
                        &raw const register_info.base.base,
                    ),
                    c" \n".as_ptr(),
                );
            }
        } else {
            *RegisterMerge::operand(merge, *(*this).predecessor_id as usize) =
                RegallocValueNodeInfo::allocation(ValueNode::regalloc_info(node));
            if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_InstructionOperand_ref(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_PrintNodeLabel_ref(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_Register_const_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            MaglevPrintingVisitor::os((*(*this).this_).printing_visitor_.op_arrow()),
                                            c"  ".as_ptr(),
                                        ),
                                        reg,
                                    ),
                                    c" - new merge: loading ".as_ptr(),
                                ),
                                &PrintNodeLabel::new(&raw const (*node).base.base),
                            ),
                            c" from ".as_ptr(),
                        ),
                        &RegallocValueNodeInfo::allocation(ValueNode::regalloc_info(node)),
                    ),
                    c" \n".as_ptr(),
                );
            }
        }
        *state = RegisterState::new_void_ptr(merge as *mut rt::c_void, initialized_merge);
    }

    #[inline]
    pub unsafe fn call_f345(
        this: *const Self,
        registers: *mut RegisterFrameState_XMMRegister,
        reg: XMMRegister,
        state: *mut RegisterState,
    ) {
        let mut node = std::ptr::null_mut::<ValueNode>();
        let mut merge = std::ptr::null_mut::<RegisterMerge>();
        LoadMergeState_ValueNode_ptr_ptr(*state, &raw mut node, &raw mut merge);
        // This isn't quite the right machine representation for Int32 nodes, but
        // those are stored in the same registers as Tagged nodes so in this case it
        // doesn't matter.
        let mach_repr: MachineRepresentation = machine_representation::kFloat64;
        let register_info = AllocatedOperand::new(LocationOperand::REGISTER, mach_repr, reg.base.code() as i32);
        let mut incoming: *mut ValueNode = std::ptr::null_mut::<ValueNode>();
        if !RegisterFrameState_XMMRegister::free(registers).has(reg) {
            incoming = RegisterFrameState_XMMRegister::GetValue(registers, reg);
            if !IsLiveAtTarget(incoming, *(*this).control, *(*this).target) {
                if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_PrintNodeLabel_ref(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_XMMRegister_const_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(
                                        MaglevPrintingVisitor::os((*(*this).this_).printing_visitor_.op_arrow()),
                                        c"  ".as_ptr(),
                                    ),
                                    reg,
                                ),
                                c" - incoming node ".as_ptr(),
                            ),
                            &PrintNodeLabel::new(&raw const (*incoming).base.base),
                        ),
                        c" dead at target\n".as_ptr(),
                    );
                }
                incoming = std::ptr::null_mut::<ValueNode>();
            }
        }
        if incoming == node {
            // We're using the same register as the target already has. If registers
            // are merged, add input information.
            if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                if !node.is_null() {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_PrintNodeLabel_ref(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_XMMRegister_const_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(
                                        MaglevPrintingVisitor::os((*(*this).this_).printing_visitor_.op_arrow()),
                                        c"  ".as_ptr(),
                                    ),
                                    reg,
                                ),
                                c" - incoming node same as node: ".as_ptr(),
                            ),
                            &PrintNodeLabel::new(&raw const (*node).base.base),
                        ),
                        c"\n".as_ptr(),
                    );
                }
            }
            if !merge.is_null() {
                *RegisterMerge::operand(merge, *(*this).predecessor_id as usize) = register_info.base.base;
            }
            return;
        }
        if node.is_null() {
            // Don't load new nodes at loop headers.
            if NodeBase::Is_JumpLoop(*(*this).control as *const NodeBase) {
                return;
            }
        } else if !RegallocValueNodeInfo::is_loadable(ValueNode::regalloc_info(node))
            && !RegallocValueNodeInfo::has_register(ValueNode::regalloc_info(node))
        {
            // If we have a node already, but can't load it here, we must be in a
            // liveness hole for it, so nuke the merge state.
            // This can only happen for conversion nodes, as they can split and take
            // over the liveness of the node they are converting.
            // TODO(v8:7700): Overeager DCHECK.
            // DCHECK(node->is_conversion());
            if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_PrintNodeLabel_ref(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_XMMRegister_const_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    MaglevPrintingVisitor::os((*(*this).this_).printing_visitor_.op_arrow()),
                                    c"  ".as_ptr(),
                                ),
                                reg,
                            ),
                            c" - can't load ".as_ptr(),
                        ),
                        &PrintNodeLabel::new(&raw const (*node).base.base),
                    ),
                    c", dropping the merge\n".as_ptr(),
                );
            }
            rt::check!(
                !NodeBase::Is_JumpLoop(*(*this).control as *const NodeBase),
                V8_Fatal,
                c"!control->Is<JumpLoop>()"
            );
            *state = RegisterState::new_void_ptr(std::ptr::null_mut::<rt::c_void>(), initialized_node);
            return;
        }
        if !merge.is_null() {
            // The register is already occupied with a different node. Figure out
            // where that node is allocated on the incoming branch.
            *RegisterMerge::operand(merge, *(*this).predecessor_id as usize) =
                RegallocValueNodeInfo::allocation(ValueNode::regalloc_info(node));
            if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_InstructionOperand_ref(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_PrintNodeLabel_ref(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_XMMRegister_const_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            MaglevPrintingVisitor::os((*(*this).this_).printing_visitor_.op_arrow()),
                                            c"  ".as_ptr(),
                                        ),
                                        reg,
                                    ),
                                    c" - merge: loading ".as_ptr(),
                                ),
                                &PrintNodeLabel::new(&raw const (*node).base.base),
                            ),
                            c" from ".as_ptr(),
                        ),
                        &RegallocValueNodeInfo::allocation(ValueNode::regalloc_info(node)),
                    ),
                    c" \n".as_ptr(),
                );
            }
            if !incoming.is_null() {}
            return;
        }
        if node.is_null() && !RegallocValueNodeInfo::is_loadable(ValueNode::regalloc_info(incoming)) {
            // If the register is unallocated at the merge point, and the incoming
            // value isn't spilled, that means we must have seen it already in a
            // different register.
            // This maybe not be true for conversion nodes, as they can split and take
            // over the liveness of the node they are converting.
            // TODO(v8:7700): This DCHECK is overeager, {incoming} can be a Phi node
            // containing conversion nodes.
            // DCHECK_IMPLIES(!IsInRegister(target_state, incoming),
            //                incoming->is_conversion());
            if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_PrintNodeLabel_ref(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_XMMRegister_const_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    MaglevPrintingVisitor::os((*(*this).this_).printing_visitor_.op_arrow()),
                                    c"  ".as_ptr(),
                                ),
                                reg,
                            ),
                            c" - can't load incoming ".as_ptr(),
                        ),
                        &PrintNodeLabel::new(&raw const (*incoming).base.base),
                    ),
                    c", bailing out\n".as_ptr(),
                );
            }
            return;
        }
        let size: usize = size_of::<RegisterMerge>()
            .wrapping_add((*(*this).predecessor_count as usize).wrapping_mul(size_of::<AllocatedOperand>()));
        let buffer = Zone::Allocate_void_ptr(MaglevCompilationInfo::zone((*(*this).this_).compilation_info_), size);
        merge = rt::new_at(buffer as *mut RegisterMerge, rt::zeroed!(RegisterMerge));
        (*merge).node = if node.is_null() { incoming } else { node };
        // If the register is unallocated at the merge point, allocation so far
        // is the loadable slot for the incoming value. Otherwise all incoming
        // branches agree that the current node is in the register info.
        let info_so_far: InstructionOperand = if node.is_null() {
            RegallocValueNodeInfo::loadable_slot(ValueNode::regalloc_info(incoming))
        } else {
            register_info.base.base
        };
        // Initialize the entire array with info_so_far since we don't know in
        // which order we've seen the predecessors so far. Predecessors we
        // haven't seen yet will simply overwrite their entry later.
        let mut i: i32 = 0;
        while i < *(*this).predecessor_count {
            *RegisterMerge::operand(merge, i as usize) = info_so_far;
            i = i.wrapping_add(1);
        }
        // If the register is unallocated at the merge point, fill in the
        // incoming value. Otherwise find the merge-point node in the incoming
        // state.
        if node.is_null() {
            *RegisterMerge::operand(merge, *(*this).predecessor_id as usize) = register_info.base.base;
            if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_InstructionOperand_ref(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_PrintNodeLabel_ref(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_XMMRegister_const_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            MaglevPrintingVisitor::os((*(*this).this_).printing_visitor_.op_arrow()),
                                            c"  ".as_ptr(),
                                        ),
                                        reg,
                                    ),
                                    c" - new merge: loading new ".as_ptr(),
                                ),
                                &PrintNodeLabel::new(&raw const (*incoming).base.base),
                            ),
                            c" from ".as_ptr(),
                        ),
                        &raw const register_info.base.base,
                    ),
                    c" \n".as_ptr(),
                );
            }
        } else {
            *RegisterMerge::operand(merge, *(*this).predecessor_id as usize) =
                RegallocValueNodeInfo::allocation(ValueNode::regalloc_info(node));
            if (*v8_flags.p()).trace_maglev_regalloc.to_bool() {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_InstructionOperand_ref(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_PrintNodeLabel_ref(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_XMMRegister_const_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            MaglevPrintingVisitor::os((*(*this).this_).printing_visitor_.op_arrow()),
                                            c"  ".as_ptr(),
                                        ),
                                        reg,
                                    ),
                                    c" - new merge: loading ".as_ptr(),
                                ),
                                &PrintNodeLabel::new(&raw const (*node).base.base),
                            ),
                            c" from ".as_ptr(),
                        ),
                        &RegallocValueNodeInfo::allocation(ValueNode::regalloc_info(node)),
                    ),
                    c" \n".as_ptr(),
                );
            }
        }
        *state = RegisterState::new_void_ptr(merge as *mut rt::c_void, initialized_merge);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegallocBlockInfo {
    pub loop_info_: flat_hash_map_u32_2581,
}

impl rt::Destroy for RegallocBlockInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegallocBlockInfo) { RegallocBlockInfo::dtor(this) }
}

impl RegallocBlockInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { loop_info_: flat_hash_map_u32_2581::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { flat_hash_map_u32_2581::dtor(&raw mut (*this).loop_info_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegallocBlockInfo_RegallocLoopInfo {
    // Hints about which nodes should be in registers or spilled when entering
    // a loop.
    pub reload_hints_: ZoneList_ValueNode_ptr,
    pub spill_hints_: ZoneList_ValueNode_ptr,
}

impl RegallocBlockInfo_RegallocLoopInfo {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        ZoneList_ValueNode_ptr::ctor(&raw mut (*this).reload_hints_, &raw mut (*p1).reload_hints_);
        ZoneList_ValueNode_ptr::ctor(&raw mut (*this).spill_hints_, &raw mut (*p1).spill_hints_);
    }

    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self { reload_hints_: ZoneList_ValueNode_ptr::new(0, zone), spill_hints_: ZoneList_ValueNode_ptr::new(0, zone) }
    }
}

// Represents the state of the register frame during register allocation,
// including current register values, and the state of each register.
//
// Register state encodes two orthogonal concepts:
//
//   1. Used/free registers: Which registers currently hold a valid value,
//   2. Blocked/unblocked registers: Which registers can be modified during the
//      current allocation.
//
// The combination of these encodes values in different states:
//
//  Free + unblocked: Completely unused registers which can be used for
//                    anything.
//  Used + unblocked: Live values that can be spilled if there is register
//                    pressure.
//  Used + blocked:   Values that are in a register and are used as an input in
//                    the current allocation.
//  Free + blocked:   Unused registers that are reserved as temporaries, or
//                    inputs that will get clobbered during the execution of the
//                    node being allocated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterFrameState_Register {
    pub values_: [*mut ValueNode; 16],
    pub free_: RegListBase_Register,
    pub blocked_: RegListBase_Register,
}

impl RegisterFrameState_Register {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).free_ = Self::kAllocatableRegisters;
        (*this).blocked_ = Self::kEmptyRegList;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterFrameState_XMMRegister {
    pub values_: [*mut ValueNode; 16],
    pub free_: RegListBase_XMMRegister,
    pub blocked_: RegListBase_XMMRegister,
}

impl RegisterFrameState_XMMRegister {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).free_ = Self::kAllocatableRegisters;
        (*this).blocked_ = Self::kEmptyRegList;
    }
}

impl RegisterFrameState_Register {
    pub const kAllocatableRegisters: RegListBase_Register = AllocatableRegisters_Register::kRegisters;
}

impl RegisterFrameState_XMMRegister {
    pub const kAllocatableRegisters: RegListBase_XMMRegister = AllocatableRegisters_XMMRegister::kRegisters;
}

impl RegisterFrameState_Register {
    pub const kEmptyRegList: RegListBase_Register = RegListBase_Register { regs_: 0 };
}

impl RegisterFrameState_XMMRegister {
    pub const kEmptyRegList: RegListBase_XMMRegister = RegListBase_XMMRegister { regs_: 0 };
}

impl RegisterFrameState_Register {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> RegListBase_Register { Self::kEmptyRegList }
}

impl RegisterFrameState_XMMRegister {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> RegListBase_XMMRegister { Self::kEmptyRegList }
}

impl RegisterFrameState_Register {
    #[inline]
    pub unsafe fn free(this: *const Self) -> RegListBase_Register { (*this).free_ }
}

impl RegisterFrameState_XMMRegister {
    #[inline]
    pub unsafe fn free(this: *const Self) -> RegListBase_XMMRegister { (*this).free_ }
}

impl RegisterFrameState_Register {
    #[inline]
    pub unsafe fn unblocked_free(this: *const Self) -> RegListBase_Register {
        (*this).free_.op_sub_RegListBase_Register((*this).blocked_)
    }
}

impl RegisterFrameState_XMMRegister {
    #[inline]
    pub unsafe fn unblocked_free(this: *const Self) -> RegListBase_XMMRegister {
        (*this).free_.op_sub((*this).blocked_)
    }
}

impl RegisterFrameState_Register {
    #[inline]
    pub unsafe fn used(this: *const Self) -> RegListBase_Register { Self::kAllocatableRegisters.op_xor((*this).free_) }
}

impl RegisterFrameState_XMMRegister {
    #[inline]
    pub unsafe fn used(this: *const Self) -> RegListBase_XMMRegister {
        Self::kAllocatableRegisters.op_xor((*this).free_)
    }
}

impl RegisterFrameState_Register {
    #[inline]
    pub unsafe fn UnblockedFreeIsEmpty(this: *const Self) -> bool { Self::unblocked_free(this).is_empty() }
}

impl RegisterFrameState_XMMRegister {
    #[inline]
    pub unsafe fn UnblockedFreeIsEmpty(this: *const Self) -> bool { Self::unblocked_free(this).is_empty() }
}

impl RegisterFrameState_Register {
    #[inline]
    pub unsafe fn maglev_ForEachUsedRegister_Lambda_ref_Lambda_ref_const_86_9b156(
        this: *const Self,
        f: *mut StraightForwardRegisterAllocator_SpillRegisters_Lambda,
    ) {
        let range_1 = Self::used(this);
        let mut begin_1: RegListBase_Register_Iterator_ = range_1.begin();
        let end_1: RegListBase_Register_Iterator_ = range_1.end();
        while RegListBase_Register_Iterator_::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_Register_Iterator_::op_deref(&raw mut begin_1);
            StraightForwardRegisterAllocator_SpillRegisters_Lambda::call_Register(f, reg, Self::GetValue(this, reg));
            RegListBase_Register_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn ForEachUsedRegister_Lambda(
        this: *const Self,
        f: *mut StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1667,
    ) {
        let range_1 = Self::used(this);
        let mut begin_1: RegListBase_Register_Iterator_ = range_1.begin();
        let end_1: RegListBase_Register_Iterator_ = range_1.end();
        while RegListBase_Register_Iterator_::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_Register_Iterator_::op_deref(&raw mut begin_1);
            StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1667::call(f, reg, Self::GetValue(this, reg));
            RegListBase_Register_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachUsedRegister_Lambda_ref_Lambda_ref_const_86_6f6c9(
        this: *const Self,
        f: *mut StraightForwardRegisterAllocator_PrintLiveRegs_Lambda,
    ) {
        let range_1 = Self::used(this);
        let mut begin_1: RegListBase_Register_Iterator_ = range_1.begin();
        let end_1: RegListBase_Register_Iterator_ = range_1.end();
        while RegListBase_Register_Iterator_::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_Register_Iterator_::op_deref(&raw mut begin_1);
            StraightForwardRegisterAllocator_PrintLiveRegs_Lambda::call_Register(f, reg, Self::GetValue(this, reg));
            RegListBase_Register_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachUsedRegister_Lambda_ref_Lambda_ref_const_86_3c745(
        this: *const Self,
        f: *mut StraightForwardRegisterAllocator_AllocateNode_Lambda,
    ) {
        let range_1 = Self::used(this);
        let mut begin_1: RegListBase_Register_Iterator_ = range_1.begin();
        let end_1: RegListBase_Register_Iterator_ = range_1.end();
        while RegListBase_Register_Iterator_::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_Register_Iterator_::op_deref(&raw mut begin_1);
            StraightForwardRegisterAllocator_AllocateNode_Lambda::call_Register(f, reg, Self::GetValue(this, reg));
            RegListBase_Register_Iterator_::op_inc(&raw mut begin_1);
        }
    }
}

impl RegisterFrameState_XMMRegister {
    #[inline]
    pub unsafe fn maglev_ForEachUsedRegister_Lambda_ref_Lambda_ref_const_86_0c1f5(
        this: *const Self,
        f: *mut StraightForwardRegisterAllocator_SpillRegisters_Lambda,
    ) {
        let range_1 = Self::used(this);
        let mut begin_1: RegListBase_XMMRegister_Iterator_ = range_1.begin();
        let end_1: RegListBase_XMMRegister_Iterator_ = range_1.end();
        while RegListBase_XMMRegister_Iterator_::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_XMMRegister_Iterator_::op_deref(&raw mut begin_1);
            StraightForwardRegisterAllocator_SpillRegisters_Lambda::call_XMMRegister(f, reg, Self::GetValue(this, reg));
            RegListBase_XMMRegister_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachUsedRegister_Lambda_ref_Lambda_ref_const_86_b3ecc(
        this: *const Self,
        f: *mut StraightForwardRegisterAllocator_PrintLiveRegs_Lambda,
    ) {
        let range_1 = Self::used(this);
        let mut begin_1: RegListBase_XMMRegister_Iterator_ = range_1.begin();
        let end_1: RegListBase_XMMRegister_Iterator_ = range_1.end();
        while RegListBase_XMMRegister_Iterator_::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_XMMRegister_Iterator_::op_deref(&raw mut begin_1);
            StraightForwardRegisterAllocator_PrintLiveRegs_Lambda::call_XMMRegister(f, reg, Self::GetValue(this, reg));
            RegListBase_XMMRegister_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEachUsedRegister_Lambda_ref_Lambda_ref_const_86_cff81(
        this: *const Self,
        f: *mut StraightForwardRegisterAllocator_AllocateNode_Lambda,
    ) {
        let range_1 = Self::used(this);
        let mut begin_1: RegListBase_XMMRegister_Iterator_ = range_1.begin();
        let end_1: RegListBase_XMMRegister_Iterator_ = range_1.end();
        while RegListBase_XMMRegister_Iterator_::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_XMMRegister_Iterator_::op_deref(&raw mut begin_1);
            StraightForwardRegisterAllocator_AllocateNode_Lambda::call_XMMRegister(f, reg, Self::GetValue(this, reg));
            RegListBase_XMMRegister_Iterator_::op_inc(&raw mut begin_1);
        }
    }
}

impl RegisterFrameState_Register {
    #[inline]
    pub unsafe fn RemoveFromFree(this: *mut Self, reg: Register) {
        RegListBase_Register::clear(&raw mut (*this).free_, reg);
    }
}

impl RegisterFrameState_XMMRegister {
    #[inline]
    pub unsafe fn RemoveFromFree(this: *mut Self, reg: XMMRegister) {
        RegListBase_XMMRegister::clear(&raw mut (*this).free_, reg);
    }
}

impl RegisterFrameState_Register {
    #[inline]
    pub unsafe fn AddToFree(this: *mut Self, reg: Register) { RegListBase_Register::set(&raw mut (*this).free_, reg); }
}

impl RegisterFrameState_XMMRegister {
    #[inline]
    pub unsafe fn AddToFree(this: *mut Self, reg: XMMRegister) {
        RegListBase_XMMRegister::set(&raw mut (*this).free_, reg);
    }
}

impl RegisterFrameState_Register {
    #[inline]
    pub unsafe fn FreeRegistersUsedBy(this: *mut Self, node: *mut ValueNode) {
        let list = RegallocValueNodeInfo::ClearRegisters_Register(ValueNode::regalloc_info(node));
        RegListBase_Register::op_or_assign(&raw mut (*this).free_, list);
    }
}

impl RegisterFrameState_XMMRegister {
    #[inline]
    pub unsafe fn FreeRegistersUsedBy(this: *mut Self, node: *mut ValueNode) {
        let list = RegallocValueNodeInfo::ClearRegisters_XMMRegister(ValueNode::regalloc_info(node));
        RegListBase_XMMRegister::op_or_assign(&raw mut (*this).free_, list);
    }
}

impl RegisterFrameState_Register {
    #[inline]
    pub unsafe fn SetValue(this: *mut Self, reg: Register, node: *mut ValueNode) {
        *(&raw mut (*this).values_ as *mut *mut ValueNode).offset(reg.base.code() as isize) = node;
        Self::block(this, reg);
        RegallocValueNodeInfo::AddRegister(ValueNode::regalloc_info(node), reg);
    }
}

impl RegisterFrameState_XMMRegister {
    #[inline]
    pub unsafe fn SetValue(this: *mut Self, reg: XMMRegister, node: *mut ValueNode) {
        *(&raw mut (*this).values_ as *mut *mut ValueNode).offset(reg.base.code() as isize) = node;
        Self::block(this, reg);
        RegallocValueNodeInfo::AddRegister_XMMRegister(ValueNode::regalloc_info(node), reg);
    }
}

impl RegisterFrameState_Register {
    #[inline]
    pub unsafe fn SetValueWithoutBlocking(this: *mut Self, reg: Register, node: *mut ValueNode) {
        *(&raw mut (*this).values_ as *mut *mut ValueNode).offset(reg.base.code() as isize) = node;
        RegallocValueNodeInfo::AddRegister(ValueNode::regalloc_info(node), reg);
    }
}

impl RegisterFrameState_XMMRegister {
    #[inline]
    pub unsafe fn SetValueWithoutBlocking(this: *mut Self, reg: XMMRegister, node: *mut ValueNode) {
        *(&raw mut (*this).values_ as *mut *mut ValueNode).offset(reg.base.code() as isize) = node;
        RegallocValueNodeInfo::AddRegister_XMMRegister(ValueNode::regalloc_info(node), reg);
    }
}

impl RegisterFrameState_Register {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, reg: Register) -> *mut ValueNode {
        let node = *(&raw const (*this).values_ as *const *mut ValueNode).offset(reg.base.code() as isize);
        node
    }
}

impl RegisterFrameState_XMMRegister {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, reg: XMMRegister) -> *mut ValueNode {
        let node = *(&raw const (*this).values_ as *const *mut ValueNode).offset(reg.base.code() as isize);
        node
    }
}

impl RegisterFrameState_Register {
    #[inline]
    pub unsafe fn blocked(this: *const Self) -> RegListBase_Register { (*this).blocked_ }
}

impl RegisterFrameState_XMMRegister {
    #[inline]
    pub unsafe fn blocked(this: *const Self) -> RegListBase_XMMRegister { (*this).blocked_ }
}

impl RegisterFrameState_Register {
    #[inline]
    pub unsafe fn block(this: *mut Self, reg: Register) { RegListBase_Register::set(&raw mut (*this).blocked_, reg); }
}

impl RegisterFrameState_XMMRegister {
    #[inline]
    pub unsafe fn block(this: *mut Self, reg: XMMRegister) {
        RegListBase_XMMRegister::set(&raw mut (*this).blocked_, reg);
    }
}

impl RegisterFrameState_Register {
    #[inline]
    pub unsafe fn unblock(this: *mut Self, reg: Register) {
        RegListBase_Register::clear(&raw mut (*this).blocked_, reg);
    }
}

impl RegisterFrameState_XMMRegister {
    #[inline]
    pub unsafe fn unblock(this: *mut Self, reg: XMMRegister) {
        RegListBase_XMMRegister::clear(&raw mut (*this).blocked_, reg);
    }
}

impl RegisterFrameState_Register {
    #[inline]
    pub unsafe fn clear_blocked(this: *mut Self) { (*this).blocked_ = Self::kEmptyRegList; }
}

impl RegisterFrameState_XMMRegister {
    #[inline]
    pub unsafe fn clear_blocked(this: *mut Self) { (*this).blocked_ = Self::kEmptyRegList; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StraightForwardRegisterAllocator {
    pub general_registers_: RegisterFrameState_Register,
    pub double_registers_: RegisterFrameState_XMMRegister,
    pub untagged_: StraightForwardRegisterAllocator_SpillSlots,
    pub tagged_: StraightForwardRegisterAllocator_SpillSlots,
    pub compilation_info_: *mut MaglevCompilationInfo,
    pub printing_visitor_: unique_ptr_MaglevPrintingVisitor,
    pub graph_: *mut Graph,
    pub patches_: ZoneVector_BlockPatch,
    pub current_block_id_: i32,
    pub node_it_: *mut *mut Node,
    // The current node, whether a Node in the body or the ControlNode.
    pub current_node_: *mut NodeBase,
    pub regalloc_info_: *mut RegallocBlockInfo,
}

impl rt::Destroy for StraightForwardRegisterAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut StraightForwardRegisterAllocator) { StraightForwardRegisterAllocator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StraightForwardRegisterAllocator_SpillSlotInfo {
    pub slot_index: u32,
    pub freed_at_position: u32,
    pub double_slot: bool,
}

impl StraightForwardRegisterAllocator_SpillSlotInfo {
    #[inline]
    pub unsafe fn new(slot_index: u32, freed_at_position: u32, double_slot: bool) -> Self {
        Self { slot_index, freed_at_position, double_slot }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StraightForwardRegisterAllocator_SpillSlots {
    pub top: i32,
    // Sorted from earliest freed_at_position to latest freed_at_position.
    pub free_slots: vector_SpillSlotInfo,
}

impl StraightForwardRegisterAllocator_SpillSlots {
    #[inline]
    pub unsafe fn new() -> Self { Self { top: 0, free_slots: vector_SpillSlotInfo::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_SpillSlotInfo::dtor(&raw mut (*this).free_slots); }
}

impl StraightForwardRegisterAllocator {
    #[inline]
    pub unsafe fn UpdateUse(this: *mut Self, input: Input) {
        Self::UpdateUse_ValueNode_ptr(this, input.node(), input.location());
    }

    #[inline]
    pub unsafe fn SpillAndClearRegisters_Register(this: *mut Self, registers: *mut RegisterFrameState_Register) {
        Self::ClearRegisters_Register_1(this, registers);
    }

    #[inline]
    pub unsafe fn SpillAndClearRegisters_XMMRegister(this: *mut Self, registers: *mut RegisterFrameState_XMMRegister) {
        Self::ClearRegisters_XMMRegister_1(this, registers);
    }

    #[inline]
    pub unsafe fn GetRegisterFrameState_Register(this: *mut Self) -> *mut RegisterFrameState_Register {
        &raw mut (*this).general_registers_
    }

    #[inline]
    pub unsafe fn GetRegisterFrameState_XMMRegister(this: *mut Self) -> *mut RegisterFrameState_XMMRegister {
        &raw mut (*this).double_registers_
    }

    #[inline]
    pub unsafe fn graph_labeller(this: *const Self) -> *mut MaglevGraphLabeller {
        Graph::graph_labeller((*this).graph_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StraightForwardRegisterAllocator_BlockPatch {
    pub diff: isize,
    pub new_node: *mut Node,
}

// Copyright 2022 the V8 project authors. All rights reserved.
// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-basic-block.cc, src/maglev/maglev-basic-block.h

use std::ptr;
use crate::lib::algorithm::find_ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::src::base::pointer_with_payload::RegisterState;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBaseIterator};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::label::Label;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::copies::base::small_vector::INLINE_SIZE_2;
use crate::src::maglev::maglev_interpreter_frame_state::{
    LoopMergePointInterpreterFrameState, MergePointInterpreterFrameState, MergePointRegisterState,
};
use crate::src::maglev::maglev_ir::{
    BasicBlockRef, BranchControlNode, ControlNode, Jump, Node, NodeBase, Phi, Switch, UnconditionalControlNode,
    ValueNode, is_gap_move_node,
};
use crate::src::maglev::maglev_regalloc_data::{RegisterMerge, load_merge_state_value_node};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlock {
    pub type_: BasicBlockEnum,
    pub bits: u8,
    pub id: u32,
    pub nodes: ZoneVector<*mut Node>,
    pub control_node: *mut ControlNode,
    pub state: *mut MergePointInterpreterFrameState,
    /// For EDGE_SPLIT and kOther blocks.
    pub predecessor: *mut BasicBlock,
    pub label: Label,
}

impl BasicBlock {
    #[inline(always)]
    pub unsafe fn edge_split_block_register_state_value(&self) -> *mut *mut MergePointRegisterState {
        &raw const self.state as *mut *mut MergePointRegisterState
    }

    #[inline(always)]
    pub unsafe fn deferred(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_deferred_bits(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 0, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn is_start_block_of_switch_case_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_is_start_block_of_switch_case(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits, 1, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn is_dead_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_is_dead(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 2, 1, value as u8) }
}

pub type BasicBlockEnum = u8;
impl BasicBlock {
    pub const MERGE: BasicBlockEnum = 0;
    pub const EDGE_SPLIT: BasicBlockEnum = 1;
    pub const OTHER: BasicBlockEnum = 2;

    #[inline]
    pub unsafe fn new(state: *mut MergePointInterpreterFrameState, zone: *mut Zone) -> Self {
        Self {
            type_: if !state.is_null() { Self::MERGE } else { Self::OTHER },
            bits: 0,
            id: Self::INVALID_BLOCK_ID,
            nodes: ZoneVector::new(zone),
            control_node: ptr::null_mut(),
            state,
            predecessor: ptr::null_mut(),
            label: Label::new(),
        }
    }

    #[inline]
    pub unsafe fn first_id(this: *const Self) -> u32 {
        rt::dcheck!(!Self::is_dead(this));
        if Self::has_phi(this) {
            return NodeBase::id(ThreadedListBase::first(Self::phis(this)) as *const NodeBase);
        }
        Self::first_non_phi_id(this)
    }

    #[inline]
    pub unsafe fn first_non_phi_id(this: *const Self) -> u32 {
        for at_1 in rt::each(ZoneVector::begin(&raw const (*this).nodes), ZoneVector::end(&raw const (*this).nodes)) {
            let node = *at_1 as *const Node;
            if node.is_null() {
                continue;
            }
            if !NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(node as *const NodeBase) {
                return NodeBase::id(node as *const NodeBase);
            }
        }
        NodeBase::id(Self::control_node(this) as *const NodeBase)
    }

    #[inline]
    pub unsafe fn first_non_gap_move_id(this: *const Self) -> u32 {
        if Self::has_phi(this) {
            return NodeBase::id(ThreadedListBase::first(Self::phis(this)) as *const NodeBase);
        }
        for at_1 in rt::each(ZoneVector::begin(&raw const (*this).nodes), ZoneVector::end(&raw const (*this).nodes)) {
            let node = *at_1 as *const Node;
            if node.is_null() {
                continue;
            }
            if is_gap_move_node(NodeBase::opcode(node as *const NodeBase)) {
                continue;
            }
            if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(node as *const NodeBase) {
                continue;
            }
            return NodeBase::id(node as *const NodeBase);
        }
        NodeBase::id(Self::control_node(this) as *const NodeBase)
    }

    #[inline]
    // DCHECK(!is_dead());
    pub unsafe fn nodes(this: *mut Self) -> *mut ZoneVector<*mut Node> { &raw mut (*this).nodes }

    #[inline]
    pub unsafe fn control_node(this: *const Self) -> *mut ControlNode { (*this).control_node }

    #[inline]
    pub unsafe fn set_control_node(this: *mut Self, control_node: *mut ControlNode) {
        rt::dcheck!((*this).control_node.is_null());
        (*this).control_node = control_node;
    }

    #[inline]
    pub unsafe fn reset_control_node(this: *mut Self) -> *mut ControlNode {
        rt::dcheck!(!(*this).control_node.is_null());
        let control = (*this).control_node;
        (*this).control_node = ptr::null_mut();
        control
    }

    #[inline]
    pub unsafe fn has_phi(this: *const Self) -> bool {
        Self::has_state(this) && MergePointInterpreterFrameState::has_phi((*this).state)
    }

    #[inline]
    pub unsafe fn is_merge_block(this: *const Self) -> bool { (*this).type_ == Self::MERGE }

    #[inline]
    pub unsafe fn is_edge_split_block(this: *const Self) -> bool { (*this).type_ == Self::EDGE_SPLIT }

    #[inline]
    pub unsafe fn is_loop(this: *const Self) -> bool {
        Self::has_state(this) && MergePointInterpreterFrameState::is_loop(Self::state(this))
    }

    #[inline]
    // DCHECK_EQ(type_, EDGE_SPLIT);
    // DCHECK_NOT_NULL(edge_split_block_register_state);
    pub unsafe fn edge_split_block_register_state(this: *mut Self) -> *mut MergePointRegisterState {
        *(*this).edge_split_block_register_state_value()
    }

    #[inline]
    pub unsafe fn set_edge_split_block_register_state(this: *mut Self, register_state: *mut MergePointRegisterState) {
        rt::dcheck!((*this).type_ == Self::EDGE_SPLIT);
        *(*this).edge_split_block_register_state_value() = register_state;
    }

    #[inline]
    pub unsafe fn set_edge_split_block(this: *mut Self, predecessor: *mut Self) {
        rt::dcheck!((*this).type_ == Self::OTHER);
        // DCHECK(nodes.empty());
        // DCHECK(control_node()->Is<Jump>());
        (*this).type_ = Self::EDGE_SPLIT;
        (*this).predecessor = predecessor;
    }

    #[inline]
    // DCHECK(type_ == EDGE_SPLIT || type_ == kOther);
    pub unsafe fn predecessor(this: *const Self) -> *mut Self { (*this).predecessor }

    #[inline]
    pub unsafe fn set_predecessor(this: *mut Self, predecessor: *mut Self) {
        rt::dcheck!((*this).type_ == Self::EDGE_SPLIT || (*this).type_ == Self::OTHER);
        rt::dcheck!((*(*this).edge_split_block_register_state_value()).is_null());
        (*this).predecessor = predecessor;
    }

    #[inline]
    pub unsafe fn set_start_block_of_switch_case(this: *mut Self, value: bool) {
        (*this).set_is_start_block_of_switch_case(value);
    }

    #[inline]
    pub unsafe fn is_dead(this: *const Self) -> bool { (*this).is_dead_bit() }

    #[inline]
    pub unsafe fn mark_dead(this: *mut Self) {
        (*this).set_is_dead(true);
        if Self::has_state(this) {
            if MergePointInterpreterFrameState::is_loop((*this).state) {
                LoopMergePointInterpreterFrameState::clear_backedge_known_node_aspects(
                    MergePointInterpreterFrameState::as_loop_header((*this).state),
                );
            }
            MergePointInterpreterFrameState::clear_known_node_aspects((*this).state);
        }
    }

    #[inline]
    // DCHECK(has_phi());
    pub unsafe fn phis(this: *const Self) -> *mut ThreadedListBase<Phi> {
        MergePointInterpreterFrameState::phis((*this).state)
    }

    #[inline]
    pub unsafe fn add_phi(this: *const Self, phi: *mut Phi) {
        rt::dcheck!(Self::has_state(this));
        ThreadedListBase::add(MergePointInterpreterFrameState::phis((*this).state), phi);
    }

    #[inline]
    pub unsafe fn predecessor_count(this: *const Self) -> i32 {
        if (*this).type_ == Self::EDGE_SPLIT || (*this).type_ == Self::OTHER {
            1
        } else {
            MergePointInterpreterFrameState::predecessor_count(Self::state(this)) as i32
        }
    }

    #[inline]
    pub unsafe fn is_unreachable(this: *const Self) -> bool {
        if Self::has_state(this) {
            return MergePointInterpreterFrameState::is_unreachable(Self::state(this));
        }
        (*this).predecessor.is_null() && (*this).id != 0
    }

    #[inline]
    // DCHECK(has_state());
    pub unsafe fn predecessor_at(this: *const Self, i: i32) -> *mut Self {
        MergePointInterpreterFrameState::predecessor_at((*this).state, i)
    }

    /// Only loop headers of non-resumable loops are guaranteed to have a forward
    /// edge; a resumable loop can be entered through its resume edges alone.
    #[inline]
    // DCHECK(is_loop());
    // DCHECK_EQ(predecessor_count(), 2);
    pub unsafe fn forward_predecessor(this: *const Self) -> *mut Self { Self::predecessor_at(this, 0) }

    #[inline]
    // DCHECK(is_loop());
    pub unsafe fn backedge_predecessor(this: *const Self) -> *mut Self {
        Self::predecessor_at(this, Self::predecessor_count(this).wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn get_predecessor_index(this: *const Self, pred: *mut Self) -> i32 {
        rt::dcheck!(Self::has_state(this));
        for i in 0..Self::predecessor_count(this) {
            if Self::predecessor_at(this, i) == pred {
                return i;
            }
        }
        -1
    }

    #[inline]
    pub unsafe fn predecessor_id(this: *const Self) -> i32 {
        UnconditionalControlNode::predecessor_id(NodeBase::cast_mut::<UnconditionalControlNode>(
            Self::control_node(this) as *mut NodeBase,
        ))
    }

    #[inline]
    pub unsafe fn set_predecessor_id(this: *mut Self, id: i32) {
        UnconditionalControlNode::set_predecessor_id(
            NodeBase::cast_mut::<UnconditionalControlNode>(Self::control_node(this) as *mut NodeBase),
            id,
        );
    }

    #[inline]
    pub unsafe fn for_each_predecessor(this: *const Self, functor: impl Fn(*mut Self) + Copy) {
        if (*this).type_ == Self::EDGE_SPLIT || (*this).type_ == Self::OTHER {
            let predecessor_block = Self::predecessor(this);
            if !predecessor_block.is_null() {
                functor(predecessor_block);
            }
        } else {
            let mut i: i32 = 0;
            while i < Self::predecessor_count(this) {
                functor(Self::predecessor_at(this, i));
                i += 1;
            }
        }
    }

    #[inline]
    pub unsafe fn for_each_successor_following(control: *mut ControlNode, functor: impl Fn(*mut Self) + Copy) {
        let unconditional_control = NodeBase::try_cast_mut_unconditional_control_node(control as *mut NodeBase);
        if !unconditional_control.is_null() {
            functor(UnconditionalControlNode::target(unconditional_control));
        } else {
            let branch = NodeBase::try_cast_mut_branch_control_node(control as *mut NodeBase);
            if !branch.is_null() {
                functor(BranchControlNode::if_true(branch));
                functor(BranchControlNode::if_false(branch));
            } else {
                let switch_node =
                    NodeBase::try_cast_mut::<Switch, { NodeBase::OPCODE_OF_SWITCH as u16 }>(control as *mut NodeBase);
                if !switch_node.is_null() {
                    let mut i: i32 = 0;
                    while i < Switch::size(switch_node) {
                        functor(BasicBlockRef::block_ptr(Switch::targets(switch_node).offset(i as isize)));
                        i += 1;
                    }
                    if Switch::has_fallthrough(switch_node) {
                        functor(Switch::fallthrough(switch_node));
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn for_each_successor(this: *const Self, functor: impl Fn(*mut Self) + Copy) {
        let control = Self::control_node(this);
        Self::for_each_successor_following(control, functor);
    }

    /// Invokes `f` on every NodeBase in the block: each phi (if any), then each
    /// (non-null) node, then the control node. Avoids repeating the
    /// phi/node/control walk at call sites. The block must not be dead.
    #[inline]
    pub unsafe fn for_each_node_and_control(this: *mut Self, f: impl Fn(*mut NodeBase) + Copy) {
        if Self::has_phi(this) {
            let range = Self::phis(this);
            let mut begin = ThreadedListBase::begin_mut(range);
            let end = ThreadedListBase::end_mut(range);
            while !begin.eq(end) {
                let phi = *ThreadedListBaseIterator::deref(&raw mut begin);
                f(&raw mut (*phi).base.base);
                ThreadedListBaseIterator::inc(&raw mut begin);
            }
        }
        let range = Self::nodes(this);
        for node in rt::values(ZoneVector::begin_mut(range), ZoneVector::end_mut(range)) {
            if !node.is_null() {
                f(node as *mut NodeBase);
            }
        }
        // DCHECK_NOT_NULL(control_node());
        f(Self::control_node(this) as *mut NodeBase);
    }

    #[inline]
    pub unsafe fn label(this: *mut Self) -> *mut Label {
        // If this fails, jump threading is missing for the node. See
        // MaglevCodeGeneratingNodeProcessor::PatchJumps.
        rt::dcheck!(this == Self::compute_real_jump_target(this));
        &raw mut (*this).label
    }

    #[inline]
    // DCHECK(has_state());
    pub unsafe fn state(this: *const Self) -> *mut MergePointInterpreterFrameState { (*this).state }

    #[inline]
    pub unsafe fn has_state(this: *const Self) -> bool { (*this).type_ == Self::MERGE && !(*this).state.is_null() }

    #[inline]
    pub unsafe fn is_exception_handler_block(this: *const Self) -> bool {
        Self::has_state(this) && MergePointInterpreterFrameState::is_exception_handler((*this).state)
    }

    /// If the basic block is an empty (unnecessary) block containing only an
    /// unconditional jump to the successor block, return the successor block.
    #[inline]
    pub unsafe fn compute_real_jump_target(this: *mut Self) -> *mut Self {
        let mut current = this;
        loop {
            if !ZoneVector::empty(&raw const (*current).nodes)
                || Self::is_loop(current)
                || Self::is_exception_handler_block(current)
                || Self::has_phis_or_register_merges(current)
            {
                break;
            }
            let control = NodeBase::try_cast_mut::<Jump, { NodeBase::OPCODE_OF_JUMP as u16 }>(Self::control_node(
                current,
            )
                as *mut NodeBase);
            if control.is_null() {
                break;
            }
            let next = UnconditionalControlNode::target(&raw const (*control).base.base.base.base);
            if Self::has_phis_or_register_merges(next) {
                break;
            }
            current = next;
        }
        current
    }

    #[inline]
    pub unsafe fn remove_predecessor_following(this: *mut Self, control: *mut ControlNode) {
        Self::for_each_successor_following(control, move |succ: *mut Self| {
            if !Self::has_state(succ) {
                Self::set_predecessor(succ, ptr::null_mut());
                return;
            }
            if Self::is_loop(succ) && Self::backedge_predecessor(succ) == this {
                MergePointInterpreterFrameState::turn_loop_into_regular_block(Self::state(succ));
                return;
            }
            let mut i = Self::predecessor_count(succ).wrapping_sub(1);
            while i >= 0 {
                if Self::predecessor_at(succ, i) == this {
                    MergePointInterpreterFrameState::remove_predecessor_at(Self::state(succ), i);
                }
                i -= 1;
            }
        });
    }

    #[inline]
    pub unsafe fn is_deferred(this: *const Self) -> bool { (*this).deferred() }

    #[inline]
    pub unsafe fn set_deferred(this: *mut Self, deferred: bool) { (*this).set_deferred_bits(deferred); }

    pub const INVALID_BLOCK_ID: u32 = 0xffffffff;

    #[inline]
    pub unsafe fn set_id(this: *mut Self, id: u32) {
        rt::dcheck!(!Self::has_id(this));
        (*this).id = id;
    }

    #[inline]
    pub unsafe fn has_id(this: *const Self) -> bool { (*this).id != Self::INVALID_BLOCK_ID }

    #[inline]
    // DCHECK(has_id());
    pub unsafe fn id(this: *const Self) -> u32 { (*this).id }

    #[inline]
    pub unsafe fn has_phis_or_register_merges(this: *const Self) -> bool {
        if !Self::has_state(this) {
            return false;
        }
        if Self::has_phi(this) {
            return true;
        }
        let mut has_register_merge = false;
        if !MergePointInterpreterFrameState::has_register_state(Self::state(this)) {
            // This can happen when the graph has disconnected blocks; bail out and
            // don't jump thread them.
            return true;
        }
        MergePointRegisterState::for_each_general_register_closure(
            MergePointInterpreterFrameState::register_state(Self::state(this)),
            {
                let has_register_merge = &raw mut has_register_merge;
                move |reg: Register, state: RegisterState| {
                    let mut node = ptr::null_mut::<ValueNode>();
                    let mut merge = ptr::null_mut::<RegisterMerge>();
                    if load_merge_state_value_node(state, &raw mut node, &raw mut merge) {
                        *has_register_merge = true;
                    }
                }
            },
        );
        MergePointRegisterState::for_each_double_register_closure(
            MergePointInterpreterFrameState::register_state(Self::state(this)),
            {
                let has_register_merge = &raw mut has_register_merge;
                move |reg: XMMRegister, state: RegisterState| {
                    let mut node = ptr::null_mut::<ValueNode>();
                    let mut merge = ptr::null_mut::<RegisterMerge>();
                    if load_merge_state_value_node(state, &raw mut node, &raw mut merge) {
                        *has_register_merge = true;
                    }
                }
            },
        );
        has_register_merge
    }

    #[inline]
    pub unsafe fn successors(ret: *mut SmallVector<*mut Self, 2>, this: *const Self) {
        let control = Self::control_node(this);
        let unconditional_control = NodeBase::try_cast_mut_unconditional_control_node(control as *mut NodeBase);
        if !unconditional_control.is_null() {
            SmallVector::construct_with_init::<{ INLINE_SIZE_2 }>(
                ret,
                initializer_list::of(&[UnconditionalControlNode::target(unconditional_control)]),
                rt::zeroed!(allocator<*mut Self>),
            );
        } else {
            let branch = NodeBase::try_cast_mut_branch_control_node(control as *mut NodeBase);
            if !branch.is_null() {
                SmallVector::construct_with_init::<{ INLINE_SIZE_2 }>(
                    ret,
                    initializer_list::of(&[BranchControlNode::if_true(branch), BranchControlNode::if_false(branch)]),
                    rt::zeroed!(allocator<*mut Self>),
                );
            } else {
                let switch_node =
                    NodeBase::try_cast_mut::<Switch, { NodeBase::OPCODE_OF_SWITCH as u16 }>(control as *mut NodeBase);
                if !switch_node.is_null() {
                    SmallVector::construct::<{ INLINE_SIZE_2 }>(ret);
                    let _succs = rt::guard(ret);
                    let mut i: i32 = 0;
                    while i < Switch::size(switch_node) {
                        SmallVector::push_back(
                            ret,
                            BasicBlockRef::block_ptr(Switch::targets(switch_node).offset(i as isize)),
                        );
                        i += 1;
                    }
                    if Switch::has_fallthrough(switch_node) {
                        SmallVector::push_back(ret, Switch::fallthrough(switch_node));
                    }
                    core::mem::forget(_succs);
                } else {
                    *ret = rt::zeroed!(SmallVector<*mut Self, 2>);
                    SmallVector::construct::<{ INLINE_SIZE_2 }>(ret);
                }
            }
        }
    }

    /// Moves all nodes after |node| to the resulting ZoneVector, while keeping all
    /// nodes before |node| (inclusive) in the basic block.
    pub unsafe fn split(ret: *mut ZoneVector<*mut Node>, this: *mut Self, node: *mut Node, zone: *mut Zone) {
        let mut split: usize = 0;
        while split < ZoneVector::size(&raw const (*this).nodes) {
            if *ZoneVector::index_mut(&raw mut (*this).nodes, split) == node {
                break;
            }
            split += 1;
        }
        // DCHECK_NE(split, nodes.size());
        *ret = ZoneVector::with_size_usize_zone(ZoneVector::size(&raw const (*this).nodes).wrapping_sub(split), zone);
        let mut i: usize = 0;
        while i < ZoneVector::size(ret) {
            *ZoneVector::index_mut(ret, i) = *ZoneVector::index_mut(&raw mut (*this).nodes, i.wrapping_add(split));
            i += 1;
        }
        ZoneVector::<*mut Node>::resize_usize(&raw mut (*this).nodes, split);
    }

    /// Truncates the basic block to end just before |node|, dropping |node| and
    /// all subsequent nodes.
    pub unsafe fn truncate_at(this: *mut Self, node: *mut Node) {
        let it = find_ptr(
            ZoneVector::begin_mut(&raw mut (*this).nodes),
            ZoneVector::end_mut(&raw mut (*this).nodes),
            &raw const node,
        );
        // DCHECK_NE(it, nodes.end());
        let mut cur = it;
        while cur != ZoneVector::end_mut(&raw mut (*this).nodes) {
            if !(*cur).is_null() {
                NodeBase::set_owner(*cur as *mut NodeBase, ptr::null_mut());
            }
            cur = cur.add(1);
        }
        ZoneVector::<*mut Node>::resize_usize(
            &raw mut (*this).nodes,
            rt::ptr_diff(it, ZoneVector::begin_mut(&raw mut (*this).nodes)) as usize,
        );
    }

    pub unsafe fn overwrite_control_with_abort(this: *mut Self, reason: AbortReason) {
        let control = Self::reset_control_node(this);
        Self::remove_predecessor_following(this, control);
        NodeBase::clear_inputs(control as *mut NodeBase);
        NodeBase::overwrite_with_with_reason(control as *mut NodeBase, reason);
        Self::set_deferred(this, true);
        Self::set_control_node(this, control);
    }
}

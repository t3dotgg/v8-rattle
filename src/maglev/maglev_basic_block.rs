// Copyright 2022 the V8 project authors. All rights reserved.
// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-basic-block.cc, src/maglev/maglev-basic-block.h

use crate::lib::algorithm::find;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::src::base::pointer_with_payload::RegisterState;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::threaded_list::ThreadedListBase;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::label::Label;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::copies::base::small_vector::INLINE_SIZE_2;
use crate::src::maglev::maglev_interpreter_frame_state::{MergePointInterpreterFrameState, MergePointRegisterState};
use crate::src::maglev::maglev_ir::{
    ControlNode, Jump, Node, NodeBase, Phi, Switch, UnconditionalControlNode, ValueNode, is_gap_move_node,
};
use crate::src::maglev::maglev_regalloc_data::{RegisterMerge, load_merge_state_value_node};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlock {
    pub type_: BasicBlockEnum,
    pub bits: u8,
    pub id: u32,
    pub nodes: ZoneVector<Ptr<Node>>,
    pub control_node: Ptr<ControlNode>,
    pub state: Ptr<MergePointInterpreterFrameState>,
    /// For EDGE_SPLIT and kOther blocks.
    pub predecessor: Ptr<BasicBlock>,
    pub label: Label,
}

impl BasicBlock {
    #[inline(always)]
    pub unsafe fn edge_split_block_register_state_value(&self) -> Ptr<Ptr<MergePointRegisterState>> {
        Ptr::new(&raw const self.state as *mut Ptr<MergePointRegisterState>)
    }

    #[inline(always)]
    pub unsafe fn deferred(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_deferred_bits(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 0, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn is_start_block_of_switch_case_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_is_start_block_of_switch_case(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 1, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn is_dead_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_is_dead(&self, value: bool) { rt::bits_set((&raw const self.bits).cast_mut(), 2, 1, value as u8) }
}

pub type BasicBlockEnum = u8;
impl BasicBlock {
    pub const MERGE: BasicBlockEnum = 0;
    pub const EDGE_SPLIT: BasicBlockEnum = 1;
    pub const OTHER: BasicBlockEnum = 2;

    #[inline]
    pub unsafe fn new(state: Ptr<MergePointInterpreterFrameState>, zone: Ptr<Zone>) -> Self {
        Self {
            type_: if !state.is_null() { Self::MERGE } else { Self::OTHER },
            bits: 0,
            id: Self::INVALID_BLOCK_ID,
            nodes: ZoneVector::new(zone),
            control_node: Ptr::null(),
            state,
            predecessor: Ptr::null(),
            label: Label::new(),
        }
    }

    #[inline]
    pub unsafe fn first_id(&self) -> u32 {
        rt::dcheck!(!self.is_dead());
        if self.has_phi() {
            return self.phis().first().id();
        }
        self.first_non_phi_id()
    }

    #[inline]
    pub unsafe fn first_non_phi_id(&self) -> u32 {
        for at_1 in rt::each(self.nodes.begin(), self.nodes.end()) {
            let node = *at_1;
            if node.is_null() {
                continue;
            }
            if !node.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
                return node.id();
            }
        }
        self.control_node().id()
    }

    #[inline]
    pub unsafe fn first_non_gap_move_id(&self) -> u32 {
        if self.has_phi() {
            return self.phis().first().id();
        }
        for at_1 in rt::each(self.nodes.begin(), self.nodes.end()) {
            let node = *at_1;
            if node.is_null() {
                continue;
            }
            if is_gap_move_node(node.opcode()) {
                continue;
            }
            if node.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
                continue;
            }
            return node.id();
        }
        self.control_node().id()
    }

    #[inline]
    // DCHECK(!is_dead());
    pub unsafe fn nodes(&self) -> Ptr<ZoneVector<Ptr<Node>>> { self.nodes.p() }

    #[inline]
    pub unsafe fn control_node(&self) -> Ptr<ControlNode> { self.control_node }

    #[inline]
    pub unsafe fn set_control_node(&self, control_node: Ptr<ControlNode>) {
        rt::dcheck!(self.control_node.is_null());
        self.m().control_node = control_node;
    }

    #[inline]
    pub unsafe fn reset_control_node(&self) -> Ptr<ControlNode> {
        rt::dcheck!(!self.control_node.is_null());
        let control = self.control_node;
        self.m().control_node = Ptr::null();
        control
    }

    #[inline]
    pub unsafe fn has_phi(&self) -> bool { self.has_state() && self.state.has_phi() }

    #[inline]
    pub unsafe fn is_merge_block(&self) -> bool { self.type_ == Self::MERGE }

    #[inline]
    pub unsafe fn is_edge_split_block(&self) -> bool { self.type_ == Self::EDGE_SPLIT }

    #[inline]
    pub unsafe fn is_loop(&self) -> bool { self.has_state() && self.state().is_loop() }

    #[inline]
    // DCHECK_EQ(type_, EDGE_SPLIT);
    // DCHECK_NOT_NULL(edge_split_block_register_state);
    pub unsafe fn edge_split_block_register_state(&self) -> Ptr<MergePointRegisterState> {
        *self.edge_split_block_register_state_value()
    }

    #[inline]
    pub unsafe fn set_edge_split_block_register_state(&self, register_state: Ptr<MergePointRegisterState>) {
        rt::dcheck!(self.type_ == Self::EDGE_SPLIT);
        *self.edge_split_block_register_state_value().m() = register_state;
    }

    #[inline]
    pub unsafe fn set_edge_split_block(&self, predecessor: Ptr<Self>) {
        rt::dcheck!(self.type_ == Self::OTHER);
        // DCHECK(nodes.empty());
        // DCHECK(control_node()->Is<Jump>());
        self.m().type_ = Self::EDGE_SPLIT;
        self.m().predecessor = predecessor;
    }

    #[inline]
    // DCHECK(type_ == EDGE_SPLIT || type_ == kOther);
    pub unsafe fn predecessor(&self) -> Ptr<Self> { self.predecessor }

    #[inline]
    pub unsafe fn set_predecessor(&self, predecessor: Ptr<Self>) {
        rt::dcheck!(self.type_ == Self::EDGE_SPLIT || self.type_ == Self::OTHER);
        rt::dcheck!((*self.edge_split_block_register_state_value()).is_null());
        self.m().predecessor = predecessor;
    }

    #[inline]
    pub unsafe fn set_start_block_of_switch_case(&self, value: bool) { self.set_is_start_block_of_switch_case(value); }

    #[inline]
    pub unsafe fn is_dead(&self) -> bool { self.is_dead_bit() }

    #[inline]
    pub unsafe fn mark_dead(&self) {
        self.set_is_dead(true);
        if self.has_state() {
            if self.state.is_loop() {
                self.state.as_loop_header().clear_backedge_known_node_aspects();
            }
            self.state.clear_known_node_aspects();
        }
    }

    #[inline]
    // DCHECK(has_phi());
    pub unsafe fn phis(&self) -> Ptr<ThreadedListBase<Phi>> { self.state.phis() }

    #[inline]
    pub unsafe fn add_phi(&self, phi: Ptr<Phi>) {
        rt::dcheck!(self.has_state());
        (*self.state.phis()).add(phi);
    }

    #[inline]
    pub unsafe fn predecessor_count(&self) -> i32 {
        if self.type_ == Self::EDGE_SPLIT || self.type_ == Self::OTHER {
            1
        } else {
            self.state().predecessor_count() as i32
        }
    }

    #[inline]
    pub unsafe fn is_unreachable(&self) -> bool {
        if self.has_state() {
            return self.state().is_unreachable();
        }
        self.predecessor.is_null() && self.id != 0
    }

    #[inline]
    // DCHECK(has_state());
    pub unsafe fn predecessor_at(&self, i: i32) -> Ptr<Self> { self.state.predecessor_at(i) }

    /// Only loop headers of non-resumable loops are guaranteed to have a forward
    /// edge; a resumable loop can be entered through its resume edges alone.
    #[inline]
    // DCHECK(is_loop());
    // DCHECK_EQ(predecessor_count(), 2);
    pub unsafe fn forward_predecessor(&self) -> Ptr<Self> { self.predecessor_at(0) }

    #[inline]
    // DCHECK(is_loop());
    pub unsafe fn backedge_predecessor(&self) -> Ptr<Self> {
        self.predecessor_at(self.predecessor_count().wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn get_predecessor_index(&self, pred: Ptr<Self>) -> i32 {
        rt::dcheck!(self.has_state());
        for i in 0..self.predecessor_count() {
            if self.predecessor_at(i) == pred {
                return i;
            }
        }
        -1
    }

    #[inline]
    pub unsafe fn predecessor_id(&self) -> i32 {
        (*self.control_node()).cast_mut::<UnconditionalControlNode>().predecessor_id()
    }

    #[inline]
    pub unsafe fn set_predecessor_id(&self, id: i32) {
        (*self.control_node()).cast_mut::<UnconditionalControlNode>().set_predecessor_id(id);
    }

    #[inline]
    pub unsafe fn for_each_predecessor(&self, functor: impl Fn(Ptr<Self>) + Copy) {
        if self.type_ == Self::EDGE_SPLIT || self.type_ == Self::OTHER {
            let predecessor_block = self.predecessor();
            if !predecessor_block.is_null() {
                functor(predecessor_block);
            }
        } else {
            let mut i: i32 = 0;
            while i < self.predecessor_count() {
                functor(self.predecessor_at(i));
                i += 1;
            }
        }
    }

    #[inline]
    pub unsafe fn for_each_successor_following(control: Ptr<ControlNode>, functor: impl Fn(Ptr<Self>) + Copy) {
        let unconditional_control = control.try_cast_mut_unconditional_control_node();
        if !unconditional_control.is_null() {
            functor(unconditional_control.target());
        } else {
            let branch = control.try_cast_mut_branch_control_node();
            if !branch.is_null() {
                functor(branch.if_true());
                functor(branch.if_false());
            } else {
                let switch_node = control.try_cast_mut::<Switch, { NodeBase::OPCODE_OF_SWITCH as u16 }>();
                if !switch_node.is_null() {
                    let mut i: i32 = 0;
                    while i < switch_node.size() {
                        functor(switch_node.targets().offset(i as isize).block_ptr());
                        i += 1;
                    }
                    if switch_node.has_fallthrough() {
                        functor(switch_node.fallthrough());
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn for_each_successor(&self, functor: impl Fn(Ptr<Self>) + Copy) {
        let control = self.control_node();
        Self::for_each_successor_following(control, functor);
    }

    /// Invokes `f` on every NodeBase in the block: each phi (if any), then each
    /// (non-null) node, then the control node. Avoids repeating the
    /// phi/node/control walk at call sites. The block must not be dead.
    #[inline]
    pub unsafe fn for_each_node_and_control(&self, f: impl Fn(Ptr<NodeBase>) + Copy) {
        if self.has_phi() {
            let range = self.phis();
            let begin = range.begin_mut();
            let end = range.end_mut();
            while !begin.eq(end) {
                let phi = *begin.deref();
                f(phi.base.base.p());
                begin.inc();
            }
        }
        let range = self.nodes();
        for node in rt::values(range.begin_mut(), range.end_mut()) {
            if !node.is_null() {
                f(node.cast());
            }
        }
        // DCHECK_NOT_NULL(control_node());
        f(self.control_node().cast());
    }

    #[inline]
    pub unsafe fn label(&self) -> Ptr<Label> {
        // If this fails, jump threading is missing for the node. See
        // MaglevCodeGeneratingNodeProcessor::patch_jumps.
        rt::dcheck!(self.p() == self.compute_real_jump_target());
        self.label.p()
    }

    #[inline]
    // DCHECK(has_state());
    pub unsafe fn state(&self) -> Ptr<MergePointInterpreterFrameState> { self.state }

    #[inline]
    pub unsafe fn has_state(&self) -> bool { self.type_ == Self::MERGE && !self.state.is_null() }

    #[inline]
    pub unsafe fn is_exception_handler_block(&self) -> bool { self.has_state() && self.state.is_exception_handler() }

    /// If the basic block is an empty (unnecessary) block containing only an
    /// unconditional jump to the successor block, return the successor block.
    #[inline]
    pub unsafe fn compute_real_jump_target(&self) -> Ptr<Self> {
        let mut current = self.p();
        loop {
            if !current.nodes.empty()
                || current.is_loop()
                || current.is_exception_handler_block()
                || current.has_phis_or_register_merges()
            {
                break;
            }
            let control = current.control_node().try_cast_mut::<Jump, { NodeBase::OPCODE_OF_JUMP as u16 }>();
            if control.is_null() {
                break;
            }
            let next = control.target();
            if next.has_phis_or_register_merges() {
                break;
            }
            current = next;
        }
        current
    }

    #[inline]
    pub unsafe fn remove_predecessor_following(&self, control: Ptr<ControlNode>) {
        Self::for_each_successor_following(control, move |succ: Ptr<Self>| {
            if !succ.has_state() {
                succ.set_predecessor(Ptr::null());
                return;
            }
            if succ.is_loop() && succ.backedge_predecessor() == self.p() {
                succ.state().turn_loop_into_regular_block();
                return;
            }
            let mut i = succ.predecessor_count().wrapping_sub(1);
            while i >= 0 {
                if succ.predecessor_at(i) == self.p() {
                    succ.state().remove_predecessor_at(i);
                }
                i -= 1;
            }
        });
    }

    #[inline]
    pub unsafe fn is_deferred(&self) -> bool { self.deferred() }

    #[inline]
    pub unsafe fn set_deferred(&self, deferred: bool) { self.set_deferred_bits(deferred); }

    pub const INVALID_BLOCK_ID: u32 = 0xffffffff;

    #[inline]
    pub unsafe fn set_id(&self, id: u32) {
        rt::dcheck!(!self.has_id());
        self.m().id = id;
    }

    #[inline]
    pub unsafe fn has_id(&self) -> bool { self.id != Self::INVALID_BLOCK_ID }

    #[inline]
    // DCHECK(has_id());
    pub unsafe fn id(&self) -> u32 { self.id }

    #[inline]
    pub unsafe fn has_phis_or_register_merges(&self) -> bool {
        if !self.has_state() {
            return false;
        }
        if self.has_phi() {
            return true;
        }
        let mut has_register_merge = false;
        if !self.state().has_register_state() {
            // This can happen when the graph has disconnected blocks; bail out and
            // don't jump thread them.
            return true;
        }
        self.state().register_state().for_each_general_register_closure({
            let has_register_merge = has_register_merge.p();
            move |reg: Register, state: RegisterState| {
                let mut node = Ptr::<ValueNode>::null();
                let mut merge = Ptr::<RegisterMerge>::null();
                if load_merge_state_value_node(state, node.p(), merge.p()) {
                    *has_register_merge.m() = true;
                }
            }
        });
        self.state().register_state().for_each_double_register_closure({
            let has_register_merge = has_register_merge.p();
            move |reg: XMMRegister, state: RegisterState| {
                let mut node = Ptr::<ValueNode>::null();
                let mut merge = Ptr::<RegisterMerge>::null();
                if load_merge_state_value_node(state, node.p(), merge.p()) {
                    *has_register_merge.m() = true;
                }
            }
        });
        has_register_merge
    }

    #[inline]
    pub unsafe fn successors(&self, ret: Ptr<SmallVector<Ptr<Self>, 2>>) {
        let control = self.control_node();
        let unconditional_control = control.try_cast_mut_unconditional_control_node();
        if !unconditional_control.is_null() {
            ret.construct_with_init::<{ INLINE_SIZE_2 }>(
                initializer_list::of(&[unconditional_control.target()]),
                rt::zeroed!(allocator<Ptr<Self>>),
            );
        } else {
            let branch = control.try_cast_mut_branch_control_node();
            if !branch.is_null() {
                ret.construct_with_init::<{ INLINE_SIZE_2 }>(
                    initializer_list::of(&[branch.if_true(), branch.if_false()]),
                    rt::zeroed!(allocator<Ptr<Self>>),
                );
            } else {
                let switch_node = control.try_cast_mut::<Switch, { NodeBase::OPCODE_OF_SWITCH as u16 }>();
                if !switch_node.is_null() {
                    ret.construct();
                    let _succs = rt::guard(ret);
                    let mut i: i32 = 0;
                    while i < switch_node.size() {
                        ret.push_back(switch_node.targets().offset(i as isize).block_ptr());
                        i += 1;
                    }
                    if switch_node.has_fallthrough() {
                        ret.push_back(switch_node.fallthrough());
                    }
                    core::mem::forget(_succs);
                } else {
                    *ret.m() = rt::zeroed!(SmallVector<Ptr<Self>, 2>);
                    ret.construct();
                }
            }
        }
    }

    /// Moves all nodes after |node| to the resulting ZoneVector, while keeping all
    /// nodes before |node| (inclusive) in the basic block.
    pub unsafe fn split(&self, ret: Ptr<ZoneVector<Ptr<Node>>>, node: Ptr<Node>, zone: Ptr<Zone>) {
        let mut split: usize = 0;
        while split < self.nodes.size() {
            if *self.nodes.index_mut(split) == node {
                break;
            }
            split += 1;
        }
        // DCHECK_NE(split, nodes.size());
        *ret.m() = ZoneVector::with_size_usize_zone(self.nodes.size().wrapping_sub(split), zone);
        let mut i: usize = 0;
        while i < ret.size() {
            *ret.index_mut(i).m() = *self.nodes.index_mut(i.wrapping_add(split));
            i += 1;
        }
        self.nodes.resize_usize(split);
    }

    /// Truncates the basic block to end just before |node|, dropping |node| and
    /// all subsequent nodes.
    pub unsafe fn truncate_at(&self, node: Ptr<Node>) {
        let it = find::<_, _, *mut Node>(self.nodes.begin_mut(), self.nodes.end_mut(), node.p());
        // DCHECK_NE(it, nodes.end());
        let mut cur = it;
        while cur != self.nodes.end_mut() {
            if !(*cur).is_null() {
                (*cur).set_owner(Ptr::null());
            }
            cur = cur.add(1);
        }
        self.nodes.resize_usize(rt::ptr_diff(it, self.nodes.begin_mut()) as usize);
    }

    pub unsafe fn overwrite_control_with_abort(&self, reason: AbortReason) {
        let control = self.reset_control_node();
        self.remove_predecessor_following(control);
        control.clear_inputs();
        control.overwrite_with_with_reason(reason);
        self.set_deferred(true);
        self.set_control_node(control);
    }
}

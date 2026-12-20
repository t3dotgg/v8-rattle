// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/schedule.cc, src/compiler/schedule.h

use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::base::logging::V8_Fatal;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::copies::base::logging::{CmpEQImpl_Control_Control, CmpNEImpl_Control_Control};
use crate::src::copies::lib::__ostream::basic_ostream::{
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_2eb80,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_44d40,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_6a92d,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4, op_shl_StdoutStream_BasicBlock_0,
    op_shl_StdoutStream_Id_0, op_shl_StdoutStream_const_i8_ptr_0, op_shl_StdoutStream_u32_0,
};
use crate::src::flags::flags::v8_flags;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{internal_ZoneVector_BasicBlock_ptr_6b328, internal_ZoneVector_Node_ptr_45226};

impl BasicBlock {
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, id: BasicBlock_Id) {
        (*this).loop_number_ = -1;
        (*this).rpo_number_ = -1;
        (*this).deferred_ = false;
        (*this).dominator_depth_ = -1;
        (*this).dominator_ = std::ptr::null_mut::<Self>();
        (*this).rpo_next_ = std::ptr::null_mut::<Self>();
        (*this).loop_header_ = std::ptr::null_mut::<Self>();
        (*this).loop_end_ = std::ptr::null_mut::<Self>();
        (*this).loop_depth_ = 0;
        (*this).control_ = Self::kNone;
        (*this).control_input_ = std::ptr::null_mut::<Node>();
        (*this).nodes_ = internal_ZoneVector_Node_ptr_45226::new(zone);
        (*this).successors_ = internal_ZoneVector_BasicBlock_ptr_6b328::new(zone);
        (*this).predecessors_ = internal_ZoneVector_BasicBlock_ptr_6b328::new(zone);
        (*this).id_ = id;
    }

    pub unsafe fn LoopContains(this: *const Self, block: *mut Self) -> bool {
        if (*this).loop_end_.is_null() {
            return false;
        }
        (*block).rpo_number_ >= (*this).rpo_number_ && (*block).rpo_number_ < (*(*this).loop_end_).rpo_number_
    }

    pub unsafe fn AddSuccessor(this: *mut Self, successor: *mut Self) {
        internal_ZoneVector_BasicBlock_ptr_6b328::push_back(&raw mut (*this).successors_, &raw const successor);
    }

    pub unsafe fn AddPredecessor(this: *mut Self, predecessor: *mut Self) {
        internal_ZoneVector_BasicBlock_ptr_6b328::push_back(&raw mut (*this).predecessors_, &raw const predecessor);
    }

    pub unsafe fn RemovePredecessor(this: *mut Self, index: usize) {
        internal_ZoneVector_BasicBlock_ptr_6b328::erase(
            &raw mut (*this).predecessors_,
            internal_ZoneVector_BasicBlock_ptr_6b328::begin(&raw mut (*this).predecessors_).add(index),
        );
    }

    pub unsafe fn AddNode(this: *mut Self, node: *mut Node) {
        internal_ZoneVector_Node_ptr_45226::internal_push_back_Node_ptr_ref_deb3f(
            &raw mut (*this).nodes_,
            &raw const node,
        );
    }

    pub unsafe fn set_control(this: *mut Self, control: BasicBlock_Control) { (*this).control_ = control; }

    pub unsafe fn set_control_input(this: *mut Self, control_input: *mut Node) {
        if !internal_ZoneVector_Node_ptr_45226::empty(&raw const (*this).nodes_)
            && control_input == *internal_ZoneVector_Node_ptr_45226::back(&raw mut (*this).nodes_)
        {
            internal_ZoneVector_Node_ptr_45226::pop_back(&raw mut (*this).nodes_);
        }
        (*this).control_input_ = control_input;
    }

    pub unsafe fn set_loop_depth(this: *mut Self, loop_depth: i32) { (*this).loop_depth_ = loop_depth; }

    pub unsafe fn set_rpo_number(this: *mut Self, rpo_number: i32) { (*this).rpo_number_ = rpo_number; }

    pub unsafe fn set_loop_end(this: *mut Self, loop_end: *mut Self) { (*this).loop_end_ = loop_end; }

    pub unsafe fn set_loop_header(this: *mut Self, loop_header: *mut Self) { (*this).loop_header_ = loop_header; }

    pub unsafe fn TrimNodes(this: *mut Self, new_end: *mut *mut Node) {
        internal_ZoneVector_Node_ptr_45226::erase_Node_ptr_ptr(&raw mut (*this).nodes_, new_end, Self::end(this));
    }

    pub unsafe fn ResetRPOInfo(this: *mut Self) {
        (*this).loop_number_ = -1;
        (*this).rpo_number_ = -1;
        (*this).dominator_depth_ = -1;
        (*this).dominator_ = std::ptr::null_mut::<Self>();
        (*this).rpo_next_ = std::ptr::null_mut::<Self>();
        (*this).loop_header_ = std::ptr::null_mut::<Self>();
        (*this).loop_end_ = std::ptr::null_mut::<Self>();
        (*this).loop_depth_ = 0;
    }

    // static
    pub unsafe fn GetCommonDominator(mut b1: *mut Self, mut b2: *mut Self) -> *mut Self {
        while b1 != b2 {
            if Self::dominator_depth(b1) < Self::dominator_depth(b2) {
                b2 = Self::dominator(b2);
            } else {
                b1 = Self::dominator(b1);
            }
        }
        b1
    }

    pub unsafe fn Print(this: *mut Self) {
        {
            rt::large_temp!(t_1, StdoutStream);
            StdoutStream::ctor(t_1.p());
            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(
                op_shl_StdoutStream_BasicBlock_0(t_1.live(), this),
                c"\n".as_ptr() as *const [i8; 2],
            )
        };
    }
}

pub unsafe fn op_shl_BasicBlock_ref(os: *mut ostream, block: *const BasicBlock) -> *mut ostream {
    op_shl(op_shl_char_traits_i8_i8_ptr(os, c"id:".as_ptr()), &BasicBlock::id(block));
    os
}

pub unsafe fn op_shl_Control_ref(os: *mut ostream, c: *const BasicBlock_Control) -> *mut ostream {
    match *c {
        BasicBlock::kNone => return op_shl_char_traits_i8_i8_ptr(os, c"none".as_ptr()),
        BasicBlock::kGoto => return op_shl_char_traits_i8_i8_ptr(os, c"goto".as_ptr()),
        BasicBlock::kCall => return op_shl_char_traits_i8_i8_ptr(os, c"call".as_ptr()),
        BasicBlock::kBranch => return op_shl_char_traits_i8_i8_ptr(os, c"branch".as_ptr()),
        BasicBlock::kSwitch => return op_shl_char_traits_i8_i8_ptr(os, c"switch".as_ptr()),
        BasicBlock::kDeoptimize => return op_shl_char_traits_i8_i8_ptr(os, c"deoptimize".as_ptr()),
        BasicBlock::kTailCall => return op_shl_char_traits_i8_i8_ptr(os, c"tailcall".as_ptr()),
        BasicBlock::kReturn => return op_shl_char_traits_i8_i8_ptr(os, c"return".as_ptr()),
        BasicBlock::kThrow => return op_shl_char_traits_i8_i8_ptr(os, c"throw".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn op_shl(os: *mut ostream, id: *const BasicBlock_Id) -> *mut ostream {
    ostream::op_shl_usize(os, (*id).ToSize())
}

impl Schedule {
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, node_count_hint: usize) {
        (*this).zone_ = zone;
        (*this).all_blocks_ = internal_ZoneVector_BasicBlock_ptr_6b328::new(zone);
        (*this).nodeid_to_block_ = internal_ZoneVector_BasicBlock_ptr_6b328::new(zone);
        (*this).rpo_order_ = internal_ZoneVector_BasicBlock_ptr_6b328::new(zone);
        (*this).start_ = Self::NewBasicBlock(this);
        (*this).end_ = Self::NewBasicBlock(this);
        internal_ZoneVector_BasicBlock_ptr_6b328::reserve(&raw mut (*this).nodeid_to_block_, node_count_hint);
    }

    pub unsafe fn block(this: *const Self, node: *mut Node) -> *mut BasicBlock {
        if Node::id(node) < internal_ZoneVector_BasicBlock_ptr_6b328::size(&raw const (*this).nodeid_to_block_) as u32 {
            return *internal_ZoneVector_BasicBlock_ptr_6b328::op_index_const(
                &raw const (*this).nodeid_to_block_,
                Node::id(node) as usize,
            );
        }
        std::ptr::null_mut::<BasicBlock>()
    }

    pub unsafe fn IsScheduled(this: *mut Self, node: *mut Node) -> bool {
        if Node::id(node) as usize
            >= internal_ZoneVector_BasicBlock_ptr_6b328::size(&raw const (*this).nodeid_to_block_)
        {
            return false;
        }
        !(*internal_ZoneVector_BasicBlock_ptr_6b328::op_index(
            &raw mut (*this).nodeid_to_block_,
            Node::id(node) as usize,
        ))
        .is_null()
    }

    pub unsafe fn GetBlockById(this: *mut Self, block_id: BasicBlock_Id) -> *mut BasicBlock {
        *internal_ZoneVector_BasicBlock_ptr_6b328::op_index(&raw mut (*this).all_blocks_, block_id.ToSize())
    }

    pub unsafe fn ClearBlockById(this: *mut Self, block_id: BasicBlock_Id) {
        *internal_ZoneVector_BasicBlock_ptr_6b328::op_index(&raw mut (*this).all_blocks_, block_id.ToSize()) =
            std::ptr::null_mut::<BasicBlock>();
    }

    pub unsafe fn SameBasicBlock(this: *const Self, a: *mut Node, b: *mut Node) -> bool {
        let block = Self::block(this, a);
        !block.is_null() && block == Self::block(this, b)
    }

    pub unsafe fn NewBasicBlock(this: *mut Self) -> *mut BasicBlock {
        let block = Zone::New_BasicBlock_Zone_ptr_ref_Id(
            (*this).zone_,
            &raw mut (*this).zone_,
            &mut BasicBlock_Id::FromSize(internal_ZoneVector_BasicBlock_ptr_6b328::size(
                &raw const (*this).all_blocks_,
            )),
        );
        internal_ZoneVector_BasicBlock_ptr_6b328::push_back(&raw mut (*this).all_blocks_, &raw const block);
        block
    }

    pub unsafe fn PlanNode(this: *mut Self, block: *mut BasicBlock, node: *mut Node) {
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            {
                rt::large_temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(
                    op_shl_StdoutStream_Id_0(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_2eb80(
                            op_shl_StdoutStream_const_i8_ptr_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(
                                    op_shl_StdoutStream_u32_0(
                                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_44d40(
                                            t_1.live(),
                                            c"Planning #".as_ptr() as *const [i8; 11],
                                        ),
                                        Node::id(node),
                                    ),
                                    c":".as_ptr() as *const [i8; 2],
                                ),
                                Operator::mnemonic(Node::op(node)),
                            ),
                            c" for future add to id:".as_ptr() as *const [i8; 23],
                        ),
                        &BasicBlock::id(block),
                    ),
                    c"\n".as_ptr() as *const [i8; 2],
                )
            };
        }
        Self::SetBlockForNode(this, block, node);
    }

    pub unsafe fn AddNode(this: *mut Self, block: *mut BasicBlock, node: *mut Node) {
        if (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
            {
                rt::large_temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(
                    op_shl_StdoutStream_Id_0(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_6a92d(
                            op_shl_StdoutStream_const_i8_ptr_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(
                                    op_shl_StdoutStream_u32_0(
                                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(
                                            t_1.live(),
                                            c"Adding #".as_ptr() as *const [i8; 9],
                                        ),
                                        Node::id(node),
                                    ),
                                    c":".as_ptr() as *const [i8; 2],
                                ),
                                Operator::mnemonic(Node::op(node)),
                            ),
                            c" to id:".as_ptr() as *const [i8; 8],
                        ),
                        &BasicBlock::id(block),
                    ),
                    c"\n".as_ptr() as *const [i8; 2],
                )
            };
        }
        BasicBlock::AddNode(block, node);
        Self::SetBlockForNode(this, block, node);
    }

    pub unsafe fn AddGoto(this: *mut Self, block: *mut BasicBlock, succ: *mut BasicBlock) {
        let _cmp = CmpEQImpl_Control_Control(BasicBlock::kNone, BasicBlock::control(block));
        rt::check!(_cmp, V8_Fatal, c"BasicBlock::kNone == block->control()");
        BasicBlock::set_control(block, BasicBlock::kGoto);
        Self::AddSuccessor(this, block, succ);
    }

    pub unsafe fn AddCall(
        this: *mut Self,
        block: *mut BasicBlock,
        call: *mut Node,
        success_block: *mut BasicBlock,
        exception_block: *mut BasicBlock,
    ) {
        let _cmp = CmpEQImpl_Control_Control(BasicBlock::kNone, BasicBlock::control(block));
        rt::check!(_cmp, V8_Fatal, c"BasicBlock::kNone == block->control()");
        BasicBlock::set_control(block, BasicBlock::kCall);
        Self::AddSuccessor(this, block, success_block);
        Self::AddSuccessor(this, block, exception_block);
        Self::SetControlInput(this, block, call);
    }

    pub unsafe fn AddBranch(
        this: *mut Self,
        block: *mut BasicBlock,
        branch: *mut Node,
        tblock: *mut BasicBlock,
        fblock: *mut BasicBlock,
    ) {
        let _cmp = CmpEQImpl_Control_Control(BasicBlock::kNone, BasicBlock::control(block));
        rt::check!(_cmp, V8_Fatal, c"BasicBlock::kNone == block->control()");
        BasicBlock::set_control(block, BasicBlock::kBranch);
        Self::AddSuccessor(this, block, tblock);
        Self::AddSuccessor(this, block, fblock);
        Self::SetControlInput(this, block, branch);
    }

    pub unsafe fn AddSwitch(
        this: *mut Self,
        block: *mut BasicBlock,
        sw: *mut Node,
        succ_blocks: *mut *mut BasicBlock,
        succ_count: usize,
    ) {
        let _cmp = CmpEQImpl_Control_Control(BasicBlock::kNone, BasicBlock::control(block));
        rt::check!(_cmp, V8_Fatal, c"BasicBlock::kNone == block->control()");
        BasicBlock::set_control(block, BasicBlock::kSwitch);
        for index in 0..succ_count {
            Self::AddSuccessor(this, block, *succ_blocks.add(index));
        }
        Self::SetControlInput(this, block, sw);
    }

    pub unsafe fn AddTailCall(this: *mut Self, block: *mut BasicBlock, input: *mut Node) {
        let _cmp = CmpEQImpl_Control_Control(BasicBlock::kNone, BasicBlock::control(block));
        rt::check!(_cmp, V8_Fatal, c"BasicBlock::kNone == block->control()");
        BasicBlock::set_control(block, BasicBlock::kTailCall);
        Self::SetControlInput(this, block, input);
        if block != Self::end(this) {
            Self::AddSuccessor(this, block, Self::end(this));
        }
    }

    pub unsafe fn AddReturn(this: *mut Self, block: *mut BasicBlock, input: *mut Node) {
        let _cmp = CmpEQImpl_Control_Control(BasicBlock::kNone, BasicBlock::control(block));
        rt::check!(_cmp, V8_Fatal, c"BasicBlock::kNone == block->control()");
        BasicBlock::set_control(block, BasicBlock::kReturn);
        Self::SetControlInput(this, block, input);
        if block != Self::end(this) {
            Self::AddSuccessor(this, block, Self::end(this));
        }
    }

    pub unsafe fn AddDeoptimize(this: *mut Self, block: *mut BasicBlock, input: *mut Node) {
        let _cmp = CmpEQImpl_Control_Control(BasicBlock::kNone, BasicBlock::control(block));
        rt::check!(_cmp, V8_Fatal, c"BasicBlock::kNone == block->control()");
        BasicBlock::set_control(block, BasicBlock::kDeoptimize);
        Self::SetControlInput(this, block, input);
        if block != Self::end(this) {
            Self::AddSuccessor(this, block, Self::end(this));
        }
    }

    pub unsafe fn AddThrow(this: *mut Self, block: *mut BasicBlock, input: *mut Node) {
        let _cmp = CmpEQImpl_Control_Control(BasicBlock::kNone, BasicBlock::control(block));
        rt::check!(_cmp, V8_Fatal, c"BasicBlock::kNone == block->control()");
        BasicBlock::set_control(block, BasicBlock::kThrow);
        Self::SetControlInput(this, block, input);
        if block != Self::end(this) {
            Self::AddSuccessor(this, block, Self::end(this));
        }
    }

    pub unsafe fn InsertBranch(
        this: *mut Self,
        block: *mut BasicBlock,
        end: *mut BasicBlock,
        branch: *mut Node,
        tblock: *mut BasicBlock,
        fblock: *mut BasicBlock,
    ) {
        let _cmp = CmpNEImpl_Control_Control(BasicBlock::kNone, BasicBlock::control(block));
        rt::check!(_cmp, V8_Fatal, c"BasicBlock::kNone != block->control()");
        let _cmp = CmpEQImpl_Control_Control(BasicBlock::kNone, BasicBlock::control(end));
        rt::check!(_cmp, V8_Fatal, c"BasicBlock::kNone == end->control()");
        BasicBlock::set_control(end, BasicBlock::control(block));
        BasicBlock::set_control(block, BasicBlock::kBranch);
        Self::MoveSuccessors(this, block, end);
        Self::AddSuccessor(this, block, tblock);
        Self::AddSuccessor(this, block, fblock);
        if !BasicBlock::control_input(block).is_null() {
            Self::SetControlInput(this, end, BasicBlock::control_input(block));
        }
        Self::SetControlInput(this, block, branch);
    }

    pub unsafe fn InsertSwitch(
        this: *mut Self,
        block: *mut BasicBlock,
        end: *mut BasicBlock,
        sw: *mut Node,
        succ_blocks: *mut *mut BasicBlock,
        succ_count: usize,
    ) {
        let _cmp = CmpNEImpl_Control_Control(BasicBlock::kNone, BasicBlock::control(block));
        rt::check!(_cmp, V8_Fatal, c"BasicBlock::kNone != block->control()");
        let _cmp = CmpEQImpl_Control_Control(BasicBlock::kNone, BasicBlock::control(end));
        rt::check!(_cmp, V8_Fatal, c"BasicBlock::kNone == end->control()");
        BasicBlock::set_control(end, BasicBlock::control(block));
        BasicBlock::set_control(block, BasicBlock::kSwitch);
        Self::MoveSuccessors(this, block, end);
        for index in 0..succ_count {
            Self::AddSuccessor(this, block, *succ_blocks.add(index));
        }
        if !BasicBlock::control_input(block).is_null() {
            Self::SetControlInput(this, end, BasicBlock::control_input(block));
        }
        Self::SetControlInput(this, block, sw);
    }

    pub unsafe fn EnsureCFGWellFormedness(this: *mut Self) {
        // Ensure there are no critical edges.
        for block in rt::values(
            internal_ZoneVector_BasicBlock_ptr_6b328::begin(&raw mut (*this).all_blocks_),
            internal_ZoneVector_BasicBlock_ptr_6b328::end(&raw mut (*this).all_blocks_),
        ) {
            if BasicBlock::PredecessorCount(block) > 1 {
                if block != (*this).end_ {
                    Self::EnsureSplitEdgeForm(this, block);
                }
            }
        }
        Self::EliminateRedundantPhiNodes(this);
    }

    pub unsafe fn EliminateRedundantPhiNodes(this: *mut Self) {
        // Ensure that useless phi nodes that only have a single input, identical
        // inputs, or are a self-referential loop phi,
        // -- which can happen with the automatically generated code in the CSA and
        // torque -- are pruned.
        // Since we have strucured control flow, this is enough to minimize the number
        // of phi nodes.
        let mut reached_fixed_point: bool = false;
        while !reached_fixed_point {
            reached_fixed_point = true;
            for block in rt::values(
                internal_ZoneVector_BasicBlock_ptr_6b328::begin(&raw mut (*this).all_blocks_),
                internal_ZoneVector_BasicBlock_ptr_6b328::end(&raw mut (*this).all_blocks_),
            ) {
                let predecessor_count = BasicBlock::PredecessorCount(block) as i32;
                let mut node_pos: usize = 0;
                while node_pos < BasicBlock::NodeCount(block) {
                    'next: {
                        let node = BasicBlock::NodeAt(block, node_pos);
                        if Node::opcode(node) as i32 == IrOpcode::kPhi as i32 {
                            let first_input = Node::InputAt(node, 0);
                            let mut inputs_equal: bool = true;
                            for i in 1..predecessor_count {
                                let input = Node::InputAt(node, i);
                                if input != first_input && input != node {
                                    inputs_equal = false;
                                    break;
                                }
                            }
                            if !inputs_equal {
                                break 'next;
                            }
                            Node::ReplaceUses(node, first_input);
                            Node::Kill(node);
                            BasicBlock::RemoveNode(block, BasicBlock::begin(block).add(node_pos));
                            node_pos = node_pos.wrapping_sub(1);
                            reached_fixed_point = false;
                        }
                    }
                    node_pos = node_pos.wrapping_add(1);
                }
            }
        }
    }

    pub unsafe fn EnsureSplitEdgeForm(this: *mut Self, block: *mut BasicBlock) {}

    pub unsafe fn MovePhis(this: *mut Self, from: *mut BasicBlock, to: *mut BasicBlock) {
        let mut i: usize = 0;
        while i < BasicBlock::NodeCount(from) {
            let node = BasicBlock::NodeAt(from, i);
            if Node::opcode(node) as i32 == IrOpcode::kPhi as i32 {
                BasicBlock::AddNode(to, node);
                BasicBlock::RemoveNode(from, BasicBlock::begin(from).add(i));
                *internal_ZoneVector_BasicBlock_ptr_6b328::op_index(
                    &raw mut (*this).nodeid_to_block_,
                    Node::id(node) as usize,
                ) = to;
            } else {
                i = i.wrapping_add(1);
            }
        }
    }

    pub unsafe fn PropagateDeferredMark(this: *mut Self) {
        // Push forward the deferred block marks through newly inserted blocks and
        // other improperly marked blocks until a fixed point is reached.
        // TODO(danno): optimize the propagation
        let mut done: bool = false;
        while !done {
            done = true;
            for block in rt::values(
                internal_ZoneVector_BasicBlock_ptr_6b328::begin(&raw mut (*this).all_blocks_),
                internal_ZoneVector_BasicBlock_ptr_6b328::end(&raw mut (*this).all_blocks_),
            ) {
                if !BasicBlock::deferred(block) {
                    let mut deferred: bool = BasicBlock::PredecessorCount(block) > 0;
                    let range_2: *mut internal_ZoneVector_BasicBlock_ptr_6b328 = BasicBlock::predecessors(block);
                    for pred in rt::values(
                        internal_ZoneVector_BasicBlock_ptr_6b328::begin(range_2),
                        internal_ZoneVector_BasicBlock_ptr_6b328::end(range_2),
                    ) {
                        if !BasicBlock::deferred(pred) && BasicBlock::rpo_number(pred) < BasicBlock::rpo_number(block) {
                            deferred = false;
                        }
                    }
                    if deferred {
                        BasicBlock::set_deferred(block, true);
                        done = false;
                    }
                }
            }
        }
    }

    pub unsafe fn AddSuccessor(this: *mut Self, block: *mut BasicBlock, succ: *mut BasicBlock) {
        BasicBlock::AddSuccessor(block, succ);
        BasicBlock::AddPredecessor(succ, block);
    }

    pub unsafe fn MoveSuccessors(this: *mut Self, from: *mut BasicBlock, to: *mut BasicBlock) {
        let range_1: *mut internal_ZoneVector_BasicBlock_ptr_6b328 = BasicBlock::successors(from);
        for successor in rt::values(
            internal_ZoneVector_BasicBlock_ptr_6b328::begin(range_1),
            internal_ZoneVector_BasicBlock_ptr_6b328::end(range_1),
        ) {
            BasicBlock::AddSuccessor(to, successor);
            let range_2: *mut internal_ZoneVector_BasicBlock_ptr_6b328 = BasicBlock::predecessors(successor);
            for predecessor in rt::each(
                internal_ZoneVector_BasicBlock_ptr_6b328::begin(range_2),
                internal_ZoneVector_BasicBlock_ptr_6b328::end(range_2),
            ) {
                if *predecessor == from {
                    *predecessor = to;
                }
            }
        }
        BasicBlock::ClearSuccessors(from);
    }

    pub unsafe fn SetControlInput(this: *mut Self, block: *mut BasicBlock, node: *mut Node) {
        BasicBlock::set_control_input(block, node);
        Self::SetBlockForNode(this, block, node);
    }

    pub unsafe fn SetBlockForNode(this: *mut Self, block: *mut BasicBlock, node: *mut Node) {
        if Node::id(node) as usize
            >= internal_ZoneVector_BasicBlock_ptr_6b328::size(&raw const (*this).nodeid_to_block_)
        {
            internal_ZoneVector_BasicBlock_ptr_6b328::resize(
                &raw mut (*this).nodeid_to_block_,
                Node::id(node).wrapping_add(1) as usize,
            );
        }
        *internal_ZoneVector_BasicBlock_ptr_6b328::op_index(
            &raw mut (*this).nodeid_to_block_,
            Node::id(node) as usize,
        ) = block;
    }
}

pub unsafe fn op_shl_Schedule_ref(os: *mut ostream, s: *const Schedule) -> *mut ostream {
    let range_1: *const internal_ZoneVector_BasicBlock_ptr_6b328 =
        if Schedule::RpoBlockCount(s) == 0 { Schedule::all_blocks(s) } else { Schedule::rpo_order_const(s) };
    for block in rt::values(
        internal_ZoneVector_BasicBlock_ptr_6b328::begin_const(range_1),
        internal_ZoneVector_BasicBlock_ptr_6b328::end_const(range_1),
    ) {
        if block.is_null() {
            continue;
        }
        op_shl(
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(os, c"--- BLOCK B".as_ptr()),
                    BasicBlock::rpo_number(block),
                ),
                c" id".as_ptr(),
            ),
            &BasicBlock::id(block),
        );
        if BasicBlock::deferred(block) {
            op_shl_char_traits_i8_i8_ptr(os, c" (deferred)".as_ptr());
        }
        if BasicBlock::PredecessorCount(block) != 0 {
            op_shl_char_traits_i8_i8_ptr(os, c" <- ".as_ptr());
        }
        let mut comma: bool = false;
        let range_2: *mut internal_ZoneVector_BasicBlock_ptr_6b328 = BasicBlock::predecessors(block);
        for at_2 in rt::each(
            internal_ZoneVector_BasicBlock_ptr_6b328::begin(range_2),
            internal_ZoneVector_BasicBlock_ptr_6b328::end(range_2),
        ) {
            let predecessor = *at_2 as *const BasicBlock;
            if comma {
                op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
            }
            comma = true;
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"B".as_ptr()), BasicBlock::rpo_number(predecessor));
        }
        op_shl_char_traits_i8_i8_ptr(os, c" ---\n".as_ptr());
        let range_3: *mut BasicBlock = block;
        for node in rt::values(BasicBlock::begin(range_3), BasicBlock::end(range_3)) {
            crate::src::compiler::node::op_shl(op_shl_char_traits_i8_i8_ptr(os, c"  ".as_ptr()), node);
            if NodeProperties::IsTyped(node) {
                crate::src::compiler::turbofan_types::op_shl(
                    op_shl_char_traits_i8_i8_ptr(os, c" : ".as_ptr()),
                    NodeProperties::GetType(node),
                );
            }
            op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
        }
        let control = BasicBlock::control(block);
        if control as i32 != BasicBlock::kNone as i32 {
            op_shl_char_traits_i8_i8_ptr(os, c"  ".as_ptr());
            if !BasicBlock::control_input(block).is_null() {
                crate::src::compiler::node::op_shl(os, BasicBlock::control_input(block));
            } else {
                op_shl_char_traits_i8_i8_ptr(os, c"Goto".as_ptr());
            }
            op_shl_char_traits_i8_i8_ptr(os, c" -> ".as_ptr());
            comma = false;
            let range_4: *mut internal_ZoneVector_BasicBlock_ptr_6b328 = BasicBlock::successors(block);
            for at_4 in rt::each(
                internal_ZoneVector_BasicBlock_ptr_6b328::begin(range_4),
                internal_ZoneVector_BasicBlock_ptr_6b328::end(range_4),
            ) {
                let successor = *at_4 as *const BasicBlock;
                if comma {
                    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
                }
                comma = true;
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"B".as_ptr()), BasicBlock::rpo_number(successor));
            }
            op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
        }
    }
    os
}

// A basic block contains an ordered list of nodes and ends with a control
// node. Note that if a basic block has phis, then all phis must appear as the
// first nodes in the block.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlock {
    pub loop_number_: i32,
    pub rpo_number_: i32,
    pub deferred_: bool,
    pub dominator_depth_: i32,
    pub dominator_: *mut BasicBlock,
    pub rpo_next_: *mut BasicBlock,
    pub loop_header_: *mut BasicBlock,
    // nullptr if none. For loop headers, this points to
    // enclosing loop header.
    pub loop_end_: *mut BasicBlock,
    pub loop_depth_: i32,
    pub control_: BasicBlock_Control,
    pub control_input_: *mut Node,
    pub nodes_: internal_ZoneVector_Node_ptr_45226,
    pub successors_: internal_ZoneVector_BasicBlock_ptr_6b328,
    pub predecessors_: internal_ZoneVector_BasicBlock_ptr_6b328,
    pub id_: BasicBlock_Id,
}

// Possible control nodes that can end a block.
pub type BasicBlock_Control = u32;
impl BasicBlock {
    pub const kNone: BasicBlock_Control = 0;
    pub const kGoto: BasicBlock_Control = 1;
    pub const kCall: BasicBlock_Control = 2;
    pub const kBranch: BasicBlock_Control = 3;
    pub const kSwitch: BasicBlock_Control = 4;
    pub const kDeoptimize: BasicBlock_Control = 5;
    pub const kTailCall: BasicBlock_Control = 6;
    pub const kReturn: BasicBlock_Control = 7;
    pub const kThrow: BasicBlock_Control = 8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlock_Id {
    pub index_: usize,
}

impl BasicBlock_Id {
    #[inline]
    pub unsafe fn ToInt(self) -> i32 { self.index_ as i32 }

    #[inline]
    pub unsafe fn ToSize(self) -> usize { self.index_ }

    #[inline]
    pub unsafe fn FromSize(index: usize) -> Self { Self::new(index) }

    #[inline]
    pub unsafe fn FromInt(index: i32) -> Self { Self::new(index as usize) }

    #[inline]
    pub unsafe fn new(index: usize) -> Self { Self { index_: index } }
}

impl BasicBlock {
    #[inline]
    pub unsafe fn id(this: *const Self) -> BasicBlock_Id { (*this).id_ }

    // Predecessors.
    #[inline]
    pub unsafe fn predecessors(this: *mut Self) -> *mut internal_ZoneVector_BasicBlock_ptr_6b328 {
        &raw mut (*this).predecessors_
    }

    #[inline]
    pub unsafe fn predecessors_const(this: *const Self) -> *const internal_ZoneVector_BasicBlock_ptr_6b328 {
        &raw const (*this).predecessors_
    }

    #[inline]
    pub unsafe fn PredecessorCount(this: *const Self) -> usize {
        internal_ZoneVector_BasicBlock_ptr_6b328::size(&raw const (*this).predecessors_)
    }

    #[inline]
    pub unsafe fn PredecessorAt(this: *mut Self, index: usize) -> *mut Self {
        *internal_ZoneVector_BasicBlock_ptr_6b328::op_index(&raw mut (*this).predecessors_, index)
    }

    #[inline]
    pub unsafe fn ClearPredecessors(this: *mut Self) {
        internal_ZoneVector_BasicBlock_ptr_6b328::clear(&raw mut (*this).predecessors_);
    }

    // Successors.
    #[inline]
    pub unsafe fn successors(this: *mut Self) -> *mut internal_ZoneVector_BasicBlock_ptr_6b328 {
        &raw mut (*this).successors_
    }

    #[inline]
    pub unsafe fn successors_const(this: *const Self) -> *const internal_ZoneVector_BasicBlock_ptr_6b328 {
        &raw const (*this).successors_
    }

    #[inline]
    pub unsafe fn SuccessorCount(this: *const Self) -> usize {
        internal_ZoneVector_BasicBlock_ptr_6b328::size(&raw const (*this).successors_)
    }

    #[inline]
    pub unsafe fn SuccessorAt(this: *mut Self, index: usize) -> *mut Self {
        *internal_ZoneVector_BasicBlock_ptr_6b328::op_index(&raw mut (*this).successors_, index)
    }

    #[inline]
    pub unsafe fn ClearSuccessors(this: *mut Self) {
        internal_ZoneVector_BasicBlock_ptr_6b328::clear(&raw mut (*this).successors_);
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        internal_ZoneVector_Node_ptr_45226::empty(&raw const (*this).nodes_)
    }

    #[inline]
    pub unsafe fn NodeAt(this: *mut Self, index: usize) -> *mut Node {
        *internal_ZoneVector_Node_ptr_45226::op_index(&raw mut (*this).nodes_, index)
    }

    #[inline]
    pub unsafe fn NodeCount(this: *const Self) -> usize {
        internal_ZoneVector_Node_ptr_45226::size(&raw const (*this).nodes_)
    }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut *mut Node {
        internal_ZoneVector_Node_ptr_45226::front(&raw mut (*this).nodes_)
    }

    #[inline]
    pub unsafe fn front_const(this: *const Self) -> *const *mut Node {
        internal_ZoneVector_Node_ptr_45226::front_const(&raw const (*this).nodes_)
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Node {
        internal_ZoneVector_Node_ptr_45226::begin(&raw mut (*this).nodes_)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Node {
        internal_ZoneVector_Node_ptr_45226::end(&raw mut (*this).nodes_)
    }

    #[inline]
    pub unsafe fn RemoveNode(this: *mut Self, it: *mut *mut Node) {
        internal_ZoneVector_Node_ptr_45226::erase(&raw mut (*this).nodes_, it);
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> *const *mut Node {
        internal_ZoneVector_Node_ptr_45226::begin_const(&raw const (*this).nodes_)
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> *const *mut Node {
        internal_ZoneVector_Node_ptr_45226::end_const(&raw const (*this).nodes_)
    }

    // Accessors.
    #[inline]
    pub unsafe fn control(this: *const Self) -> BasicBlock_Control { (*this).control_ }

    #[inline]
    pub unsafe fn control_input(this: *const Self) -> *mut Node { (*this).control_input_ }

    #[inline]
    pub unsafe fn deferred(this: *const Self) -> bool { (*this).deferred_ }

    #[inline]
    pub unsafe fn set_deferred(this: *mut Self, deferred: bool) { (*this).deferred_ = deferred; }

    #[inline]
    pub unsafe fn dominator_depth(this: *const Self) -> i32 { (*this).dominator_depth_ }

    #[inline]
    pub unsafe fn set_dominator_depth(this: *mut Self, depth: i32) { (*this).dominator_depth_ = depth; }

    #[inline]
    pub unsafe fn dominator(this: *const Self) -> *mut Self { (*this).dominator_ }

    #[inline]
    pub unsafe fn set_dominator(this: *mut Self, dominator: *mut Self) { (*this).dominator_ = dominator; }

    #[inline]
    pub unsafe fn rpo_next(this: *const Self) -> *mut Self { (*this).rpo_next_ }

    #[inline]
    pub unsafe fn set_rpo_next(this: *mut Self, rpo_next: *mut Self) { (*this).rpo_next_ = rpo_next; }

    #[inline]
    pub unsafe fn loop_header(this: *const Self) -> *mut Self { (*this).loop_header_ }

    #[inline]
    pub unsafe fn loop_end(this: *const Self) -> *mut Self { (*this).loop_end_ }

    #[inline]
    pub unsafe fn loop_depth(this: *const Self) -> i32 { (*this).loop_depth_ }

    #[inline]
    pub unsafe fn loop_number(this: *const Self) -> i32 { (*this).loop_number_ }

    #[inline]
    pub unsafe fn set_loop_number(this: *mut Self, loop_number: i32) { (*this).loop_number_ = loop_number; }

    #[inline]
    pub unsafe fn rpo_number(this: *const Self) -> i32 { (*this).rpo_number_ }

    #[inline]
    pub unsafe fn nodes(this: *mut Self) -> *mut internal_ZoneVector_Node_ptr_45226 { &raw mut (*this).nodes_ }

    // Loop membership helpers.
    #[inline]
    pub unsafe fn IsLoopHeader(this: *const Self) -> bool { !(*this).loop_end_.is_null() }
}

// A schedule represents the result of assigning nodes to basic blocks
// and ordering them within basic blocks. Prior to computing a schedule,
// a graph has no notion of control flow ordering other than that induced
// by the graph's dependencies. A schedule is required to generate code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Schedule {
    pub zone_: *mut Zone,
    pub all_blocks_: internal_ZoneVector_BasicBlock_ptr_6b328,
    pub nodeid_to_block_: internal_ZoneVector_BasicBlock_ptr_6b328,
    pub rpo_order_: internal_ZoneVector_BasicBlock_ptr_6b328,
    pub start_: *mut BasicBlock,
    pub end_: *mut BasicBlock,
}

impl Schedule {
    #[inline]
    pub unsafe fn BasicBlockCount(this: *const Self) -> usize {
        internal_ZoneVector_BasicBlock_ptr_6b328::size(&raw const (*this).all_blocks_)
    }

    #[inline]
    pub unsafe fn RpoBlockCount(this: *const Self) -> usize {
        internal_ZoneVector_BasicBlock_ptr_6b328::size(&raw const (*this).rpo_order_)
    }

    // Exposed publicly for testing only.
    #[inline]
    pub unsafe fn AddSuccessorForTesting(this: *mut Self, block: *mut BasicBlock, succ: *mut BasicBlock) {
        Self::AddSuccessor(this, block, succ);
    }

    #[inline]
    pub unsafe fn all_blocks(this: *const Self) -> *const internal_ZoneVector_BasicBlock_ptr_6b328 {
        &raw const (*this).all_blocks_
    }

    #[inline]
    pub unsafe fn rpo_order(this: *mut Self) -> *mut internal_ZoneVector_BasicBlock_ptr_6b328 {
        &raw mut (*this).rpo_order_
    }

    #[inline]
    pub unsafe fn rpo_order_const(this: *const Self) -> *const internal_ZoneVector_BasicBlock_ptr_6b328 {
        &raw const (*this).rpo_order_
    }

    #[inline]
    pub unsafe fn start(this: *mut Self) -> *mut BasicBlock { (*this).start_ }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut BasicBlock { (*this).end_ }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }
}

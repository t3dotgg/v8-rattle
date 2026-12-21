// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/schedule.cc, src/compiler/schedule.h

use crate::lib::ostream::{ostream, print_str, shl, shl_2, shl_3, shl_4};
use crate::src::base::logging::v8_fatal;
use crate::src::compiler::node::{Node, print_node_ostream};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::OpShl;
use crate::src::compiler::turbofan_types::print_type;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{BasicBlockVector, NodeVector};
use rt::{Place as _, Ptr, Text as _};

/// A basic block contains an ordered list of nodes and ends with a control
/// node. Note that if a basic block has phis, then all phis must appear as the
/// first nodes in the block.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlock {
    /// loop number of the block.
    pub loop_number: i32,
    /// special RPO number of the block.
    pub rpo_number: i32,
    /// true if the block contains deferred code.
    pub deferred: bool,
    /// Depth within the dominator tree.
    pub dominator_depth: i32,
    /// Immediate dominator of the block.
    pub dominator: Ptr<BasicBlock>,
    /// Link to next block in special RPO order.
    pub rpo_next: Ptr<BasicBlock>,
    /// Pointer to dominating loop header basic block,
    pub loop_header: Ptr<BasicBlock>,
    /// nullptr if none. For loop headers, this points to
    /// enclosing loop header.
    /// end of the loop, if this block is a loop header.
    pub loop_end: Ptr<BasicBlock>,
    /// loop nesting, 0 is top-level
    pub loop_depth: i32,
    /// Control at the end of the block.
    pub control: BasicBlockControl,
    /// Input value for control.
    pub control_input: Ptr<Node>,
    /// nodes of this block in forward order.
    pub nodes: NodeVector,
    pub successors: BasicBlockVector,
    pub predecessors: BasicBlockVector,
    pub id: BasicBlockId,
}

/// Possible control nodes that can end a block.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BasicBlockControl {
    /// Control not initialized yet.
    None,
    /// Goto a single successor block.
    Goto,
    /// Call with continuation as first successor, exception
    /// second.
    Call,
    /// Branch if true to first successor, otherwise second.
    Branch,
    /// Table dispatch to one of the successor blocks.
    Switch,
    /// Return a value from this method.
    Deoptimize,
    /// Tail call another method from this method.
    TailCall,
    /// Return a value from this method.
    Return,
    /// Throw an exception.
    Throw,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockId {
    pub index: usize,
}

impl BasicBlockId {
    #[inline]
    pub unsafe fn to_int(self) -> i32 { self.index as i32 }

    #[inline]
    pub unsafe fn to_size(self) -> usize { self.index }

    #[inline]
    pub unsafe fn from_size(index: usize) -> Self { Self::new(index) }

    #[inline]
    pub unsafe fn from_int(index: i32) -> Self { Self::new(index as usize) }

    #[inline]
    pub unsafe fn new(index: usize) -> Self { Self { index } }
}

impl BasicBlock {
    #[inline]
    pub unsafe fn id(&self) -> BasicBlockId { self.id }

    /// Predecessors.
    #[inline]
    pub unsafe fn predecessors_mut(&self) -> Ptr<BasicBlockVector> { self.predecessors.p() }

    #[inline]
    pub unsafe fn predecessors(&self) -> Ptr<BasicBlockVector> { self.predecessors.p() }

    #[inline]
    pub unsafe fn predecessor_count(&self) -> usize { self.predecessors.size() }

    #[inline]
    pub unsafe fn predecessor_at(&self, index: usize) -> Ptr<Self> { *self.predecessors.index_mut(index) }

    #[inline]
    pub unsafe fn clear_predecessors(&self) { self.predecessors.clear(); }

    /// Successors.
    #[inline]
    pub unsafe fn successors_mut(&self) -> Ptr<BasicBlockVector> { self.successors.p() }

    #[inline]
    pub unsafe fn successors(&self) -> Ptr<BasicBlockVector> { self.successors.p() }

    #[inline]
    pub unsafe fn successor_count(&self) -> usize { self.successors.size() }

    #[inline]
    pub unsafe fn successor_at(&self, index: usize) -> Ptr<Self> { *self.successors.index_mut(index) }

    #[inline]
    pub unsafe fn clear_successors(&self) { self.successors.clear(); }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.nodes.empty() }

    #[inline]
    pub unsafe fn node_at(&self, index: usize) -> Ptr<Node> { *self.nodes.index_mut(index) }

    #[inline]
    pub unsafe fn node_count(&self) -> usize { self.nodes.size() }

    #[inline]
    pub unsafe fn front_mut(&self) -> Ptr<Ptr<Node>> { self.nodes.front_mut() }

    #[inline]
    pub unsafe fn front(&self) -> Ptr<Ptr<Node>> { self.nodes.front() }

    #[inline]
    pub unsafe fn begin_mut(&self) -> Ptr<Ptr<Node>> { self.nodes.begin_mut() }

    #[inline]
    pub unsafe fn end_mut(&self) -> Ptr<Ptr<Node>> { self.nodes.end_mut() }

    #[inline]
    pub unsafe fn remove_node(&self, it: Ptr<Ptr<Node>>) { self.nodes.erase(it); }

    #[inline]
    pub unsafe fn begin(&self) -> Ptr<Ptr<Node>> { self.nodes.begin() }

    #[inline]
    pub unsafe fn end(&self) -> Ptr<Ptr<Node>> { self.nodes.end() }

    /// Accessors.
    #[inline]
    pub unsafe fn control(&self) -> BasicBlockControl { self.control }

    #[inline]
    pub unsafe fn control_input(&self) -> Ptr<Node> { self.control_input }

    #[inline]
    pub unsafe fn deferred(&self) -> bool { self.deferred }

    #[inline]
    pub unsafe fn set_deferred(&self, deferred: bool) { self.m().deferred = deferred; }

    #[inline]
    pub unsafe fn dominator_depth(&self) -> i32 { self.dominator_depth }

    #[inline]
    pub unsafe fn set_dominator_depth(&self, depth: i32) { self.m().dominator_depth = depth; }

    #[inline]
    pub unsafe fn dominator(&self) -> Ptr<Self> { self.dominator }

    #[inline]
    pub unsafe fn set_dominator(&self, dominator: Ptr<Self>) { self.m().dominator = dominator; }

    #[inline]
    pub unsafe fn rpo_next(&self) -> Ptr<Self> { self.rpo_next }

    #[inline]
    pub unsafe fn set_rpo_next(&self, rpo_next: Ptr<Self>) { self.m().rpo_next = rpo_next; }

    #[inline]
    pub unsafe fn loop_header(&self) -> Ptr<Self> { self.loop_header }

    #[inline]
    pub unsafe fn loop_end(&self) -> Ptr<Self> { self.loop_end }

    #[inline]
    pub unsafe fn loop_depth(&self) -> i32 { self.loop_depth }

    #[inline]
    pub unsafe fn loop_number(&self) -> i32 { self.loop_number }

    #[inline]
    pub unsafe fn set_loop_number(&self, loop_number: i32) { self.m().loop_number = loop_number; }

    #[inline]
    pub unsafe fn rpo_number(&self) -> i32 { self.rpo_number }

    #[inline]
    pub unsafe fn nodes(&self) -> Ptr<NodeVector> { self.nodes.p() }

    /// Loop membership helpers.
    #[inline]
    pub unsafe fn is_loop_header(&self) -> bool { !self.loop_end.is_null() }
}

/// A schedule represents the result of assigning nodes to basic blocks
/// and ordering them within basic blocks. Prior to computing a schedule,
/// a graph has no notion of control flow ordering other than that induced
/// by the graph's dependencies. A schedule is required to generate code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Schedule {
    pub zone: Ptr<Zone>,
    /// All basic blocks in the schedule.
    pub all_blocks: BasicBlockVector,
    /// Map from node to containing block.
    pub nodeid_to_block: BasicBlockVector,
    /// Reverse-post-order block list.
    pub rpo_order: BasicBlockVector,
    pub start: Ptr<BasicBlock>,
    pub end: Ptr<BasicBlock>,
}

impl Schedule {
    #[inline]
    pub unsafe fn basic_block_count(&self) -> usize { self.all_blocks.size() }

    #[inline]
    pub unsafe fn rpo_block_count(&self) -> usize { self.rpo_order.size() }

    /// Exposed publicly for testing only.
    #[inline]
    pub unsafe fn add_successor_for_testing(&self, block: Ptr<BasicBlock>, succ: Ptr<BasicBlock>) {
        self.add_successor(block, succ);
    }

    #[inline]
    pub unsafe fn all_blocks(&self) -> Ptr<BasicBlockVector> { self.all_blocks.p() }

    #[inline]
    pub unsafe fn rpo_order_mut(&self) -> Ptr<BasicBlockVector> { self.rpo_order.p() }

    #[inline]
    pub unsafe fn rpo_order(&self) -> Ptr<BasicBlockVector> { self.rpo_order.p() }

    #[inline]
    pub unsafe fn start(&self) -> Ptr<BasicBlock> { self.start }

    #[inline]
    pub unsafe fn end(&self) -> Ptr<BasicBlock> { self.end }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }
}

impl BasicBlock {
    pub unsafe fn construct(&self, zone: Ptr<Zone>, id: BasicBlockId) {
        self.m().loop_number = -1;
        self.m().rpo_number = -1;
        self.m().deferred = false;
        self.m().dominator_depth = -1;
        self.m().dominator = Ptr::null();
        self.m().rpo_next = Ptr::null();
        self.m().loop_header = Ptr::null();
        self.m().loop_end = Ptr::null();
        self.m().loop_depth = 0;
        self.m().control = BasicBlockControl::None;
        self.m().control_input = Ptr::null();
        self.m().nodes = NodeVector::new(zone);
        self.m().successors = BasicBlockVector::new(zone);
        self.m().predecessors = BasicBlockVector::new(zone);
        self.m().id = id;
    }

    pub unsafe fn loop_contains(&self, block: Ptr<Self>) -> bool {
        // RPO numbers must be initialized.
        rt::dcheck!(0 <= self.rpo_number);
        rt::dcheck!(0 <= block.rpo_number);
        if self.loop_end.is_null() {
            // This is not a loop.
            return false;
        }
        block.rpo_number >= self.rpo_number && block.rpo_number < self.loop_end.rpo_number
    }

    pub unsafe fn add_successor(&self, successor: Ptr<Self>) { self.successors.push_back_copy(successor.p()); }

    pub unsafe fn add_predecessor(&self, predecessor: Ptr<Self>) { self.predecessors.push_back_copy(predecessor.p()); }

    pub unsafe fn remove_predecessor(&self, index: usize) {
        self.predecessors.erase(self.predecessors.begin_mut().add(index));
    }

    pub unsafe fn add_node(&self, node: Ptr<Node>) { self.nodes.push_back_copy(node.p()); }

    pub unsafe fn set_control(&self, control: BasicBlockControl) { self.m().control = control; }

    pub unsafe fn set_control_input(&self, control_input: Ptr<Node>) {
        if !self.nodes.empty() && control_input == *self.nodes.back_mut() {
            self.nodes.pop_back();
        }
        self.m().control_input = control_input;
    }

    pub unsafe fn set_loop_depth(&self, loop_depth: i32) { self.m().loop_depth = loop_depth; }

    pub unsafe fn set_rpo_number(&self, rpo_number: i32) { self.m().rpo_number = rpo_number; }

    pub unsafe fn set_loop_end(&self, loop_end: Ptr<Self>) { self.m().loop_end = loop_end; }

    pub unsafe fn set_loop_header(&self, loop_header: Ptr<Self>) { self.m().loop_header = loop_header; }

    /// Trim basic block to end at {new_end}.
    pub unsafe fn trim_nodes(&self, new_end: Ptr<Ptr<Node>>) { self.nodes.erase_with_last(new_end, self.end_mut()); }

    pub unsafe fn reset_rpo_info(&self) {
        self.m().loop_number = -1;
        self.m().rpo_number = -1;
        self.m().dominator_depth = -1;
        self.m().dominator = Ptr::null();
        self.m().rpo_next = Ptr::null();
        self.m().loop_header = Ptr::null();
        self.m().loop_end = Ptr::null();
        self.m().loop_depth = 0;
    }

    /// Computes the immediate common dominator of {b1} and {b2}. The worst time
    /// complexity is O(N) where N is the height of the dominator tree.
    pub unsafe fn get_common_dominator(mut b1: Ptr<Self>, mut b2: Ptr<Self>) -> Ptr<Self> {
        while b1 != b2 {
            if b1.dominator_depth() < b2.dominator_depth() {
                b2 = b2.dominator();
            } else {
                b1 = b1.dominator();
            }
        }
        b1
    }

    pub unsafe fn print(&self) {
        rt::object!(t = StdoutStream::construct());
        shl::<_, 2>(shl_3(t, self.p()), Ptr::new(rt::literal(b"\n\0")));
    }
}

pub unsafe fn print_basic_block(os: Ptr<ostream>, block: Ptr<BasicBlock>) -> Ptr<ostream> {
    print_basic_block_id(print_str(os, c"id:".p()), Ptr::to(&mut block.id()));
    os
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<BasicBlock>>: op_shl(os: Self, block: Ptr<BasicBlock>) -> Self = print_basic_block);

pub unsafe fn print_basic_block_control(os: Ptr<ostream>, c: Ptr<BasicBlockControl>) -> Ptr<ostream> {
    match *c {
        BasicBlockControl::None => print_str(os, c"none".p()),
        BasicBlockControl::Goto => print_str(os, c"goto".p()),
        BasicBlockControl::Call => print_str(os, c"call".p()),
        BasicBlockControl::Branch => print_str(os, c"branch".p()),
        BasicBlockControl::Switch => print_str(os, c"switch".p()),
        BasicBlockControl::Deoptimize => print_str(os, c"deoptimize".p()),
        BasicBlockControl::TailCall => print_str(os, c"tailcall".p()),
        BasicBlockControl::Return => print_str(os, c"return".p()),
        BasicBlockControl::Throw => print_str(os, c"throw".p()),
    }
}

pub unsafe fn print_basic_block_id(os: Ptr<ostream>, id: Ptr<BasicBlockId>) -> Ptr<ostream> {
    os.shl_usize(id.to_size())
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<BasicBlockId>>: op_shl(os: Self, id: Ptr<BasicBlockId>) -> Self = print_basic_block_id);

impl Schedule {
    pub unsafe fn construct(&self, zone: Ptr<Zone>, node_count_hint: usize) {
        self.m().zone = zone;
        self.m().all_blocks = BasicBlockVector::new(zone);
        self.m().nodeid_to_block = BasicBlockVector::new(zone);
        self.m().rpo_order = BasicBlockVector::new(zone);
        self.m().start = self.new_basic_block();
        self.m().end = self.new_basic_block();
        self.nodeid_to_block.reserve(node_count_hint);
    }

    /// Return the block which contains {node}, if any.
    pub unsafe fn block(&self, node: Ptr<Node>) -> Ptr<BasicBlock> {
        if node.id() < self.nodeid_to_block.size() as u32 {
            return *self.nodeid_to_block.index(node.id() as usize);
        }
        Ptr::null()
    }

    pub unsafe fn is_scheduled(&self, node: Ptr<Node>) -> bool {
        if node.id() as usize >= self.nodeid_to_block.size() {
            return false;
        }
        !(*self.nodeid_to_block.index_mut(node.id() as usize)).is_null()
    }

    // DCHECK(block_id.to_size() < all_blocks.size());
    pub unsafe fn get_block_by_id(&self, block_id: BasicBlockId) -> Ptr<BasicBlock> {
        *self.all_blocks.index_mut(block_id.to_size())
    }

    pub unsafe fn clear_block_by_id(&self, block_id: BasicBlockId) {
        // DCHECK(block_id.to_size() < all_blocks.size());
        *self.all_blocks.index_mut(block_id.to_size()).m() = Ptr::null();
    }

    /// Check if nodes {a} and {b} are in the same block.
    pub unsafe fn same_basic_block(&self, a: Ptr<Node>, b: Ptr<Node>) -> bool {
        let block = self.block(a);
        !block.is_null() && block == self.block(b)
    }

    /// BasicBlock building: create a new block.
    pub unsafe fn new_basic_block(&self) -> Ptr<BasicBlock> {
        let block = self.zone.make_basic_block(self.zone, BasicBlockId::from_size(self.all_blocks.size()));
        self.all_blocks.push_back_copy(block.p());
        block
    }

    /// BasicBlock building: records that a node will later be added to a block but
    /// doesn't actually add the node to the block.
    pub unsafe fn plan_node(&self, block: Ptr<BasicBlock>, node: Ptr<Node>) {
        if V8_FLAGS.trace_turbo_scheduler.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl::<_, 2>(
                shl_3::<_, Ptr<BasicBlockId>>(
                    shl::<_, 23>(
                        shl_4(
                            shl::<_, 2>(
                                shl_2(shl::<_, 11>(t, Ptr::new(rt::literal(b"Planning #\0"))), node.id()),
                                Ptr::new(rt::literal(b":\0")),
                            ),
                            node.op().mnemonic(),
                        ),
                        Ptr::new(rt::literal(b" for future add to id:\0")),
                    ),
                    Ptr::to(&mut block.id()),
                ),
                Ptr::new(rt::literal(b"\n\0")),
            );
        }
        rt::dcheck!(self.block(node).is_null());
        self.set_block_for_node(block, node);
    }

    /// BasicBlock building: add a node to the end of the block.
    pub unsafe fn add_node(&self, block: Ptr<BasicBlock>, node: Ptr<Node>) {
        if V8_FLAGS.trace_turbo_scheduler.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl::<_, 2>(
                shl_3::<_, Ptr<BasicBlockId>>(
                    shl::<_, 8>(
                        shl_4(
                            shl::<_, 2>(
                                shl_2(shl::<_, 9>(t, Ptr::new(rt::literal(b"Adding #\0"))), node.id()),
                                Ptr::new(rt::literal(b":\0")),
                            ),
                            node.op().mnemonic(),
                        ),
                        Ptr::new(rt::literal(b" to id:\0")),
                    ),
                    Ptr::to(&mut block.id()),
                ),
                Ptr::new(rt::literal(b"\n\0")),
            );
        }
        rt::dcheck!(self.block(node).is_null() || self.block(node) == block);
        block.add_node(node);
        self.set_block_for_node(block, node);
    }

    /// BasicBlock building: add a goto to the end of {block}.
    pub unsafe fn add_goto(&self, block: Ptr<BasicBlock>, succ: Ptr<BasicBlock>) {
        let _cmp = matches!(block.control(), BasicBlockControl::None);
        rt::check!(_cmp, v8_fatal, c"BasicBlock::kNone == block->control()");
        block.set_control(BasicBlockControl::Goto);
        self.add_successor(block, succ);
    }

    /// BasicBlock building: add a call at the end of {block}.
    pub unsafe fn add_call(
        &self,
        block: Ptr<BasicBlock>,
        call: Ptr<Node>,
        success_block: Ptr<BasicBlock>,
        exception_block: Ptr<BasicBlock>,
    ) {
        let _cmp = matches!(block.control(), BasicBlockControl::None);
        rt::check!(_cmp, v8_fatal, c"BasicBlock::kNone == block->control()");
        // DCHECK(IsPotentiallyThrowingCall(call->opcode()));
        block.set_control(BasicBlockControl::Call);
        self.add_successor(block, success_block);
        self.add_successor(block, exception_block);
        self.set_control_input(block, call);
    }

    /// BasicBlock building: add a branch at the end of {block}.
    pub unsafe fn add_branch(
        &self,
        block: Ptr<BasicBlock>,
        branch: Ptr<Node>,
        tblock: Ptr<BasicBlock>,
        fblock: Ptr<BasicBlock>,
    ) {
        let _cmp = matches!(block.control(), BasicBlockControl::None);
        rt::check!(_cmp, v8_fatal, c"BasicBlock::kNone == block->control()");
        rt::dcheck!(matches!(branch.opcode(), IrOpcodeValue::Branch));
        block.set_control(BasicBlockControl::Branch);
        self.add_successor(block, tblock);
        self.add_successor(block, fblock);
        self.set_control_input(block, branch);
    }

    /// BasicBlock building: add a switch at the end of {block}.
    pub unsafe fn add_switch(
        &self,
        block: Ptr<BasicBlock>,
        sw: Ptr<Node>,
        succ_blocks: Ptr<Ptr<BasicBlock>>,
        succ_count: usize,
    ) {
        let _cmp = matches!(block.control(), BasicBlockControl::None);
        rt::check!(_cmp, v8_fatal, c"BasicBlock::kNone == block->control()");
        rt::dcheck!(matches!(sw.opcode(), IrOpcodeValue::Switch));
        block.set_control(BasicBlockControl::Switch);
        for index in 0..succ_count {
            self.add_successor(block, *succ_blocks.add(index));
        }
        self.set_control_input(block, sw);
    }

    /// BasicBlock building: add a tailcall at the end of {block}.
    pub unsafe fn add_tail_call(&self, block: Ptr<BasicBlock>, input: Ptr<Node>) {
        let _cmp = matches!(block.control(), BasicBlockControl::None);
        rt::check!(_cmp, v8_fatal, c"BasicBlock::kNone == block->control()");
        block.set_control(BasicBlockControl::TailCall);
        self.set_control_input(block, input);
        if block != self.end() {
            self.add_successor(block, self.end());
        }
    }

    /// BasicBlock building: add a return at the end of {block}.
    pub unsafe fn add_return(&self, block: Ptr<BasicBlock>, input: Ptr<Node>) {
        let _cmp = matches!(block.control(), BasicBlockControl::None);
        rt::check!(_cmp, v8_fatal, c"BasicBlock::kNone == block->control()");
        block.set_control(BasicBlockControl::Return);
        self.set_control_input(block, input);
        if block != self.end() {
            self.add_successor(block, self.end());
        }
    }

    /// BasicBlock building: add a deoptimize at the end of {block}.
    pub unsafe fn add_deoptimize(&self, block: Ptr<BasicBlock>, input: Ptr<Node>) {
        let _cmp = matches!(block.control(), BasicBlockControl::None);
        rt::check!(_cmp, v8_fatal, c"BasicBlock::kNone == block->control()");
        block.set_control(BasicBlockControl::Deoptimize);
        self.set_control_input(block, input);
        if block != self.end() {
            self.add_successor(block, self.end());
        }
    }

    /// BasicBlock building: add a throw at the end of {block}.
    pub unsafe fn add_throw(&self, block: Ptr<BasicBlock>, input: Ptr<Node>) {
        let _cmp = matches!(block.control(), BasicBlockControl::None);
        rt::check!(_cmp, v8_fatal, c"BasicBlock::kNone == block->control()");
        block.set_control(BasicBlockControl::Throw);
        self.set_control_input(block, input);
        if block != self.end() {
            self.add_successor(block, self.end());
        }
    }

    /// BasicBlock mutation: insert a branch into the end of {block}.
    pub unsafe fn insert_branch(
        &self,
        block: Ptr<BasicBlock>,
        end: Ptr<BasicBlock>,
        branch: Ptr<Node>,
        tblock: Ptr<BasicBlock>,
        fblock: Ptr<BasicBlock>,
    ) {
        let _cmp = !matches!(block.control(), BasicBlockControl::None);
        rt::check!(_cmp, v8_fatal, c"BasicBlock::kNone != block->control()");
        let _cmp = matches!(end.control(), BasicBlockControl::None);
        rt::check!(_cmp, v8_fatal, c"BasicBlock::kNone == end->control()");
        end.set_control(block.control());
        block.set_control(BasicBlockControl::Branch);
        self.move_successors(block, end);
        self.add_successor(block, tblock);
        self.add_successor(block, fblock);
        if !block.control_input().is_null() {
            self.set_control_input(end, block.control_input());
        }
        self.set_control_input(block, branch);
    }

    /// BasicBlock mutation: insert a switch into the end of {block}.
    pub unsafe fn insert_switch(
        &self,
        block: Ptr<BasicBlock>,
        end: Ptr<BasicBlock>,
        sw: Ptr<Node>,
        succ_blocks: Ptr<Ptr<BasicBlock>>,
        succ_count: usize,
    ) {
        let _cmp = !matches!(block.control(), BasicBlockControl::None);
        rt::check!(_cmp, v8_fatal, c"BasicBlock::kNone != block->control()");
        let _cmp = matches!(end.control(), BasicBlockControl::None);
        rt::check!(_cmp, v8_fatal, c"BasicBlock::kNone == end->control()");
        end.set_control(block.control());
        block.set_control(BasicBlockControl::Switch);
        self.move_successors(block, end);
        for index in 0..succ_count {
            self.add_successor(block, *succ_blocks.add(index));
        }
        if !block.control_input().is_null() {
            self.set_control_input(end, block.control_input());
        }
        self.set_control_input(block, sw);
    }

    /// For CSA/Torque: Ensure properties of the CFG assumed by further stages.
    pub unsafe fn ensure_cfg_well_formedness(&self) {
        // Ensure there are no critical edges.
        for block in rt::values(self.all_blocks.begin_mut(), self.all_blocks.end_mut()) {
            if block.predecessor_count() > 1 {
                if block != self.end {
                    self.ensure_split_edge_form(block);
                }
            }
        }
        self.eliminate_redundant_phi_nodes();
    }

    /// For CSA/Torque: Eliminates unnecessary phi nodes, including phis with a
    /// single input. The latter is necessary to ensure the property required for
    /// SSA deconstruction that the target block of a control flow split has no
    /// phis.
    pub unsafe fn eliminate_redundant_phi_nodes(&self) {
        // Ensure that useless phi nodes that only have a single input, identical
        // inputs, or are a self-referential loop phi,
        // -- which can happen with the automatically generated code in the CSA and
        // torque -- are pruned.
        // Since we have strucured control flow, this is enough to minimize the number
        // of phi nodes.
        let mut reached_fixed_point = false;
        while !reached_fixed_point {
            reached_fixed_point = true;
            for block in rt::values(self.all_blocks.begin_mut(), self.all_blocks.end_mut()) {
                let predecessor_count = block.predecessor_count() as i32;
                let mut node_pos: usize = 0;
                while node_pos < block.node_count() {
                    'next: {
                        let node = block.node_at(node_pos);
                        if matches!(node.opcode(), IrOpcodeValue::Phi) {
                            let first_input = node.input_at(0);
                            let mut inputs_equal = true;
                            for i in 1..predecessor_count {
                                let input = node.input_at(i);
                                if input != first_input && input != node {
                                    inputs_equal = false;
                                    break;
                                }
                            }
                            if !inputs_equal {
                                break 'next;
                            }
                            node.replace_uses(first_input);
                            node.kill();
                            block.remove_node(block.begin_mut().add(node_pos));
                            node_pos = node_pos.wrapping_sub(1);
                            reached_fixed_point = false;
                        }
                    }
                    node_pos = node_pos.wrapping_add(1);
                }
            }
        }
    }

    /// Ensure split-edge form for a hand-assembled schedule.
    pub unsafe fn ensure_split_edge_form(&self, block: Ptr<BasicBlock>) {}

    /// Move Phi operands to newly created merger blocks
    pub unsafe fn move_phis(&self, from: Ptr<BasicBlock>, to: Ptr<BasicBlock>) {
        let mut i: usize = 0;
        while i < from.node_count() {
            let node = from.node_at(i);
            if matches!(node.opcode(), IrOpcodeValue::Phi) {
                to.add_node(node);
                from.remove_node(from.begin_mut().add(i));
                // DCHECK_EQ(nodeid_to_block[node->id()], from);
                *self.nodeid_to_block.index_mut(node.id() as usize).m() = to;
            } else {
                i += 1;
            }
        }
    }

    /// Copy deferred block markers down as far as possible
    pub unsafe fn propagate_deferred_mark(&self) {
        // Push forward the deferred block marks through newly inserted blocks and
        // other improperly marked blocks until a fixed point is reached.
        // TODO(danno): optimize the propagation
        let mut done = false;
        while !done {
            done = true;
            for block in rt::values(self.all_blocks.begin_mut(), self.all_blocks.end_mut()) {
                if !block.deferred() {
                    let mut deferred = block.predecessor_count() > 0;
                    let range = block.predecessors_mut();
                    for pred in rt::values(range.begin_mut(), range.end_mut()) {
                        if !pred.deferred() && pred.rpo_number() < block.rpo_number() {
                            deferred = false;
                        }
                    }
                    if deferred {
                        block.set_deferred(true);
                        done = false;
                    }
                }
            }
        }
    }

    pub unsafe fn add_successor(&self, block: Ptr<BasicBlock>, succ: Ptr<BasicBlock>) {
        block.add_successor(succ);
        succ.add_predecessor(block);
    }

    pub unsafe fn move_successors(&self, from: Ptr<BasicBlock>, to: Ptr<BasicBlock>) {
        let range = from.successors_mut();
        for successor in rt::values(range.begin_mut(), range.end_mut()) {
            to.add_successor(successor);
            let range_2 = successor.predecessors_mut();
            for predecessor in rt::each(range_2.begin_mut(), range_2.end_mut()) {
                if *predecessor == from {
                    *predecessor.m() = to;
                }
            }
        }
        from.clear_successors();
    }

    pub unsafe fn set_control_input(&self, block: Ptr<BasicBlock>, node: Ptr<Node>) {
        block.set_control_input(node);
        self.set_block_for_node(block, node);
    }

    pub unsafe fn set_block_for_node(&self, block: Ptr<BasicBlock>, node: Ptr<Node>) {
        if node.id() as usize >= self.nodeid_to_block.size() {
            self.nodeid_to_block.resize_usize(node.id().wrapping_add(1) as usize);
        }
        *self.nodeid_to_block.index_mut(node.id() as usize).m() = block;
    }
}

pub unsafe fn print_schedule(os: Ptr<ostream>, s: Ptr<Schedule>) -> Ptr<ostream> {
    let range: Ptr<BasicBlockVector> = if s.rpo_block_count() == 0 { s.all_blocks() } else { s.rpo_order() };
    for block in rt::values(range.begin(), range.end()) {
        if block.is_null() {
            continue;
        }
        print_basic_block_id(
            print_str(print_str(os, c"--- BLOCK B".p()).shl_i32(block.rpo_number()), c" id".p()),
            Ptr::to(&mut block.id()),
        );
        if block.deferred() {
            print_str(os, c" (deferred)".p());
        }
        if block.predecessor_count() != 0 {
            print_str(os, c" <- ".p());
        }
        let mut comma = false;
        let range_2 = block.predecessors_mut();
        for at_2 in rt::each(range_2.begin_mut(), range_2.end_mut()) {
            let predecessor = *at_2;
            if comma {
                print_str(os, c", ".p());
            }
            comma = true;
            print_str(os, c"B".p()).shl_i32(predecessor.rpo_number());
        }
        print_str(os, c" ---\n".p());
        for node in rt::values(block.begin_mut(), block.end_mut()) {
            print_node_ostream(print_str(os, c"  ".p()), node);
            if NodeProperties::is_typed(node) {
                print_type(print_str(os, c" : ".p()), NodeProperties::get_type(node));
            }
            print_str(os, c"\n".p());
        }
        let control = block.control();
        if !matches!(control, BasicBlockControl::None) {
            print_str(os, c"  ".p());
            if !block.control_input().is_null() {
                print_node_ostream(os, block.control_input());
            } else {
                print_str(os, c"Goto".p());
            }
            print_str(os, c" -> ".p());
            comma = false;
            let range_3 = block.successors_mut();
            for at_4 in rt::each(range_3.begin_mut(), range_3.end_mut()) {
                let successor = *at_4;
                if comma {
                    print_str(os, c", ".p());
                }
                comma = true;
                print_str(os, c"B".p()).shl_i32(successor.rpo_number());
            }
            print_str(os, c"\n".p());
        }
    }
    os
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<Schedule>>: op_shl(os: Self, s: Ptr<Schedule>) -> Self = print_schedule);

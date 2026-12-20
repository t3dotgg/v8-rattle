// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/schedule.cc, src/compiler/schedule.h

use crate::lib::ostream::{basic_ostream, print_str, shl, shl_2, shl_3, shl_4};
use crate::lib::string::CharTraitsI8;
use crate::src::base::address_region::PrintOpcode;
use crate::src::base::logging::v8_fatal;
use crate::src::base::small_vector::{Begin, End};
use crate::src::compiler::node::{Node, print_node_ostream};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_types::print_type;
use crate::src::copies::base::logging::{cmp_eq_impl_basic_block_control, cmp_ne_impl_basic_block_control};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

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
    pub dominator: *mut BasicBlock,
    /// Link to next block in special RPO order.
    pub rpo_next: *mut BasicBlock,
    /// Pointer to dominating loop header basic block,
    pub loop_header: *mut BasicBlock,
    /// nullptr if none. For loop headers, this points to
    /// enclosing loop header.
    /// end of the loop, if this block is a loop header.
    pub loop_end: *mut BasicBlock,
    /// loop nesting, 0 is top-level
    pub loop_depth: i32,
    /// Control at the end of the block.
    pub control: BasicBlockControl,
    /// Input value for control.
    pub control_input: *mut Node,
    /// nodes of this block in forward order.
    pub nodes: ZoneVector<*mut Node>,
    pub successors: ZoneVector<*mut BasicBlock>,
    pub predecessors: ZoneVector<*mut BasicBlock>,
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
    pub unsafe fn id(this: *const Self) -> BasicBlockId { (*this).id }

    /// Predecessors.
    #[inline]
    pub unsafe fn predecessors(this: *mut Self) -> *mut ZoneVector<*mut Self> { &raw mut (*this).predecessors }

    #[inline]
    pub unsafe fn predecessors_const(this: *const Self) -> *const ZoneVector<*mut Self> {
        &raw const (*this).predecessors
    }

    #[inline]
    pub unsafe fn predecessor_count(this: *const Self) -> usize {
        ZoneVector::<*mut Self>::size(&raw const (*this).predecessors)
    }

    #[inline]
    pub unsafe fn predecessor_at(this: *mut Self, index: usize) -> *mut Self {
        *ZoneVector::<*mut Self>::index(&raw mut (*this).predecessors, index)
    }

    #[inline]
    pub unsafe fn clear_predecessors(this: *mut Self) { ZoneVector::<*mut Self>::clear(&raw mut (*this).predecessors); }

    /// Successors.
    #[inline]
    pub unsafe fn successors(this: *mut Self) -> *mut ZoneVector<*mut Self> { &raw mut (*this).successors }

    #[inline]
    pub unsafe fn successors_const(this: *const Self) -> *const ZoneVector<*mut Self> { &raw const (*this).successors }

    #[inline]
    pub unsafe fn successor_count(this: *const Self) -> usize {
        ZoneVector::<*mut Self>::size(&raw const (*this).successors)
    }

    #[inline]
    pub unsafe fn successor_at(this: *mut Self, index: usize) -> *mut Self {
        *ZoneVector::<*mut Self>::index(&raw mut (*this).successors, index)
    }

    #[inline]
    pub unsafe fn clear_successors(this: *mut Self) { ZoneVector::<*mut Self>::clear(&raw mut (*this).successors); }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { ZoneVector::<*mut Node>::empty(&raw const (*this).nodes) }

    #[inline]
    pub unsafe fn node_at(this: *mut Self, index: usize) -> *mut Node {
        *ZoneVector::<*mut Node>::index(&raw mut (*this).nodes, index)
    }

    #[inline]
    pub unsafe fn node_count(this: *const Self) -> usize { ZoneVector::<*mut Node>::size(&raw const (*this).nodes) }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut *mut Node { ZoneVector::<*mut Node>::front(&raw mut (*this).nodes) }

    #[inline]
    pub unsafe fn front_const(this: *const Self) -> *const *mut Node {
        ZoneVector::<*mut Node>::front_const(&raw const (*this).nodes)
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Node { ZoneVector::<*mut Node>::begin(&raw mut (*this).nodes) }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Node { ZoneVector::<*mut Node>::end(&raw mut (*this).nodes) }

    #[inline]
    pub unsafe fn remove_node(this: *mut Self, it: *mut *mut Node) {
        ZoneVector::<*mut Node>::erase(&raw mut (*this).nodes, it);
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> *const *mut Node {
        ZoneVector::<*mut Node>::begin_const(&raw const (*this).nodes)
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> *const *mut Node {
        ZoneVector::<*mut Node>::end_const(&raw const (*this).nodes)
    }

    /// Accessors.
    #[inline]
    pub unsafe fn control(this: *const Self) -> BasicBlockControl { (*this).control }

    #[inline]
    pub unsafe fn control_input(this: *const Self) -> *mut Node { (*this).control_input }

    #[inline]
    pub unsafe fn deferred(this: *const Self) -> bool { (*this).deferred }

    #[inline]
    pub unsafe fn set_deferred(this: *mut Self, deferred: bool) { (*this).deferred = deferred; }

    #[inline]
    pub unsafe fn dominator_depth(this: *const Self) -> i32 { (*this).dominator_depth }

    #[inline]
    pub unsafe fn set_dominator_depth(this: *mut Self, depth: i32) { (*this).dominator_depth = depth; }

    #[inline]
    pub unsafe fn dominator(this: *const Self) -> *mut Self { (*this).dominator }

    #[inline]
    pub unsafe fn set_dominator(this: *mut Self, dominator: *mut Self) { (*this).dominator = dominator; }

    #[inline]
    pub unsafe fn rpo_next(this: *const Self) -> *mut Self { (*this).rpo_next }

    #[inline]
    pub unsafe fn set_rpo_next(this: *mut Self, rpo_next: *mut Self) { (*this).rpo_next = rpo_next; }

    #[inline]
    pub unsafe fn loop_header(this: *const Self) -> *mut Self { (*this).loop_header }

    #[inline]
    pub unsafe fn loop_end(this: *const Self) -> *mut Self { (*this).loop_end }

    #[inline]
    pub unsafe fn loop_depth(this: *const Self) -> i32 { (*this).loop_depth }

    #[inline]
    pub unsafe fn loop_number(this: *const Self) -> i32 { (*this).loop_number }

    #[inline]
    pub unsafe fn set_loop_number(this: *mut Self, loop_number: i32) { (*this).loop_number = loop_number; }

    #[inline]
    pub unsafe fn rpo_number(this: *const Self) -> i32 { (*this).rpo_number }

    #[inline]
    pub unsafe fn nodes(this: *mut Self) -> *mut ZoneVector<*mut Node> { &raw mut (*this).nodes }

    /// Loop membership helpers.
    #[inline]
    pub unsafe fn is_loop_header(this: *const Self) -> bool { !(*this).loop_end.is_null() }
}

impl Begin<*const BasicBlock, *const *mut Node> for BasicBlock {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *const *mut Node { BasicBlock::begin_const(this) }
}

impl End<*const BasicBlock, *const *mut Node> for BasicBlock {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *const *mut Node { BasicBlock::end_const(this) }
}

/// A schedule represents the result of assigning nodes to basic blocks
/// and ordering them within basic blocks. Prior to computing a schedule,
/// a graph has no notion of control flow ordering other than that induced
/// by the graph's dependencies. A schedule is required to generate code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Schedule {
    pub zone: *mut Zone,
    /// All basic blocks in the schedule.
    pub all_blocks: ZoneVector<*mut BasicBlock>,
    /// Map from node to containing block.
    pub nodeid_to_block: ZoneVector<*mut BasicBlock>,
    /// Reverse-post-order block list.
    pub rpo_order: ZoneVector<*mut BasicBlock>,
    pub start: *mut BasicBlock,
    pub end: *mut BasicBlock,
}

impl Schedule {
    #[inline]
    pub unsafe fn basic_block_count(this: *const Self) -> usize {
        ZoneVector::<*mut BasicBlock>::size(&raw const (*this).all_blocks)
    }

    #[inline]
    pub unsafe fn rpo_block_count(this: *const Self) -> usize {
        ZoneVector::<*mut BasicBlock>::size(&raw const (*this).rpo_order)
    }

    /// Exposed publicly for testing only.
    #[inline]
    pub unsafe fn add_successor_for_testing(this: *mut Self, block: *mut BasicBlock, succ: *mut BasicBlock) {
        Self::add_successor(this, block, succ);
    }

    #[inline]
    pub unsafe fn all_blocks(this: *const Self) -> *const ZoneVector<*mut BasicBlock> { &raw const (*this).all_blocks }

    #[inline]
    pub unsafe fn rpo_order(this: *mut Self) -> *mut ZoneVector<*mut BasicBlock> { &raw mut (*this).rpo_order }

    #[inline]
    pub unsafe fn rpo_order_const(this: *const Self) -> *const ZoneVector<*mut BasicBlock> {
        &raw const (*this).rpo_order
    }

    #[inline]
    pub unsafe fn start(this: *mut Self) -> *mut BasicBlock { (*this).start }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut BasicBlock { (*this).end }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }
}

impl BasicBlock {
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone, id: BasicBlockId) {
        (*this).loop_number = -1;
        (*this).rpo_number = -1;
        (*this).deferred = false;
        (*this).dominator_depth = -1;
        (*this).dominator = std::ptr::null_mut::<Self>();
        (*this).rpo_next = std::ptr::null_mut::<Self>();
        (*this).loop_header = std::ptr::null_mut::<Self>();
        (*this).loop_end = std::ptr::null_mut::<Self>();
        (*this).loop_depth = 0;
        (*this).control = BasicBlockControl::None;
        (*this).control_input = std::ptr::null_mut::<Node>();
        (*this).nodes = ZoneVector::<*mut Node>::new(zone);
        (*this).successors = ZoneVector::<*mut Self>::new(zone);
        (*this).predecessors = ZoneVector::<*mut Self>::new(zone);
        (*this).id = id;
    }

    pub unsafe fn loop_contains(this: *const Self, block: *mut Self) -> bool {
        // RPO numbers must be initialized.
        if (*this).loop_end.is_null() {
            // This is not a loop.
            return false;
        }
        (*block).rpo_number >= (*this).rpo_number && (*block).rpo_number < (*(*this).loop_end).rpo_number
    }

    pub unsafe fn add_successor(this: *mut Self, successor: *mut Self) {
        ZoneVector::<*mut Self>::push_back(&raw mut (*this).successors, &raw const successor);
    }

    pub unsafe fn add_predecessor(this: *mut Self, predecessor: *mut Self) {
        ZoneVector::<*mut Self>::push_back(&raw mut (*this).predecessors, &raw const predecessor);
    }

    pub unsafe fn remove_predecessor(this: *mut Self, index: usize) {
        ZoneVector::<*mut Self>::erase(
            &raw mut (*this).predecessors,
            ZoneVector::<*mut Self>::begin(&raw mut (*this).predecessors).add(index),
        );
    }

    pub unsafe fn add_node(this: *mut Self, node: *mut Node) {
        ZoneVector::<*mut Node>::push_back(&raw mut (*this).nodes, &raw const node);
    }

    pub unsafe fn set_control(this: *mut Self, control: BasicBlockControl) { (*this).control = control; }

    pub unsafe fn set_control_input(this: *mut Self, control_input: *mut Node) {
        if !ZoneVector::<*mut Node>::empty(&raw const (*this).nodes)
            && control_input == *ZoneVector::<*mut Node>::back(&raw mut (*this).nodes)
        {
            ZoneVector::<*mut Node>::pop_back(&raw mut (*this).nodes);
        }
        (*this).control_input = control_input;
    }

    pub unsafe fn set_loop_depth(this: *mut Self, loop_depth: i32) { (*this).loop_depth = loop_depth; }

    pub unsafe fn set_rpo_number(this: *mut Self, rpo_number: i32) { (*this).rpo_number = rpo_number; }

    pub unsafe fn set_loop_end(this: *mut Self, loop_end: *mut Self) { (*this).loop_end = loop_end; }

    pub unsafe fn set_loop_header(this: *mut Self, loop_header: *mut Self) { (*this).loop_header = loop_header; }

    /// Trim basic block to end at {new_end}.
    pub unsafe fn trim_nodes(this: *mut Self, new_end: *mut *mut Node) {
        ZoneVector::<*mut Node>::erase_with_last(&raw mut (*this).nodes, new_end, Self::end(this));
    }

    pub unsafe fn reset_rpo_info(this: *mut Self) {
        (*this).loop_number = -1;
        (*this).rpo_number = -1;
        (*this).dominator_depth = -1;
        (*this).dominator = std::ptr::null_mut::<Self>();
        (*this).rpo_next = std::ptr::null_mut::<Self>();
        (*this).loop_header = std::ptr::null_mut::<Self>();
        (*this).loop_end = std::ptr::null_mut::<Self>();
        (*this).loop_depth = 0;
    }

    /// Computes the immediate common dominator of {b1} and {b2}. The worst time
    /// complexity is O(N) where N is the height of the dominator tree.
    pub unsafe fn get_common_dominator(mut b1: *mut Self, mut b2: *mut Self) -> *mut Self {
        while b1 != b2 {
            if Self::dominator_depth(b1) < Self::dominator_depth(b2) {
                b2 = Self::dominator(b2);
            } else {
                b1 = Self::dominator(b1);
            }
        }
        b1
    }

    pub unsafe fn print(this: *mut Self) {
        {
            rt::temp!(t, StdoutStream);
            StdoutStream::construct(t.p());
            shl::<StdoutStream, 2>(shl_4::<StdoutStream, *const Self>(t.live(), this), rt::literal(b"\n\0"));
        }
    }
}

pub unsafe fn print_basic_block(os: *mut basic_ostream, block: *const BasicBlock) -> *mut basic_ostream {
    print_basic_block_id(print_str(os, c"id:".as_ptr()), &BasicBlock::id(block));
    os
}

impl PrintOpcode<*const BasicBlock> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, block: *const BasicBlock) -> Self { print_basic_block(os, block) }
}

pub unsafe fn print_basic_block_control(os: *mut basic_ostream, c: *const BasicBlockControl) -> *mut basic_ostream {
    match *c {
        BasicBlockControl::None => print_str(os, c"none".as_ptr()),
        BasicBlockControl::Goto => print_str(os, c"goto".as_ptr()),
        BasicBlockControl::Call => print_str(os, c"call".as_ptr()),
        BasicBlockControl::Branch => print_str(os, c"branch".as_ptr()),
        BasicBlockControl::Switch => print_str(os, c"switch".as_ptr()),
        BasicBlockControl::Deoptimize => print_str(os, c"deoptimize".as_ptr()),
        BasicBlockControl::TailCall => print_str(os, c"tailcall".as_ptr()),
        BasicBlockControl::Return => print_str(os, c"return".as_ptr()),
        BasicBlockControl::Throw => print_str(os, c"throw".as_ptr()),
    }
}

pub unsafe fn print_basic_block_id(os: *mut basic_ostream, id: *const BasicBlockId) -> *mut basic_ostream {
    basic_ostream::shl_usize(os, (*id).to_size())
}

impl PrintOpcode<*const BasicBlockId> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, id: *const BasicBlockId) -> Self { print_basic_block_id(os, id) }
}

impl Schedule {
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone, node_count_hint: usize) {
        (*this).zone = zone;
        (*this).all_blocks = ZoneVector::<*mut BasicBlock>::new(zone);
        (*this).nodeid_to_block = ZoneVector::<*mut BasicBlock>::new(zone);
        (*this).rpo_order = ZoneVector::<*mut BasicBlock>::new(zone);
        (*this).start = Self::new_basic_block(this);
        (*this).end = Self::new_basic_block(this);
        ZoneVector::<*mut BasicBlock>::reserve(&raw mut (*this).nodeid_to_block, node_count_hint);
    }

    /// Return the block which contains {node}, if any.
    pub unsafe fn block(this: *const Self, node: *mut Node) -> *mut BasicBlock {
        if Node::id(node) < ZoneVector::<*mut BasicBlock>::size(&raw const (*this).nodeid_to_block) as u32 {
            return *ZoneVector::<*mut BasicBlock>::index_const(
                &raw const (*this).nodeid_to_block,
                Node::id(node) as usize,
            );
        }
        std::ptr::null_mut::<BasicBlock>()
    }

    pub unsafe fn is_scheduled(this: *mut Self, node: *mut Node) -> bool {
        if Node::id(node) as usize >= ZoneVector::<*mut BasicBlock>::size(&raw const (*this).nodeid_to_block) {
            return false;
        }
        !(*ZoneVector::<*mut BasicBlock>::index(&raw mut (*this).nodeid_to_block, Node::id(node) as usize)).is_null()
    }

    pub unsafe fn get_block_by_id(this: *mut Self, block_id: BasicBlockId) -> *mut BasicBlock {
        *ZoneVector::<*mut BasicBlock>::index(&raw mut (*this).all_blocks, block_id.to_size())
    }

    pub unsafe fn clear_block_by_id(this: *mut Self, block_id: BasicBlockId) {
        *ZoneVector::<*mut BasicBlock>::index(&raw mut (*this).all_blocks, block_id.to_size()) =
            std::ptr::null_mut::<BasicBlock>();
    }

    /// Check if nodes {a} and {b} are in the same block.
    pub unsafe fn same_basic_block(this: *const Self, a: *mut Node, b: *mut Node) -> bool {
        let block = Self::block(this, a);
        !block.is_null() && block == Self::block(this, b)
    }

    /// BasicBlock building: create a new block.
    pub unsafe fn new_basic_block(this: *mut Self) -> *mut BasicBlock {
        let block = Zone::make_basic_block(
            (*this).zone,
            (*this).zone,
            BasicBlockId::from_size(ZoneVector::<*mut BasicBlock>::size(&raw const (*this).all_blocks)),
        );
        ZoneVector::<*mut BasicBlock>::push_back(&raw mut (*this).all_blocks, &raw const block);
        block
    }

    /// BasicBlock building: records that a node will later be added to a block but
    /// doesn't actually add the node to the block.
    pub unsafe fn plan_node(this: *mut Self, block: *mut BasicBlock, node: *mut Node) {
        if (*V8_FLAGS.p()).trace_turbo_scheduler.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                shl::<StdoutStream, 2>(
                    shl_4::<StdoutStream, *const BasicBlockId>(
                        shl::<StdoutStream, 23>(
                            shl_2::<StdoutStream, *const i8, CharTraitsI8>(
                                shl::<StdoutStream, 2>(
                                    shl_3::<StdoutStream, u32>(
                                        shl::<StdoutStream, 11>(t.live(), rt::literal(b"Planning #\0")),
                                        Node::id(node),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                Operator::mnemonic(Node::op(node)),
                            ),
                            rt::literal(b" for future add to id:\0"),
                        ),
                        &BasicBlock::id(block),
                    ),
                    rt::literal(b"\n\0"),
                );
            }
        }
        Self::set_block_for_node(this, block, node);
    }

    /// BasicBlock building: add a node to the end of the block.
    pub unsafe fn add_node(this: *mut Self, block: *mut BasicBlock, node: *mut Node) {
        if (*V8_FLAGS.p()).trace_turbo_scheduler.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                shl::<StdoutStream, 2>(
                    shl_4::<StdoutStream, *const BasicBlockId>(
                        shl::<StdoutStream, 8>(
                            shl_2::<StdoutStream, *const i8, CharTraitsI8>(
                                shl::<StdoutStream, 2>(
                                    shl_3::<StdoutStream, u32>(
                                        shl::<StdoutStream, 9>(t.live(), rt::literal(b"Adding #\0")),
                                        Node::id(node),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                Operator::mnemonic(Node::op(node)),
                            ),
                            rt::literal(b" to id:\0"),
                        ),
                        &BasicBlock::id(block),
                    ),
                    rt::literal(b"\n\0"),
                );
            }
        }
        BasicBlock::add_node(block, node);
        Self::set_block_for_node(this, block, node);
    }

    /// BasicBlock building: add a goto to the end of {block}.
    pub unsafe fn add_goto(this: *mut Self, block: *mut BasicBlock, succ: *mut BasicBlock) {
        let _cmp = cmp_eq_impl_basic_block_control(BasicBlockControl::None, BasicBlock::control(block));
        rt::check!(_cmp, v8_fatal, c"BasicBlock::kNone == block->control()");
        BasicBlock::set_control(block, BasicBlockControl::Goto);
        Self::add_successor(this, block, succ);
    }

    /// BasicBlock building: add a call at the end of {block}.
    pub unsafe fn add_call(
        this: *mut Self,
        block: *mut BasicBlock,
        call: *mut Node,
        success_block: *mut BasicBlock,
        exception_block: *mut BasicBlock,
    ) {
        let _cmp = cmp_eq_impl_basic_block_control(BasicBlockControl::None, BasicBlock::control(block));
        rt::check!(_cmp, v8_fatal, c"BasicBlock::kNone == block->control()");
        BasicBlock::set_control(block, BasicBlockControl::Call);
        Self::add_successor(this, block, success_block);
        Self::add_successor(this, block, exception_block);
        Self::set_control_input(this, block, call);
    }

    /// BasicBlock building: add a branch at the end of {block}.
    pub unsafe fn add_branch(
        this: *mut Self,
        block: *mut BasicBlock,
        branch: *mut Node,
        tblock: *mut BasicBlock,
        fblock: *mut BasicBlock,
    ) {
        let _cmp = cmp_eq_impl_basic_block_control(BasicBlockControl::None, BasicBlock::control(block));
        rt::check!(_cmp, v8_fatal, c"BasicBlock::kNone == block->control()");
        BasicBlock::set_control(block, BasicBlockControl::Branch);
        Self::add_successor(this, block, tblock);
        Self::add_successor(this, block, fblock);
        Self::set_control_input(this, block, branch);
    }

    /// BasicBlock building: add a switch at the end of {block}.
    pub unsafe fn add_switch(
        this: *mut Self,
        block: *mut BasicBlock,
        sw: *mut Node,
        succ_blocks: *mut *mut BasicBlock,
        succ_count: usize,
    ) {
        let _cmp = cmp_eq_impl_basic_block_control(BasicBlockControl::None, BasicBlock::control(block));
        rt::check!(_cmp, v8_fatal, c"BasicBlock::kNone == block->control()");
        BasicBlock::set_control(block, BasicBlockControl::Switch);
        for index in 0..succ_count {
            Self::add_successor(this, block, *succ_blocks.add(index));
        }
        Self::set_control_input(this, block, sw);
    }

    /// BasicBlock building: add a tailcall at the end of {block}.
    pub unsafe fn add_tail_call(this: *mut Self, block: *mut BasicBlock, input: *mut Node) {
        let _cmp = cmp_eq_impl_basic_block_control(BasicBlockControl::None, BasicBlock::control(block));
        rt::check!(_cmp, v8_fatal, c"BasicBlock::kNone == block->control()");
        BasicBlock::set_control(block, BasicBlockControl::TailCall);
        Self::set_control_input(this, block, input);
        if block != Self::end(this) {
            Self::add_successor(this, block, Self::end(this));
        }
    }

    /// BasicBlock building: add a return at the end of {block}.
    pub unsafe fn add_return(this: *mut Self, block: *mut BasicBlock, input: *mut Node) {
        let _cmp = cmp_eq_impl_basic_block_control(BasicBlockControl::None, BasicBlock::control(block));
        rt::check!(_cmp, v8_fatal, c"BasicBlock::kNone == block->control()");
        BasicBlock::set_control(block, BasicBlockControl::Return);
        Self::set_control_input(this, block, input);
        if block != Self::end(this) {
            Self::add_successor(this, block, Self::end(this));
        }
    }

    /// BasicBlock building: add a deoptimize at the end of {block}.
    pub unsafe fn add_deoptimize(this: *mut Self, block: *mut BasicBlock, input: *mut Node) {
        let _cmp = cmp_eq_impl_basic_block_control(BasicBlockControl::None, BasicBlock::control(block));
        rt::check!(_cmp, v8_fatal, c"BasicBlock::kNone == block->control()");
        BasicBlock::set_control(block, BasicBlockControl::Deoptimize);
        Self::set_control_input(this, block, input);
        if block != Self::end(this) {
            Self::add_successor(this, block, Self::end(this));
        }
    }

    /// BasicBlock building: add a throw at the end of {block}.
    pub unsafe fn add_throw(this: *mut Self, block: *mut BasicBlock, input: *mut Node) {
        let _cmp = cmp_eq_impl_basic_block_control(BasicBlockControl::None, BasicBlock::control(block));
        rt::check!(_cmp, v8_fatal, c"BasicBlock::kNone == block->control()");
        BasicBlock::set_control(block, BasicBlockControl::Throw);
        Self::set_control_input(this, block, input);
        if block != Self::end(this) {
            Self::add_successor(this, block, Self::end(this));
        }
    }

    /// BasicBlock mutation: insert a branch into the end of {block}.
    pub unsafe fn insert_branch(
        this: *mut Self,
        block: *mut BasicBlock,
        end: *mut BasicBlock,
        branch: *mut Node,
        tblock: *mut BasicBlock,
        fblock: *mut BasicBlock,
    ) {
        let _cmp = cmp_ne_impl_basic_block_control(BasicBlockControl::None, BasicBlock::control(block));
        rt::check!(_cmp, v8_fatal, c"BasicBlock::kNone != block->control()");
        let _cmp = cmp_eq_impl_basic_block_control(BasicBlockControl::None, BasicBlock::control(end));
        rt::check!(_cmp, v8_fatal, c"BasicBlock::kNone == end->control()");
        BasicBlock::set_control(end, BasicBlock::control(block));
        BasicBlock::set_control(block, BasicBlockControl::Branch);
        Self::move_successors(this, block, end);
        Self::add_successor(this, block, tblock);
        Self::add_successor(this, block, fblock);
        if !BasicBlock::control_input(block).is_null() {
            Self::set_control_input(this, end, BasicBlock::control_input(block));
        }
        Self::set_control_input(this, block, branch);
    }

    /// BasicBlock mutation: insert a switch into the end of {block}.
    pub unsafe fn insert_switch(
        this: *mut Self,
        block: *mut BasicBlock,
        end: *mut BasicBlock,
        sw: *mut Node,
        succ_blocks: *mut *mut BasicBlock,
        succ_count: usize,
    ) {
        let _cmp = cmp_ne_impl_basic_block_control(BasicBlockControl::None, BasicBlock::control(block));
        rt::check!(_cmp, v8_fatal, c"BasicBlock::kNone != block->control()");
        let _cmp = cmp_eq_impl_basic_block_control(BasicBlockControl::None, BasicBlock::control(end));
        rt::check!(_cmp, v8_fatal, c"BasicBlock::kNone == end->control()");
        BasicBlock::set_control(end, BasicBlock::control(block));
        BasicBlock::set_control(block, BasicBlockControl::Switch);
        Self::move_successors(this, block, end);
        for index in 0..succ_count {
            Self::add_successor(this, block, *succ_blocks.add(index));
        }
        if !BasicBlock::control_input(block).is_null() {
            Self::set_control_input(this, end, BasicBlock::control_input(block));
        }
        Self::set_control_input(this, block, sw);
    }

    /// For CSA/Torque: Ensure properties of the CFG assumed by further stages.
    pub unsafe fn ensure_cfg_well_formedness(this: *mut Self) {
        // Ensure there are no critical edges.
        for block in rt::values(
            ZoneVector::<*mut BasicBlock>::begin(&raw mut (*this).all_blocks),
            ZoneVector::<*mut BasicBlock>::end(&raw mut (*this).all_blocks),
        ) {
            if BasicBlock::predecessor_count(block) > 1 {
                if block != (*this).end {
                    Self::ensure_split_edge_form(this, block);
                }
            }
        }
        Self::eliminate_redundant_phi_nodes(this);
    }

    /// For CSA/Torque: Eliminates unnecessary phi nodes, including phis with a
    /// single input. The latter is necessary to ensure the property required for
    /// SSA deconstruction that the target block of a control flow split has no
    /// phis.
    pub unsafe fn eliminate_redundant_phi_nodes(this: *mut Self) {
        // Ensure that useless phi nodes that only have a single input, identical
        // inputs, or are a self-referential loop phi,
        // -- which can happen with the automatically generated code in the CSA and
        // torque -- are pruned.
        // Since we have strucured control flow, this is enough to minimize the number
        // of phi nodes.
        let mut reached_fixed_point = false;
        while !reached_fixed_point {
            reached_fixed_point = true;
            for block in rt::values(
                ZoneVector::<*mut BasicBlock>::begin(&raw mut (*this).all_blocks),
                ZoneVector::<*mut BasicBlock>::end(&raw mut (*this).all_blocks),
            ) {
                let predecessor_count = BasicBlock::predecessor_count(block) as i32;
                let mut node_pos: usize = 0;
                while node_pos < BasicBlock::node_count(block) {
                    'next: {
                        let node = BasicBlock::node_at(block, node_pos);
                        if matches!(Node::opcode(node), IrOpcodeValue::Phi) {
                            let first_input = Node::input_at(node, 0);
                            let mut inputs_equal = true;
                            for i in 1..predecessor_count {
                                let input = Node::input_at(node, i);
                                if input != first_input && input != node {
                                    inputs_equal = false;
                                    break;
                                }
                            }
                            if !inputs_equal {
                                break 'next;
                            }
                            Node::replace_uses(node, first_input);
                            Node::kill(node);
                            BasicBlock::remove_node(block, BasicBlock::begin(block).add(node_pos));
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
    pub unsafe fn ensure_split_edge_form(this: *mut Self, block: *mut BasicBlock) {}

    /// Move Phi operands to newly created merger blocks
    pub unsafe fn move_phis(this: *mut Self, from: *mut BasicBlock, to: *mut BasicBlock) {
        let mut i: usize = 0;
        while i < BasicBlock::node_count(from) {
            let node = BasicBlock::node_at(from, i);
            if matches!(Node::opcode(node), IrOpcodeValue::Phi) {
                BasicBlock::add_node(to, node);
                BasicBlock::remove_node(from, BasicBlock::begin(from).add(i));
                *ZoneVector::<*mut BasicBlock>::index(&raw mut (*this).nodeid_to_block, Node::id(node) as usize) = to;
            } else {
                i += 1;
            }
        }
    }

    /// Copy deferred block markers down as far as possible
    pub unsafe fn propagate_deferred_mark(this: *mut Self) {
        // Push forward the deferred block marks through newly inserted blocks and
        // other improperly marked blocks until a fixed point is reached.
        // TODO(danno): optimize the propagation
        let mut done = false;
        while !done {
            done = true;
            for block in rt::values(
                ZoneVector::<*mut BasicBlock>::begin(&raw mut (*this).all_blocks),
                ZoneVector::<*mut BasicBlock>::end(&raw mut (*this).all_blocks),
            ) {
                if !BasicBlock::deferred(block) {
                    let mut deferred = BasicBlock::predecessor_count(block) > 0;
                    let range = BasicBlock::predecessors(block);
                    for pred in rt::values(
                        ZoneVector::<*mut BasicBlock>::begin(range),
                        ZoneVector::<*mut BasicBlock>::end(range),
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

    pub unsafe fn add_successor(this: *mut Self, block: *mut BasicBlock, succ: *mut BasicBlock) {
        BasicBlock::add_successor(block, succ);
        BasicBlock::add_predecessor(succ, block);
    }

    pub unsafe fn move_successors(this: *mut Self, from: *mut BasicBlock, to: *mut BasicBlock) {
        let range = BasicBlock::successors(from);
        for successor in
            rt::values(ZoneVector::<*mut BasicBlock>::begin(range), ZoneVector::<*mut BasicBlock>::end(range))
        {
            BasicBlock::add_successor(to, successor);
            let range_2 = BasicBlock::predecessors(successor);
            for predecessor in
                rt::each(ZoneVector::<*mut BasicBlock>::begin(range_2), ZoneVector::<*mut BasicBlock>::end(range_2))
            {
                if *predecessor == from {
                    *predecessor = to;
                }
            }
        }
        BasicBlock::clear_successors(from);
    }

    pub unsafe fn set_control_input(this: *mut Self, block: *mut BasicBlock, node: *mut Node) {
        BasicBlock::set_control_input(block, node);
        Self::set_block_for_node(this, block, node);
    }

    pub unsafe fn set_block_for_node(this: *mut Self, block: *mut BasicBlock, node: *mut Node) {
        if Node::id(node) as usize >= ZoneVector::<*mut BasicBlock>::size(&raw const (*this).nodeid_to_block) {
            ZoneVector::<*mut BasicBlock>::resize(
                &raw mut (*this).nodeid_to_block,
                Node::id(node).wrapping_add(1) as usize,
            );
        }
        *ZoneVector::<*mut BasicBlock>::index(&raw mut (*this).nodeid_to_block, Node::id(node) as usize) = block;
    }
}

pub unsafe fn print_schedule(os: *mut basic_ostream, s: *const Schedule) -> *mut basic_ostream {
    let range: *const ZoneVector<*mut BasicBlock> =
        if Schedule::rpo_block_count(s) == 0 { Schedule::all_blocks(s) } else { Schedule::rpo_order_const(s) };
    for block in
        rt::values(ZoneVector::<*mut BasicBlock>::begin_const(range), ZoneVector::<*mut BasicBlock>::end_const(range))
    {
        if block.is_null() {
            continue;
        }
        print_basic_block_id(
            print_str(
                basic_ostream::shl_i32(print_str(os, c"--- BLOCK B".as_ptr()), BasicBlock::rpo_number(block)),
                c" id".as_ptr(),
            ),
            &BasicBlock::id(block),
        );
        if BasicBlock::deferred(block) {
            print_str(os, c" (deferred)".as_ptr());
        }
        if BasicBlock::predecessor_count(block) != 0 {
            print_str(os, c" <- ".as_ptr());
        }
        let mut comma = false;
        let range_2 = BasicBlock::predecessors(block);
        for at_2 in rt::each(ZoneVector::<*mut BasicBlock>::begin(range_2), ZoneVector::<*mut BasicBlock>::end(range_2))
        {
            let predecessor = *at_2 as *const BasicBlock;
            if comma {
                print_str(os, c", ".as_ptr());
            }
            comma = true;
            basic_ostream::shl_i32(print_str(os, c"B".as_ptr()), BasicBlock::rpo_number(predecessor));
        }
        print_str(os, c" ---\n".as_ptr());
        for node in rt::values(BasicBlock::begin(block), BasicBlock::end(block)) {
            print_node_ostream(print_str(os, c"  ".as_ptr()), node);
            if NodeProperties::is_typed(node) {
                print_type(print_str(os, c" : ".as_ptr()), NodeProperties::get_type(node));
            }
            print_str(os, c"\n".as_ptr());
        }
        let control = BasicBlock::control(block);
        if !matches!(control, BasicBlockControl::None) {
            print_str(os, c"  ".as_ptr());
            if !BasicBlock::control_input(block).is_null() {
                print_node_ostream(os, BasicBlock::control_input(block));
            } else {
                print_str(os, c"Goto".as_ptr());
            }
            print_str(os, c" -> ".as_ptr());
            comma = false;
            let range_3 = BasicBlock::successors(block);
            for at_4 in
                rt::each(ZoneVector::<*mut BasicBlock>::begin(range_3), ZoneVector::<*mut BasicBlock>::end(range_3))
            {
                let successor = *at_4 as *const BasicBlock;
                if comma {
                    print_str(os, c", ".as_ptr());
                }
                comma = true;
                basic_ostream::shl_i32(print_str(os, c"B".as_ptr()), BasicBlock::rpo_number(successor));
            }
            print_str(os, c"\n".as_ptr());
        }
    }
    os
}

impl PrintOpcode<*const Schedule> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, s: *const Schedule) -> Self { print_schedule(os, s) }
}

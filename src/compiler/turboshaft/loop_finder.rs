// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/loop-finder.cc, src/compiler/turboshaft/loop-finder.h

use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_56ceb, reverse_iterator};
use crate::lib::__tree::{__Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893};
use crate::lib::__utility::pair::pair;
use crate::lib::set::set_const_Block_ptr_0a45;
use crate::lib::unordered_map::unordered_map_const_Block_ptr_640b;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::iterator::{DerefPtrIterator, base_Reversed_T_112_7f517, iterator_range};
use crate::src::compiler::turboshaft::graph::{
    Block, Graph, Graph_OperationIterator, NeighboringPredecessorIterable, PredecessorIterator,
};
use crate::src::compiler::turboshaft::index::BlockIndex;
use crate::src::compiler::turboshaft::operations::{CallOp, Operation, OperationT};
use crate::src::compiler::turboshaft::sidetable::{FixedBlockSidetable, FixedSidetable};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneSet_const_Block_ptr_BlockCmp, ZoneUnorderedMap_const_Block_ptr_LoopInfo, ZoneVector,
};

impl LoopFinder {
    pub unsafe fn Run(this: *mut Self) {
        let range_1 = base_Reversed_T_112_7f517::<*const Block>(Graph::blocks_const((*this).input_graph_));
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_56ceb::<*const Block>(begin_1, end_1) {
            let block = begin_1.__Cr_op_deref_const_4e8df();
            if Block::IsLoop(block) {
                let mut info = Self::VisitLoop(this, block);
                unordered_map_const_Block_ptr_640b::__Cr_insert_T_cf27f(
                    &raw mut (*this).loop_header_info_.base,
                    &mut pair::<*const Block, LoopFinder_LoopInfo>::__Cr_new_T_T_155_eb143(block, &raw mut info),
                );
            }
            reverse_iterator::<DerefPtrIterator<*const Block>>::__Cr_op_inc_8fc9b(&raw mut begin_1);
        }
    }

    /// If Config contains kFindCalls, then CollectLoopInfo looks at the operations
    /// in {block} to see if any of them is a Call.
    pub unsafe fn CollectLoopInfo(this: *mut Self, block: *const Block, info: *mut LoopFinder_LoopInfo) {
        if !(*this).config_.base_contains_T_const_8b8d1(loop_finder_config_flags::kFindCalls) {
            return;
        }
        if (*info).has_any_call {
            return;
        }
        let range_1 = Graph::operations_const((*this).input_graph_, block);
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
            if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<CallOp>::turboshaft_opcode_d52f4 }>(op) {
                (*info).has_any_call = true;
                return;
            }
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
        }
    }

    /// Update the `parent_loops_` of all of the blocks that are inside of the loop
    /// that starts on `header`.
    pub unsafe fn VisitLoop(this: *mut Self, header: *const Block) -> LoopFinder_LoopInfo {
        let backedge = Block::LastPredecessor(header);
        let mut info = LoopFinder_LoopInfo::new();
        // The header is skipped by the while-loop below, so we initialize {info} with
        // the `op_count` from {header}, and a `block_count` of 1 (= the header).
        info.op_count = Block::OpCountUpperBound(header) as usize;
        info.start = header;
        info.end = backedge;
        info.block_count = 1;
        Self::CollectLoopInfo(this, header, &raw mut info);
        ZoneVector::<*const Block>::internal_clear_b4641(&raw mut (*this).queue_);
        ZoneVector::<*const Block>::internal_push_back_T_8c5cf(
            &raw mut (*this).queue_,
            &raw const backedge as *const *const Block,
        );
        while !ZoneVector::<*const Block>::empty(&raw const (*this).queue_) {
            let curr = *ZoneVector::<*const Block>::back(&raw mut (*this).queue_);
            ZoneVector::<*const Block>::internal_pop_back_25ff7(&raw mut (*this).queue_);
            if curr == header {
                continue;
            }
            if !(*FixedSidetable::<*const Block, BlockIndex>::op_index_BlockIndex(
                &raw mut (*this).loop_headers_.base,
                Block::index(curr),
            ))
            .is_null()
            {
                let curr_parent = *FixedSidetable::<*const Block, BlockIndex>::op_index_BlockIndex(
                    &raw mut (*this).loop_headers_.base,
                    Block::index(curr),
                );
                if curr_parent == header {
                    // If {curr}'s parent is already marked as being {header}, then we've
                    // already visited {curr}.
                    continue;
                } else {
                    // If {curr}'s parent is not {header}, then {curr} is part of an inner
                    // loop. We should continue the search on the loop header: the
                    // predecessors of {curr} will all be in this inner loop.
                    ZoneVector::<*const Block>::internal_push_back_T_8c5cf(
                        &raw mut (*this).queue_,
                        &raw const curr_parent,
                    );
                    info.has_inner_loops = true;
                    continue;
                }
            }
            info.block_count = info.block_count.wrapping_add(1);
            info.op_count = info.op_count.wrapping_add(Block::OpCountUpperBound(curr) as usize);
            *FixedSidetable::<*const Block, BlockIndex>::op_index_BlockIndex(
                &raw mut (*this).loop_headers_.base,
                Block::index(curr),
            ) = header;
            Self::CollectLoopInfo(this, curr, &raw mut info);
            let mut pred_start = Block::LastPredecessor(curr) as *const Block;
            if Block::IsLoop(curr) {
                // Skipping the backedge of inner loops since we don't want to visit inner
                // loops now (they should already have been visited).
                pred_start = Block::NeighboringPredecessor(pred_start);
                info.has_inner_loops = true;
            }
            let range_1 = NeighboringPredecessorIterable::new(pred_start);
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.end();
            while begin_1.op_ne(end_1) {
                let pred = begin_1.op_deref();
                ZoneVector::<*const Block>::internal_push_back_T_8c5cf(&raw mut (*this).queue_, &raw const pred);
                PredecessorIterator::op_inc(&raw mut begin_1);
            }
        }
        info
    }

    pub unsafe fn GetLoopBody(ret: *mut ZoneSet_const_Block_ptr_BlockCmp, this: *mut Self, loop_header: *const Block) {
        ZoneSet_const_Block_ptr_BlockCmp::ctor(ret, (*this).phase_zone_);
        let _body = rt::guard(ret);
        set_const_Block_ptr_0a45::insert_Block_ptr_ref(ret as *mut set_const_Block_ptr_0a45, &raw const loop_header);
        let mut queue = ZoneVector::<*const Block>::new((*this).phase_zone_);
        ZoneVector::<*const Block>::internal_push_back_T_ed28d(
            &raw mut queue,
            &mut (Block::LastPredecessor(loop_header) as *const Block),
        );
        while !ZoneVector::<*const Block>::empty(&raw const queue) {
            let curr = *ZoneVector::<*const Block>::back(&raw mut queue);
            ZoneVector::<*const Block>::internal_pop_back_25ff7(&raw mut queue);
            if __Cr_op_ne_T_T_76893::<*const Block, __Cr___tree_node_c55ed<*const Block, *const Block>>(
                set_const_Block_ptr_0a45::find_Block_ptr_ref(ret as *mut set_const_Block_ptr_0a45, &raw const curr),
                set_const_Block_ptr_0a45::__Cr_end_fab3b::<__Cr___tree_node_c55ed<*const Block, *const Block>>(
                    ret as *mut set_const_Block_ptr_0a45,
                ),
            ) {
                continue;
            }
            set_const_Block_ptr_0a45::insert_Block_ptr_ref(ret as *mut set_const_Block_ptr_0a45, &raw const curr);
            let mut pred = Block::LastPredecessor(curr) as *const Block;
            while !pred.is_null() {
                'next: {
                    if pred == loop_header {
                        break 'next;
                    }
                    ZoneVector::<*const Block>::internal_push_back_T_8c5cf(&raw mut queue, &raw const pred);
                }
                pred = Block::NeighboringPredecessor(pred);
            }
        }
        core::mem::forget(_body);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopFinder {
    pub phase_zone_: *mut Zone,
    pub input_graph_: *const Graph,
    pub config_: EnumSet<u8, i8>,
    /// Map from block to the loop header of the closest enclosing loop. For loop
    /// headers, this map contains the enclosing loop header, rather than the
    /// identity.
    /// For instance, if a loop B1 contains a loop B2 which contains a block B3,
    /// {loop_headers_} will map:
    ///   B3 -> B2
    ///   B2 -> B1
    ///   B1 -> nullptr (if B1 is an outermost loop)
    pub loop_headers_: FixedBlockSidetable<*const Block>,
    /// Map from Loop headers to the LoopInfo for their loops. Only Loop blocks
    /// have entries in this map.
    pub loop_header_info_: ZoneUnorderedMap_const_Block_ptr_LoopInfo,
    /// {queue_} is used in `VisitLoop`, but is declared as a class variable to
    /// reuse memory.
    pub queue_: ZoneVector<*const Block>,
}

impl rt::Destroy for LoopFinder {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoopFinder) { LoopFinder::dtor(this) }
}

impl LoopFinder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneUnorderedMap_const_Block_ptr_LoopInfo::internal_dtor_01029(&raw mut (*this).loop_header_info_);
    }
}

// This analyzer finds which loop each Block of a graph belongs to, and
// computes a list of all of the loops headers.
//
// A block is considered to "belong to a loop" if there is a forward-path (ie,
// without taking backedges) from this block to the backedge of the loop.
//
// This analysis runs in O(number of blocks), iterating each block once, and
// iterating blocks that are in a loop twice.
//
// Implementation:
// LoopFinder::Run walks the blocks of the graph backwards, and when it
// reaches a LoopHeader, it calls LoopFinder::VisitLoop.
// LoopFinder::VisitLoop iterates all of the blocks of the loop backwards,
// starting from the backedge, and stopping upon reaching the loop header. It
// marks the blocks that don't have a `parent_loops_` set as being part of the
// current loop (= sets their `parent_loops_` to the current loop header). If
// it finds a block that already has a `parent_loops_` set, it means that this
// loop contains an inner loop, so we skip this inner block as set the
// `has_inner_loops` bit.
//
// By iterating the blocks backwards in Run, we are guaranteed that inner
// loops are visited before their outer loops. Walking the graph forward
// doesn't work quite as nicely:
//  - When seeing loop headers for the 1st time, we wouldn't have visited
//    their inner loops yet.
//  - If we decided to still iterate forward but to call VisitLoop when
//    reaching their backedge rather than their header, it would work in most
//    cases but not all, since the backedge of an outer loop can have a
//    BlockIndex that is smaller than the one of an inner loop.

pub type LoopFinder_ConfigFlags = u8;
pub mod loop_finder_config_flags {
    pub const kFindCalls: u8 = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopFinder_LoopInfo {
    pub start: *const Block,
    pub end: *const Block,
    pub has_inner_loops: bool,
    /// Number of blocks in this loop
    /// (excluding inner loops)
    pub block_count: usize,
    /// Upper bound on the number of operations in this
    /// loop (excluding inner loops). This is computed
    /// using "end - begin" for each block, which can be
    /// more than the number of operations when some
    /// operations are large (like CallOp and
    /// FrameStateOp typically).
    pub op_count: usize,
    /// True if this loop contains a Call.
    pub has_any_call: bool,
}

impl LoopFinder_LoopInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            start: std::ptr::null::<Block>(),
            end: std::ptr::null::<Block>(),
            has_inner_loops: false,
            block_count: 0,
            op_count: 0,
            has_any_call: false,
        }
    }
}

impl LoopFinder {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, phase_zone: *mut Zone, input_graph: *const Graph, config: EnumSet<u8, i8>) {
        (*this).phase_zone_ = phase_zone;
        (*this).input_graph_ = input_graph;
        (*this).config_ = config;
        (*this).loop_headers_ = FixedBlockSidetable::<*const Block>::new_T(
            Graph::block_count(input_graph) as usize,
            std::ptr::null::<Block>(),
            phase_zone,
        );
        ZoneUnorderedMap_const_Block_ptr_LoopInfo::ctor_Zone_ptr(&raw mut (*this).loop_header_info_, phase_zone, 0);
        (*this).queue_ = ZoneVector::<*const Block>::new(phase_zone);
        Self::Run(this);
    }

    #[inline]
    pub unsafe fn LoopHeaders(this: *const Self) -> *const ZoneUnorderedMap_const_Block_ptr_LoopInfo {
        &raw const (*this).loop_header_info_
    }

    #[inline]
    pub unsafe fn GetLoopHeader(this: *const Self, block: *const Block) -> *const Block {
        *FixedSidetable::<*const Block, BlockIndex>::op_index_BlockIndex_const(
            &raw const (*this).loop_headers_.base,
            Block::index(block),
        )
    }

    #[inline]
    pub unsafe fn GetLoopInfo(this: *const Self, block: *const Block) -> LoopFinder_LoopInfo {
        let it = unordered_map_const_Block_ptr_640b::find_Block_ptr_ref(
            &raw const (*this).loop_header_info_.base,
            &raw const block,
        );
        (*it.op_arrow()).second
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopFinder_BlockCmp {
    pub _empty: u8,
}

impl LoopFinder_BlockCmp {
    #[inline]
    pub unsafe fn call(self, a: *const Block, b: *const Block) -> bool { Block::index(a).id() < Block::index(b).id() }
}

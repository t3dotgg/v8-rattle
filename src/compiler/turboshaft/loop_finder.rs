// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/loop-finder.cc, src/compiler/turboshaft/loop-finder.h

use crate::lib::iterator::{ne_block, reverse_iterator};
use crate::lib::set::SetBlock;
use crate::lib::tree::{__tree_node, ne_tree_const_iterator};
use crate::lib::unordered_map::UnorderedMapPairZoneAllocator;
use crate::lib::utility::pair;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::hashing::hash;
use crate::src::base::iterator::{DerefPtrIterator, iterator_range, reversed_iterator_range};
use crate::src::compiler::turboshaft::graph::{
    Block, Graph, NeighboringPredecessorIterable, OperationIterator, PredecessorIterator,
};
use crate::src::compiler::turboshaft::index::BlockIndex;
use crate::src::compiler::turboshaft::operations::{CallOp, Operation, OperationT};
use crate::src::compiler::turboshaft::sidetable::{FixedBlockSidetable, FixedSidetable};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneSetBlock, ZoneUnorderedMap, ZoneVector};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopFinder {
    pub phase_zone: *mut Zone,
    pub input_graph: *const Graph,
    pub config: EnumSet<ConfigFlags, i8>,
    /// Map from block to the loop header of the closest enclosing loop. For loop
    /// headers, this map contains the enclosing loop header, rather than the
    /// identity.
    /// For instance, if a loop B1 contains a loop B2 which contains a block B3,
    /// {loop_headers} will map:
    ///   B3 -> B2
    ///   B2 -> B1
    ///   B1 -> nullptr (if B1 is an outermost loop)
    pub loop_headers: FixedBlockSidetable<*const Block>,
    /// Map from Loop headers to the LoopInfo for their loops. Only Loop blocks
    /// have entries in this map.
    pub loop_header_info: ZoneUnorderedMap<*const Block, LoopFinderLoopInfo, hash<*const Block>>,
    /// {queue} is used in `visit_loop`, but is declared as a class variable to
    /// reuse memory.
    pub queue: ZoneVector<*const Block>,
}

impl LoopFinder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <ZoneUnorderedMap<*const Block, LoopFinderLoopInfo, hash<*const Block>>>::destroy(
            &raw mut (*this).loop_header_info,
        );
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
// reaches a LoopHeader, it calls LoopFinder::visit_loop.
// LoopFinder::visit_loop iterates all of the blocks of the loop backwards,
// starting from the backedge, and stopping upon reaching the loop header. It
// marks the blocks that don't have a `parent_loops` set as being part of the
// current loop (= sets their `parent_loops` to the current loop header). If
// it finds a block that already has a `parent_loops` set, it means that this
// loop contains an inner loop, so we skip this inner block as set the
// `has_inner_loops` bit.
//
// By iterating the blocks backwards in Run, we are guaranteed that inner
// loops are visited before their outer loops. Walking the graph forward
// doesn't work quite as nicely:
//  - When seeing loop headers for the 1st time, we wouldn't have visited
//    their inner loops yet.
//  - If we decided to still iterate forward but to call visit_loop when
//    reaching their backedge rather than their header, it would work in most
//    cases but not all, since the backedge of an outer loop can have a
//    BlockIndex that is smaller than the one of an inner loop.

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConfigFlags {
    FindCalls,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopFinderLoopInfo {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockCmp {
    pub _empty: u8,
}

impl BlockCmp {
    #[inline]
    pub unsafe fn call(self, a: *const Block, b: *const Block) -> bool { Block::index(a).id() < Block::index(b).id() }
}

impl LoopFinderLoopInfo {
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
    pub unsafe fn construct(
        this: *mut Self,
        phase_zone: *mut Zone,
        input_graph: *const Graph,
        config: EnumSet<ConfigFlags, i8>,
    ) {
        (*this).phase_zone = phase_zone;
        (*this).input_graph = input_graph;
        (*this).config = config;
        (*this).loop_headers = FixedBlockSidetable::<*const Block>::with_initial_value(
            Graph::block_count(input_graph) as usize,
            std::ptr::null::<Block>(),
            phase_zone,
        );
        <ZoneUnorderedMap<*const Block, LoopFinderLoopInfo, hash<*const Block>>>::construct(
            &raw mut (*this).loop_header_info,
            phase_zone,
            0,
        );
        (*this).queue = ZoneVector::<*const Block>::new(phase_zone);
        Self::run(this);
    }

    #[inline]
    pub unsafe fn loop_headers(
        this: *const Self,
    ) -> *const ZoneUnorderedMap<*const Block, LoopFinderLoopInfo, hash<*const Block>> {
        &raw const (*this).loop_header_info
    }

    #[inline]
    pub unsafe fn get_loop_header(this: *const Self, block: *const Block) -> *const Block {
        *FixedSidetable::<*const Block, BlockIndex>::index(&raw const (*this).loop_headers.base, Block::index(block))
    }

    #[inline]
    pub unsafe fn get_loop_info(this: *const Self, block: *const Block) -> LoopFinderLoopInfo {
        let it = <UnorderedMapPairZoneAllocator<*const Block, LoopFinderLoopInfo, hash<*const Block>>>::find(
            &raw const (*this).loop_header_info.base,
            &raw const block,
        );
        (*it.arrow()).second
    }
}

impl rt::Destroy for LoopFinder {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoopFinder) { LoopFinder::destroy(this) }
}

impl LoopFinder {
    pub unsafe fn run(this: *mut Self) {
        let range = reversed_iterator_range::<
            iterator_range<DerefPtrIterator<*const Block>>,
            DerefPtrIterator<*const Block>,
        >(Graph::blocks((*this).input_graph));
        let mut begin = range.begin();
        let end = range.end();
        while ne_block::<*const Block>(begin, end) {
            let block = begin.deref();
            if Block::is_loop(block) {
                let mut info = Self::visit_loop(this, block);
                <UnorderedMapPairZoneAllocator<*const Block, LoopFinderLoopInfo, hash<*const Block>>>::insert(
                    &raw mut (*this).loop_header_info.base,
                    &mut pair::<*const Block, LoopFinderLoopInfo>::with_u1_2(block, &raw mut info),
                );
            }
            reverse_iterator::<DerefPtrIterator<*const Block>>::inc_2(&raw mut begin);
        }
    }

    /// If Config contains FindCalls, then collect_loop_info looks at the operations
    /// in {block} to see if any of them is a Call.
    pub unsafe fn collect_loop_info(this: *mut Self, block: *const Block, info: *mut LoopFinderLoopInfo) {
        if !(*this).config.contains(ConfigFlags::FindCalls) {
            return;
        }
        if (*info).has_any_call {
            return;
        }
        let range = Graph::operations((*this).input_graph, block);
        let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
            if Operation::is::<{ OperationT::<CallOp>::OPCODE as u8 }>(op) {
                (*info).has_any_call = true;
                return;
            }
            OperationIterator::<*const Graph>::inc(&raw mut begin);
        }
    }

    /// Update the `parent_loops` of all of the blocks that are inside of the loop
    /// that starts on `header`.
    pub unsafe fn visit_loop(this: *mut Self, header: *const Block) -> LoopFinderLoopInfo {
        let backedge = Block::last_predecessor(header);
        let mut info = LoopFinderLoopInfo::new();
        // The header is skipped by the while-loop below, so we initialize {info} with
        // the `op_count` from {header}, and a `block_count` of 1 (= the header).
        info.op_count = Block::op_count_upper_bound(header) as usize;
        info.start = header;
        info.end = backedge;
        info.block_count = 1;
        Self::collect_loop_info(this, header, &raw mut info);
        ZoneVector::<*const Block>::clear(&raw mut (*this).queue);
        ZoneVector::<*const Block>::push_back_copy(&raw mut (*this).queue, &raw const backedge as *const *const Block);
        while !ZoneVector::<*const Block>::empty(&raw const (*this).queue) {
            let curr = *ZoneVector::<*const Block>::back_mut(&raw mut (*this).queue);
            ZoneVector::<*const Block>::pop_back(&raw mut (*this).queue);
            if curr == header {
                continue;
            }
            if !(*FixedSidetable::<*const Block, BlockIndex>::index_mut(
                &raw mut (*this).loop_headers.base,
                Block::index(curr),
            ))
            .is_null()
            {
                let curr_parent = *FixedSidetable::<*const Block, BlockIndex>::index_mut(
                    &raw mut (*this).loop_headers.base,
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
                    ZoneVector::<*const Block>::push_back_copy(&raw mut (*this).queue, &raw const curr_parent);
                    info.has_inner_loops = true;
                    continue;
                }
            }
            info.block_count = info.block_count.wrapping_add(1);
            info.op_count = info.op_count.wrapping_add(Block::op_count_upper_bound(curr) as usize);
            *FixedSidetable::<*const Block, BlockIndex>::index_mut(
                &raw mut (*this).loop_headers.base,
                Block::index(curr),
            ) = header;
            Self::collect_loop_info(this, curr, &raw mut info);
            let mut pred_start = Block::last_predecessor(curr) as *const Block;
            if Block::is_loop(curr) {
                // Skipping the backedge of inner loops since we don't want to visit inner
                // loops now (they should already have been visited).
                pred_start = Block::neighboring_predecessor(pred_start);
                info.has_inner_loops = true;
            }
            let range = NeighboringPredecessorIterable::new(pred_start);
            let mut begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let pred = begin.deref();
                ZoneVector::<*const Block>::push_back_copy(&raw mut (*this).queue, &raw const pred);
                PredecessorIterator::inc(&raw mut begin);
            }
        }
        info
    }

    pub unsafe fn get_loop_body(ret: *mut ZoneSetBlock, this: *mut Self, loop_header: *const Block) {
        ZoneSetBlock::construct(ret, (*this).phase_zone);
        let _body = rt::guard(ret);
        SetBlock::insert_copy(ret as *mut SetBlock, &raw const loop_header);
        let mut queue = ZoneVector::<*const Block>::new((*this).phase_zone);
        ZoneVector::<*const Block>::push_back(
            &raw mut queue,
            &mut (Block::last_predecessor(loop_header) as *const Block),
        );
        while !ZoneVector::<*const Block>::empty(&raw const queue) {
            let curr = *ZoneVector::<*const Block>::back_mut(&raw mut queue);
            ZoneVector::<*const Block>::pop_back(&raw mut queue);
            if ne_tree_const_iterator::<*const Block, __tree_node<*const Block, *const Block>>(
                SetBlock::find_mut_2(ret as *mut SetBlock, &raw const curr),
                SetBlock::end_mut(ret as *mut SetBlock),
            ) {
                continue;
            }
            SetBlock::insert_copy(ret as *mut SetBlock, &raw const curr);
            let mut pred = Block::last_predecessor(curr) as *const Block;
            while !pred.is_null() {
                'next: {
                    if pred == loop_header {
                        break 'next;
                    }
                    ZoneVector::<*const Block>::push_back_copy(&raw mut queue, &raw const pred);
                }
                pred = Block::neighboring_predecessor(pred);
            }
        }
        core::mem::forget(_body);
    }
}

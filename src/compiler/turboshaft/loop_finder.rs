// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/loop-finder.cc, src/compiler/turboshaft/loop-finder.h

use crate::lib::iterator::ne_block;
use crate::lib::set::SetBlock;
use crate::lib::tree::ne_tree_const_iterator;
use crate::lib::utility::pair;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::hashing::hash;
use crate::src::base::iterator::reversed_iterator_range;
use crate::src::compiler::turboshaft::graph::{Block, Graph, NeighboringPredecessorIterable};
use crate::src::compiler::turboshaft::operations::{CallOp, OperationT};
use crate::src::compiler::turboshaft::sidetable::FixedBlockSidetable;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneSetBlock, ZoneUnorderedMap, ZoneVector};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopFinder {
    pub phase_zone: Ptr<Zone>,
    pub input_graph: Ptr<Graph>,
    pub config: EnumSet<ConfigFlags, i8>,
    /// Map from block to the loop header of the closest enclosing loop. For loop
    /// headers, this map contains the enclosing loop header, rather than the
    /// identity.
    /// For instance, if a loop B1 contains a loop B2 which contains a block B3,
    /// {loop_headers} will map:
    ///   B3 -> B2
    ///   B2 -> B1
    ///   B1 -> nullptr (if B1 is an outermost loop)
    pub loop_headers: FixedBlockSidetable<Ptr<Block>>,
    /// Map from Loop headers to the LoopInfo for their loops. Only Loop blocks
    /// have entries in this map.
    pub loop_header_info: ZoneUnorderedMap<Ptr<Block>, LoopFinderLoopInfo, hash<Ptr<Block>>>,
    /// {queue} is used in `visit_loop`, but is declared as a class variable to
    /// reuse memory.
    pub queue: ZoneVector<Ptr<Block>>,
}

impl LoopFinder {
    #[inline]
    pub unsafe fn destroy(&self) { self.loop_header_info.destroy(); }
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
    pub start: Ptr<Block>,
    pub end: Ptr<Block>,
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
    pub unsafe fn call(self, a: Ptr<Block>, b: Ptr<Block>) -> bool { a.index().id() < b.index().id() }
}

impl LoopFinderLoopInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            start: Ptr::null(),
            end: Ptr::null(),
            has_inner_loops: false,
            block_count: 0,
            op_count: 0,
            has_any_call: false,
        }
    }
}

impl LoopFinder {
    #[inline]
    pub unsafe fn construct(&self, phase_zone: Ptr<Zone>, input_graph: Ptr<Graph>, config: EnumSet<ConfigFlags, i8>) {
        self.m().phase_zone = phase_zone;
        self.m().input_graph = input_graph;
        self.m().config = config;
        self.m().loop_headers = FixedBlockSidetable::<Ptr<Block>>::with_initial_value(
            input_graph.block_count() as usize,
            Ptr::null(),
            phase_zone,
        );
        self.loop_header_info.construct(phase_zone, 0);
        self.m().queue = ZoneVector::<Ptr<Block>>::new(phase_zone);
        self.run();
    }

    #[inline]
    pub unsafe fn loop_headers(&self) -> Ptr<ZoneUnorderedMap<Ptr<Block>, LoopFinderLoopInfo, hash<Ptr<Block>>>> {
        self.loop_header_info.p()
    }

    #[inline]
    pub unsafe fn get_loop_header(&self, block: Ptr<Block>) -> Ptr<Block> { *self.loop_headers.index(block.index()) }

    #[inline]
    pub unsafe fn get_loop_info(&self, block: Ptr<Block>) -> LoopFinderLoopInfo {
        rt::dcheck!(block.is_loop());
        let it = self.loop_header_info.find(block.p());
        // DCHECK_NE(it, loop_header_info.end());
        it.second
    }
}

impl rt::Destroy for LoopFinder {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoopFinder) { LoopFinder::destroy(&*this) }
}

impl LoopFinder {
    pub unsafe fn run(&self) {
        let range = reversed_iterator_range(self.input_graph.blocks());
        let begin = range.begin_2();
        let end = range.end_2();
        while ne_block(begin, end) {
            let block = begin.deref();
            if block.is_loop() {
                let mut info = self.visit_loop(block);
                self.loop_header_info.insert(Ptr::to(&mut pair::with_u1_2(block, info.p())));
            }
            begin.inc();
        }
    }

    /// If Config contains FindCalls, then collect_loop_info looks at the operations
    /// in {block} to see if any of them is a Call.
    pub unsafe fn collect_loop_info(&self, block: Ptr<Block>, info: Ptr<LoopFinderLoopInfo>) {
        if !self.config.contains(ConfigFlags::FindCalls) {
            return;
        }
        if info.has_any_call {
            return;
        }
        let range = self.input_graph.operations(block);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let op = begin.deref_const();
            if op.is::<{ OperationT::<CallOp>::OPCODE as u8 }>() {
                info.m().has_any_call = true;
                return;
            }
            begin.inc();
        }
    }

    /// Update the `parent_loops` of all of the blocks that are inside of the loop
    /// that starts on `header`.
    pub unsafe fn visit_loop(&self, header: Ptr<Block>) -> LoopFinderLoopInfo {
        let backedge = header.last_predecessor();
        // DCHECK(backedge->last_operation(*input_graph).Is<GotoOp>());
        // DCHECK_EQ(backedge->last_operation(*input_graph).Cast<GotoOp>().destination, header);
        rt::dcheck!(backedge.index().id() >= header.index().id());
        let mut info = LoopFinderLoopInfo::new();
        // The header is skipped by the while-loop below, so we initialize {info} with
        // the `op_count` from {header}, and a `block_count` of 1 (= the header).
        info.op_count = header.op_count_upper_bound() as usize;
        info.start = header;
        info.end = backedge;
        info.block_count = 1;
        self.collect_loop_info(header, info.p());
        self.queue.clear();
        self.queue.push_back_copy(backedge.p());
        while !self.queue.empty() {
            let curr = *self.queue.back_mut();
            self.queue.pop_back();
            if curr == header {
                continue;
            }
            if !(*self.loop_headers.index_mut(curr.index())).is_null() {
                let curr_parent = *self.loop_headers.index_mut(curr.index());
                if curr_parent == header {
                    // If {curr}'s parent is already marked as being {header}, then we've
                    // already visited {curr}.
                    continue;
                } else {
                    // If {curr}'s parent is not {header}, then {curr} is part of an inner
                    // loop. We should continue the search on the loop header: the
                    // predecessors of {curr} will all be in this inner loop.
                    self.queue.push_back_copy(curr_parent.p());
                    info.has_inner_loops = true;
                    continue;
                }
            }
            info.block_count = info.block_count.wrapping_add(1);
            info.op_count = info.op_count.wrapping_add(curr.op_count_upper_bound() as usize);
            *self.loop_headers.index_mut(curr.index()).m() = header;
            self.collect_loop_info(curr, info.p());
            let mut pred_start = curr.last_predecessor();
            if curr.is_loop() {
                // Skipping the backedge of inner loops since we don't want to visit inner
                // loops now (they should already have been visited).
                rt::dcheck!(!pred_start.is_null());
                pred_start = pred_start.neighboring_predecessor();
                info.has_inner_loops = true;
            }
            let range = NeighboringPredecessorIterable::new(pred_start);
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let pred = begin.deref();
                self.queue.push_back_copy(pred.p());
                begin.inc();
            }
        }
        info
    }

    pub unsafe fn get_loop_body(&self, ret: Ptr<ZoneSetBlock>, loop_header: Ptr<Block>) {
        rt::dcheck!(!self.get_loop_info(loop_header).has_inner_loops);
        ret.construct(self.phase_zone);
        let _body = rt::guard(ret);
        SetBlock::insert_copy(&*ret, loop_header.p());
        let queue = ZoneVector::<Ptr<Block>>::new(self.phase_zone);
        queue.push_back(Ptr::to(&mut loop_header.last_predecessor()));
        while !queue.empty() {
            let curr = *queue.back_mut();
            queue.pop_back();
            if ne_tree_const_iterator(SetBlock::find_mut(&*ret, curr.p()), SetBlock::end_mut(&*ret)) {
                continue;
            }
            SetBlock::insert_copy(&*ret, curr.p());
            let mut pred = curr.last_predecessor();
            while !pred.is_null() {
                'next: {
                    if pred == loop_header {
                        break 'next;
                    }
                    queue.push_back_copy(pred.p());
                }
                pred = pred.neighboring_predecessor();
            }
        }
        core::mem::forget(_body);
    }
}

// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/loop-finder.cc, src/compiler/turboshaft/loop-finder.h

use crate::src::base::enum_set::EnumSet_ConfigFlags_i8;
use crate::src::compiler::turboshaft::graph::{
    Block, Graph, Graph_OperationIterator_const_Operation_const_Graph, NeighboringPredecessorIterable,
    PredecessorIterator,
};
use crate::src::compiler::turboshaft::operations::Operation;
use crate::src::compiler::turboshaft::sidetable::{
    FixedBlockSidetable_const_Block_ptr, FixedSidetable_const_Block_ptr_BlockIndex,
};
use crate::src::copies::base::iterator::{Reversed_DerefPtrIterator_const_Block, iterator_range_b68d};
use crate::src::copies::lib::__iterator::reverse_iterator::{op_ne_b63c, reverse_iterator_DerefPtrIterator_const_Block};
use crate::src::copies::lib::__tree::op_ne___tree_const_iterator_const_Block_ptr_9e07_ref;
use crate::src::copies::lib::__utility::pair::pair_const_Block_ptr_LoopInfo;
use crate::src::copies::lib::set::set_const_Block_ptr_0a45;
use crate::src::copies::lib::unordered_map::unordered_map_const_Block_ptr_640b;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneSet_const_Block_ptr_BlockCmp, ZoneUnorderedMap_const_Block_ptr_LoopInfo, ZoneVector_const_Block_ptr,
};

impl LoopFinder {
    pub unsafe fn Run(this: *mut Self) {
        let range_1 = Reversed_DerefPtrIterator_const_Block(Graph::blocks_const((*this).input_graph_));
        let mut begin_1: reverse_iterator_DerefPtrIterator_const_Block = range_1.begin();
        let end_1: reverse_iterator_DerefPtrIterator_const_Block = range_1.end();
        while op_ne_b63c(begin_1, end_1) {
            let block: *const Block = begin_1.op_deref();
            if Block::IsLoop(block) {
                let mut info = Self::VisitLoop(this, block);
                unordered_map_const_Block_ptr_640b::insert(
                    &raw mut (*this).loop_header_info_.base,
                    &mut pair_const_Block_ptr_LoopInfo::new_const_Block_ptr_LoopInfo_ref_0(block, &raw mut info),
                );
            }
            reverse_iterator_DerefPtrIterator_const_Block::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn CollectLoopInfo(this: *mut Self, block: *const Block, info: *mut LoopFinder_LoopInfo) {
        if !(*this).config_.contains(loop_finder_config_flags::kFindCalls) {
            return;
        }
        if (*info).has_any_call {
            return;
        }
        let range_1 = Graph::operations_const((*this).input_graph_, block);
        let mut begin_1 = iterator_range_b68d::begin(&raw const range_1);
        let end_1 = iterator_range_b68d::end(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op: *const Operation = Graph_OperationIterator_const_Operation_const_Graph::op_deref(&raw mut begin_1);
            if Operation::Is_CallOp(op) {
                (*info).has_any_call = true;
                return;
            }
            Graph_OperationIterator_const_Operation_const_Graph::op_inc(&raw mut begin_1);
        }
    }

    // Update the `parent_loops_` of all of the blocks that are inside of the loop
    // that starts on `header`.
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
        ZoneVector_const_Block_ptr::clear(&raw mut (*this).queue_);
        ZoneVector_const_Block_ptr::internal_push_back_Block_ptr_ref_1a030(
            &raw mut (*this).queue_,
            &raw const backedge as *const *const Block,
        );
        while !ZoneVector_const_Block_ptr::empty(&raw const (*this).queue_) {
            let curr = *ZoneVector_const_Block_ptr::back(&raw mut (*this).queue_);
            ZoneVector_const_Block_ptr::pop_back(&raw mut (*this).queue_);
            if curr == header {
                continue;
            }
            if !(*FixedSidetable_const_Block_ptr_BlockIndex::op_index(
                &raw mut (*this).loop_headers_.base,
                Block::index(curr),
            ))
            .is_null()
            {
                let curr_parent = *FixedSidetable_const_Block_ptr_BlockIndex::op_index(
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
                    ZoneVector_const_Block_ptr::internal_push_back_Block_ptr_ref_1a030(
                        &raw mut (*this).queue_,
                        &raw const curr_parent,
                    );
                    info.has_inner_loops = true;
                    continue;
                }
            }
            info.block_count = info.block_count.wrapping_add(1);
            info.op_count = info.op_count.wrapping_add(Block::OpCountUpperBound(curr) as usize);
            *FixedSidetable_const_Block_ptr_BlockIndex::op_index(
                &raw mut (*this).loop_headers_.base,
                Block::index(curr),
            ) = header;
            Self::CollectLoopInfo(this, curr, &raw mut info);
            let mut pred_start = Block::LastPredecessor(curr) as *const Block;
            if Block::IsLoop(curr) {
                pred_start = Block::NeighboringPredecessor(pred_start);
                info.has_inner_loops = true;
            }
            let range_1 = NeighboringPredecessorIterable::new(pred_start);
            let mut begin_1: PredecessorIterator = range_1.begin();
            let end_1: PredecessorIterator = range_1.end();
            while begin_1.op_ne(end_1) {
                let pred: *const Block = begin_1.op_deref();
                ZoneVector_const_Block_ptr::internal_push_back_Block_ptr_ref_1a030(
                    &raw mut (*this).queue_,
                    &raw const pred,
                );
                PredecessorIterator::op_inc(&raw mut begin_1);
            }
        }
        info
    }

    pub unsafe fn GetLoopBody(ret: *mut ZoneSet_const_Block_ptr_BlockCmp, this: *mut Self, loop_header: *const Block) {
        ZoneSet_const_Block_ptr_BlockCmp::ctor(ret, (*this).phase_zone_);
        let _body = rt::guard(ret);
        set_const_Block_ptr_0a45::insert(ret as *mut set_const_Block_ptr_0a45, &raw const loop_header);
        let mut queue = ZoneVector_const_Block_ptr::new((*this).phase_zone_);
        ZoneVector_const_Block_ptr::internal_push_back_Block_ptr_ref_3a598(
            &raw mut queue,
            &mut (Block::LastPredecessor(loop_header) as *const Block),
        );
        while !ZoneVector_const_Block_ptr::empty(&raw const queue) {
            let curr = *ZoneVector_const_Block_ptr::back(&raw mut queue);
            ZoneVector_const_Block_ptr::pop_back(&raw mut queue);
            if op_ne___tree_const_iterator_const_Block_ptr_9e07_ref(
                set_const_Block_ptr_0a45::find(ret as *mut set_const_Block_ptr_0a45, &raw const curr),
                set_const_Block_ptr_0a45::end(ret as *mut set_const_Block_ptr_0a45),
            ) {
                continue;
            }
            set_const_Block_ptr_0a45::insert(ret as *mut set_const_Block_ptr_0a45, &raw const curr);
            let mut pred = Block::LastPredecessor(curr) as *const Block;
            while !pred.is_null() {
                'next: {
                    if pred == loop_header {
                        break 'next;
                    }
                    ZoneVector_const_Block_ptr::internal_push_back_Block_ptr_ref_1a030(&raw mut queue, &raw const pred);
                }
                pred = Block::NeighboringPredecessor(pred);
            }
        }
        _body.forget();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopFinder {
    pub phase_zone_: *mut Zone,
    pub input_graph_: *const Graph,
    pub config_: EnumSet_ConfigFlags_i8,
    // Map from block to the loop header of the closest enclosing loop. For loop
    // headers, this map contains the enclosing loop header, rather than the
    // identity.
    // For instance, if a loop B1 contains a loop B2 which contains a block B3,
    // {loop_headers_} will map:
    //   B3 -> B2
    //   B2 -> B1
    //   B1 -> nullptr (if B1 is an outermost loop)
    pub loop_headers_: FixedBlockSidetable_const_Block_ptr,
    // Map from Loop headers to the LoopInfo for their loops. Only Loop blocks
    // have entries in this map.
    pub loop_header_info_: ZoneUnorderedMap_const_Block_ptr_LoopInfo,
    // {queue_} is used in `VisitLoop`, but is declared as a class variable to
    // reuse memory.
    pub queue_: ZoneVector_const_Block_ptr,
}

impl rt::Destroy for LoopFinder {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoopFinder) { LoopFinder::dtor(this) }
}

impl LoopFinder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneUnorderedMap_const_Block_ptr_LoopInfo::dtor(&raw mut (*this).loop_header_info_);
    }
}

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
    pub block_count: usize,
    // (excluding inner loops)
    pub op_count: usize,
    // loop (excluding inner loops). This is computed
    // using "end - begin" for each block, which can be
    // more than the number of operations when some
    // operations are large (like CallOp and
    // FrameStateOp typically).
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
    pub unsafe fn ctor(
        this: *mut Self,
        phase_zone: *mut Zone,
        input_graph: *const Graph,
        config: EnumSet_ConfigFlags_i8,
    ) {
        (*this).phase_zone_ = phase_zone;
        (*this).input_graph_ = input_graph;
        (*this).config_ = config;
        (*this).loop_headers_ = FixedBlockSidetable_const_Block_ptr::new(
            Graph::block_count(input_graph) as usize,
            std::ptr::null::<Block>(),
            phase_zone,
        );
        ZoneUnorderedMap_const_Block_ptr_LoopInfo::ctor(&raw mut (*this).loop_header_info_, phase_zone, 0);
        (*this).queue_ = ZoneVector_const_Block_ptr::new(phase_zone);
        Self::Run(this);
    }

    #[inline]
    pub unsafe fn LoopHeaders(this: *const Self) -> *const ZoneUnorderedMap_const_Block_ptr_LoopInfo {
        &raw const (*this).loop_header_info_
    }

    #[inline]
    pub unsafe fn GetLoopHeader(this: *const Self, block: *const Block) -> *const Block {
        *FixedSidetable_const_Block_ptr_BlockIndex::op_index_const(
            &raw const (*this).loop_headers_.base,
            Block::index(block),
        )
    }

    #[inline]
    pub unsafe fn GetLoopInfo(this: *const Self, block: *const Block) -> LoopFinder_LoopInfo {
        let it = unordered_map_const_Block_ptr_640b::find(&raw const (*this).loop_header_info_.base, &raw const block);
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

// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/analyzer-iterator.cc, src/compiler/turboshaft/analyzer-iterator.h

use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::BlockIndex;
use crate::src::compiler::turboshaft::loop_finder::LoopFinder;
use crate::src::compiler::turboshaft::operations::{GotoOp, Operation};
use crate::src::compiler::turboshaft::sidetable::{FixedBlockSidetable, FixedSidetable};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

impl AnalyzerIterator {
    pub unsafe fn PopOutdated(this: *mut Self) {
        while !ZoneVector::<AnalyzerIterator_StackNode>::empty(&raw const (*this).stack_) {
            if Self::IsOutdated(this, *ZoneVector::<AnalyzerIterator_StackNode>::back(&raw mut (*this).stack_)) {
                ZoneVector::<AnalyzerIterator_StackNode>::internal_pop_back_25ff7(&raw mut (*this).stack_);
            } else {
                return;
            }
        }
    }

    pub unsafe fn Next(this: *mut Self) -> *const Block {
        (*this).curr_ = *ZoneVector::<AnalyzerIterator_StackNode>::back(&raw mut (*this).stack_);
        ZoneVector::<AnalyzerIterator_StackNode>::internal_pop_back_25ff7(&raw mut (*this).stack_);
        let curr_header: *const Block = if Block::IsLoop((*this).curr_.block) {
            (*this).curr_.block
        } else {
            LoopFinder::GetLoopHeader((*this).loop_finder_, (*this).curr_.block)
        };
        // Pushing on the stack the children that are not in the same loop as Next
        // (remember that since we're doing a DFS with a Last-In-First-Out stack,
        // pushing them first on the stack means that they will be visited last).
        let mut child = (*(*this).curr_.block).base.base.LastChild() as *const Block;
        while !child.is_null() {
            if LoopFinder::GetLoopHeader((*this).loop_finder_, child) != curr_header {
                ZoneVector::<AnalyzerIterator_StackNode>::internal_push_back_T_ed28d(
                    &raw mut (*this).stack_,
                    &mut AnalyzerIterator_StackNode { block: child, generation: (*this).current_generation_ },
                );
            }
            child = (*child).base.base.NeighboringChild();
        }
        // Pushing on the stack the children that are in the same loop as Next (they
        // are pushed last, so that they will be visited first).
        let mut child = (*(*this).curr_.block).base.base.LastChild() as *const Block;
        while !child.is_null() {
            if LoopFinder::GetLoopHeader((*this).loop_finder_, child) == curr_header {
                ZoneVector::<AnalyzerIterator_StackNode>::internal_push_back_T_ed28d(
                    &raw mut (*this).stack_,
                    &mut AnalyzerIterator_StackNode { block: child, generation: (*this).current_generation_ },
                );
            }
            child = (*child).base.base.NeighboringChild();
        }
        *FixedSidetable::<usize, BlockIndex>::op_index_BlockIndex(
            &raw mut (*this).visited_.base,
            Block::index((*this).curr_.block),
        ) = (*this).current_generation_;
        // Note that PopOutdated must be called after updating {visited_}, because
        // this way, if the stack contained initially [{Bx, 1}, {Bx, 2}] (where `Bx`
        // is the same block both time and it hasn't been visited before), then we
        // popped the second entry at the begining of this function, but if we call
        // PopOutdate before updating {visited_}, then it won't pop the first entry.
        Self::PopOutdated(this);
        (*this).curr_.block
    }

    /// Schedule the loop pointed to by the current block (as a backedge)
    /// to be revisited on the next iteration.
    pub unsafe fn MarkLoopForRevisit(this: *mut Self) {
        let header = (*Operation::Cast_const::<GotoOp>(Block::turboshaft_LastOperation_Graph_ref_const_7c866(
            (*this).curr_.block,
            (*this).graph_,
        )))
        .destination as *const Block;
        (*this).current_generation_ = (*this).current_generation_.wrapping_add(1);
        ZoneVector::<AnalyzerIterator_StackNode>::internal_push_back_T_ed28d(
            &raw mut (*this).stack_,
            &mut AnalyzerIterator_StackNode { block: header, generation: (*this).current_generation_ },
        );
    }

    /// Schedule the loop pointed to by the current block (as a backedge) to be
    /// revisited on the next iteration but skip the loop header.
    pub unsafe fn MarkLoopForRevisitSkipHeader(this: *mut Self) {
        let header = (*Operation::Cast_const::<GotoOp>(Block::turboshaft_LastOperation_Graph_ref_const_7c866(
            (*this).curr_.block,
            (*this).graph_,
        )))
        .destination as *const Block;
        let mut child = (*header).base.base.LastChild() as *const Block;
        while !child.is_null() {
            ZoneVector::<AnalyzerIterator_StackNode>::internal_push_back_T_ed28d(
                &raw mut (*this).stack_,
                &mut AnalyzerIterator_StackNode {
                    block: child,
                    generation: {
                        (*this).current_generation_ = (*this).current_generation_.wrapping_add(1);
                        (*this).current_generation_
                    },
                },
            );
            child = (*child).base.base.NeighboringChild();
        }
    }
}

// AnalyzerIterator provides methods to iterate forward a Graph in a way that is
// efficient for the SnapshotTable: blocks that are close in the graphs will be
// visited somewhat consecutively (which means that the SnapshotTable shouldn't
// have to travel far).
//
// To understand why this is important, consider the following graph:
//
//                          B1 <------
//                          |\       |
//                          | \      |
//                          |  v     |
//                          |   B27---
//                          v
//                          B2 <------
//                          |\       |
//                          | \      |
//                          |  v     |
//                          |   B26---
//                          v
//                          B3 <------
//                          |\       |
//                          | \      |
//                          |  v     |
//                          |   B25---
//                          v
//                         ...
//
// If we iterate its blocks in increasing ID order, then we'll visit B1, B2,
// B3... and only afterwards will we visit the Backedges. If said backedges can
// update the loop headers snapshots, then when visiting B25, we'll decide to
// revisit starting from B3, and will revisit everything after, then same thing
// for B26 after which we'll start over from B2 (and thus even revisit B3 and
// B25), etc, leading to a quadratic (in the number of blocks) analysis.
//
// Instead, the visitation order offered by AnalyzerIterator is a BFS in the
// dominator tree (ie, after visiting a node, AnalyzerIterator visit the nodes
// it dominates), with an subtlety for loops: when a node dominates multiple
// nodes, successors that are in the same loop as the current node are visited
// before nodes that are in outer loops.
// In the example above, the visitation order would thus be B1, B27, B2, B26,
// B3, B25.
//
// The MarkLoopForRevisit method can be used when visiting a backedge to
// instruct AnalyzerIterator that the loop to which this backedge belongs should
// be revisited. All of the blocks of this loop will then be revisited.
//
// Implementation details for revisitation of loops:
//
// In order to avoid visiting loop exits (= blocks whose dominator is in a loop
// but which aren't themselves in the loop) multiple times, the stack of Blocks
// to visit contains pairs of "block, generation". Additionally, we have a
// global {current_generation_} counter, which is incremented when we revisit a
// loop. When visiting a block, we record in {visited_} that it has been visited
// at {current_generation_}. When we pop a block from the stack and its
// "generation" field is less than what is recorded in {visited_}, then we skip
// it. On the other hand, if its "generation" field is greater than the one
// recorded in {visited_}, it means that we've revisited a loop since the last
// time we visited this block, so we should revisit it as well.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnalyzerIterator {
    pub graph_: *const Graph,
    pub loop_finder_: *const LoopFinder,
    pub current_generation_: usize,
    /// The last block returned by Next.
    pub curr_: AnalyzerIterator_StackNode,
    /// {visited_} maps BlockIndex to the generation they were visited with. If a
    /// Block has been visited with a generation `n`, then we never want to revisit
    /// it with a generation `k` when `k <= n`.
    pub visited_: FixedBlockSidetable<usize>,
    /// The stack of blocks that are left to visit. We maintain the invariant that
    /// the .back() of {stack_} is never out-dated (ie, its generation is always
    /// greater than the generation for its node recorded in {visited_}), so that
    /// "Next" can simply check whether {stack_} is empty or not.
    pub stack_: ZoneVector<AnalyzerIterator_StackNode>,
}

impl rt::Destroy for AnalyzerIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut AnalyzerIterator) { AnalyzerIterator::dtor(this) }
}

impl AnalyzerIterator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn ctor(this: *mut Self, phase_zone: *mut Zone, graph: *const Graph, loop_finder: *const LoopFinder) {
        (*this).graph_ = graph;
        (*this).loop_finder_ = loop_finder;
        (*this).current_generation_ = Self::kGenerationForFirstVisit;
        (*this).curr_ = AnalyzerIterator_StackNode { block: std::ptr::null::<Block>(), generation: 0 };
        (*this).visited_ = FixedBlockSidetable::<usize>::new_T(
            Graph::block_count(graph) as usize,
            Self::kNotVisitedGeneration,
            phase_zone,
        );
        (*this).stack_ = ZoneVector::<AnalyzerIterator_StackNode>::new(phase_zone);
        ZoneVector::<AnalyzerIterator_StackNode>::internal_push_back_T_ed28d(
            &raw mut (*this).stack_,
            &mut AnalyzerIterator_StackNode {
                block: Graph::StartBlock_const(graph),
                generation: Self::kGenerationForFirstVisit,
            },
        );
    }

    #[inline]
    pub unsafe fn HasNext(this: *const Self) -> bool {
        !ZoneVector::<AnalyzerIterator_StackNode>::empty(&raw const (*this).stack_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnalyzerIterator_StackNode {
    pub block: *const Block,
    pub generation: usize,
}

impl AnalyzerIterator {
    pub const kNotVisitedGeneration: usize = 0;

    pub const kGenerationForFirstVisit: usize = 1;

    #[inline]
    pub unsafe fn IsOutdated(this: *const Self, node: AnalyzerIterator_StackNode) -> bool {
        *FixedSidetable::<usize, BlockIndex>::op_index_BlockIndex_const(
            &raw const (*this).visited_.base,
            Block::index(node.block),
        ) >= node.generation
    }
}

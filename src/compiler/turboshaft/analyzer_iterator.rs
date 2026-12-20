// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/analyzer-iterator.cc, src/compiler/turboshaft/analyzer-iterator.h

use std::ptr;
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::loop_finder::LoopFinder;
use crate::src::compiler::turboshaft::operations::{GotoOp, Operation};
use crate::src::compiler::turboshaft::sidetable::{FixedBlockSidetable, FixedSidetable};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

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
// The mark_loop_for_revisit method can be used when visiting a backedge to
// instruct AnalyzerIterator that the loop to which this backedge belongs should
// be revisited. All of the blocks of this loop will then be revisited.
//
// Implementation details for revisitation of loops:
//
// In order to avoid visiting loop exits (= blocks whose dominator is in a loop
// but which aren't themselves in the loop) multiple times, the stack of Blocks
// to visit contains pairs of "block, generation". Additionally, we have a
// global {current_generation} counter, which is incremented when we revisit a
// loop. When visiting a block, we record in {visited_} that it has been visited
// at {current_generation}. When we pop a block from the stack and its
// "generation" field is less than what is recorded in {visited}, then we skip
// it. On the other hand, if its "generation" field is greater than the one
// recorded in {visited}, it means that we've revisited a loop since the last
// time we visited this block, so we should revisit it as well.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnalyzerIterator {
    pub graph: *const Graph,
    pub loop_finder: *const LoopFinder,
    pub current_generation: usize,
    /// The last block returned by Next.
    pub curr: StackNode,
    /// {visited} maps BlockIndex to the generation they were visited with. If a
    /// Block has been visited with a generation `n`, then we never want to revisit
    /// it with a generation `k` when `k <= n`.
    pub visited: FixedBlockSidetable<usize>,
    /// The stack of blocks that are left to visit. We maintain the invariant that
    /// the .back() of {stack} is never out-dated (ie, its generation is always
    /// greater than the generation for its node recorded in {visited}), so that
    /// "Next" can simply check whether {stack} is empty or not.
    pub stack: ZoneVector<StackNode>,
}

impl AnalyzerIterator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackNode {
    pub block: *const Block,
    pub generation: usize,
}

impl AnalyzerIterator {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        phase_zone: *mut Zone,
        graph: *const Graph,
        loop_finder: *const LoopFinder,
    ) {
        (*this).graph = graph;
        (*this).loop_finder = loop_finder;
        (*this).current_generation = Self::GENERATION_FOR_FIRST_VISIT;
        (*this).curr = StackNode { block: ptr::null(), generation: 0 };
        (*this).visited = FixedBlockSidetable::with_initial_value(
            Graph::block_count(graph) as usize,
            Self::NOT_VISITED_GENERATION,
            phase_zone,
        );
        (*this).stack = ZoneVector::new(phase_zone);
        ZoneVector::push_back(
            &raw mut (*this).stack,
            &mut StackNode { block: Graph::start_block(graph), generation: Self::GENERATION_FOR_FIRST_VISIT },
        );
    }

    #[inline]
    // DCHECK_IMPLIES(!stack.empty(), !is_outdated(stack.back()));
    pub unsafe fn has_next(this: *const Self) -> bool { !ZoneVector::empty(&raw const (*this).stack) }

    pub const NOT_VISITED_GENERATION: usize = 0;

    pub const GENERATION_FOR_FIRST_VISIT: usize = 1;

    #[inline]
    pub unsafe fn is_outdated(this: *const Self, node: StackNode) -> bool {
        *FixedSidetable::index(&raw const (*this).visited.base, Block::index(node.block)) >= node.generation
    }
}

impl rt::Destroy for AnalyzerIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut AnalyzerIterator) { AnalyzerIterator::destroy(this) }
}

impl AnalyzerIterator {
    pub unsafe fn pop_outdated(this: *mut Self) {
        while !ZoneVector::empty(&raw const (*this).stack) {
            if Self::is_outdated(this, *ZoneVector::back_mut(&raw mut (*this).stack)) {
                ZoneVector::pop_back(&raw mut (*this).stack);
            } else {
                return;
            }
        }
    }

    pub unsafe fn next(this: *mut Self) -> *const Block {
        rt::dcheck!(Self::has_next(this));
        // DCHECK(!is_outdated(stack.back()));
        (*this).curr = *ZoneVector::back_mut(&raw mut (*this).stack);
        ZoneVector::pop_back(&raw mut (*this).stack);
        let curr_header: *const Block = if Block::is_loop((*this).curr.block) {
            (*this).curr.block
        } else {
            LoopFinder::get_loop_header((*this).loop_finder, (*this).curr.block)
        };
        // Pushing on the stack the children that are not in the same loop as Next
        // (remember that since we're doing a DFS with a Last-In-First-Out stack,
        // pushing them first on the stack means that they will be visited last).
        let mut child = (*(*this).curr.block).base.base.last_child() as *const Block;
        while !child.is_null() {
            if LoopFinder::get_loop_header((*this).loop_finder, child) != curr_header {
                ZoneVector::push_back(
                    &raw mut (*this).stack,
                    &mut StackNode { block: child, generation: (*this).current_generation },
                );
            }
            child = (*child).base.base.neighboring_child();
        }
        // Pushing on the stack the children that are in the same loop as Next (they
        // are pushed last, so that they will be visited first).
        let mut child = (*(*this).curr.block).base.base.last_child() as *const Block;
        while !child.is_null() {
            if LoopFinder::get_loop_header((*this).loop_finder, child) == curr_header {
                ZoneVector::push_back(
                    &raw mut (*this).stack,
                    &mut StackNode { block: child, generation: (*this).current_generation },
                );
            }
            child = (*child).base.base.neighboring_child();
        }
        *FixedSidetable::index_mut(&raw mut (*this).visited.base, Block::index((*this).curr.block)) =
            (*this).current_generation;
        // Note that pop_outdated must be called after updating {visited}, because
        // this way, if the stack contained initially [{Bx, 1}, {Bx, 2}] (where `Bx`
        // is the same block both time and it hasn't been visited before), then we
        // popped the second entry at the begining of this function, but if we call
        // PopOutdate before updating {visited}, then it won't pop the first entry.
        Self::pop_outdated(this);
        (*this).curr.block
    }

    /// Schedule the loop pointed to by the current block (as a backedge)
    /// to be revisited on the next iteration.
    pub unsafe fn mark_loop_for_revisit(this: *mut Self) {
        rt::dcheck!(!(*this).curr.block.is_null());
        rt::dcheck!((*this).curr.generation != Self::NOT_VISITED_GENERATION);
        // DCHECK(curr.block->HasBackedge(graph));
        let header = (*Operation::cast::<GotoOp>(Block::last_operation((*this).curr.block, (*this).graph))).destination
            as *const Block;
        (*this).current_generation = (*this).current_generation.wrapping_add(1);
        ZoneVector::push_back(
            &raw mut (*this).stack,
            &mut StackNode { block: header, generation: (*this).current_generation },
        );
    }

    /// Schedule the loop pointed to by the current block (as a backedge) to be
    /// revisited on the next iteration but skip the loop header.
    pub unsafe fn mark_loop_for_revisit_skip_header(this: *mut Self) {
        rt::dcheck!(!(*this).curr.block.is_null());
        rt::dcheck!((*this).curr.generation != Self::NOT_VISITED_GENERATION);
        // DCHECK(curr.block->HasBackedge(graph));
        let header = (*Operation::cast::<GotoOp>(Block::last_operation((*this).curr.block, (*this).graph))).destination
            as *const Block;
        let mut child = (*header).base.base.last_child() as *const Block;
        while !child.is_null() {
            ZoneVector::push_back(
                &raw mut (*this).stack,
                &mut StackNode {
                    block: child,
                    generation: {
                        (*this).current_generation = (*this).current_generation.wrapping_add(1);
                        (*this).current_generation
                    },
                },
            );
            child = (*child).base.base.neighboring_child();
        }
    }
}

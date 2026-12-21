// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/analyzer-iterator.cc, src/compiler/turboshaft/analyzer-iterator.h

use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::loop_finder::LoopFinder;
use crate::src::compiler::turboshaft::operations::GotoOp;
use crate::src::compiler::turboshaft::sidetable::FixedBlockSidetable;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};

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
    pub graph: Ptr<Graph>,
    pub loop_finder: Ptr<LoopFinder>,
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
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackNode {
    pub block: Ptr<Block>,
    pub generation: usize,
}

impl AnalyzerIterator {
    #[inline]
    pub unsafe fn construct(&self, phase_zone: Ptr<Zone>, graph: Ptr<Graph>, loop_finder: Ptr<LoopFinder>) {
        self.m().graph = graph;
        self.m().loop_finder = loop_finder;
        self.m().current_generation = Self::GENERATION_FOR_FIRST_VISIT;
        self.m().curr = StackNode { block: Ptr::null(), generation: 0 };
        self.m().visited = FixedBlockSidetable::with_initial_value(
            graph.block_count() as usize,
            Self::NOT_VISITED_GENERATION,
            phase_zone,
        );
        self.m().stack = ZoneVector::<StackNode>::new(phase_zone);
        self.stack.push_back(Ptr::to(&mut StackNode {
            block: graph.start_block(),
            generation: Self::GENERATION_FOR_FIRST_VISIT,
        }));
    }

    #[inline]
    // DCHECK_IMPLIES(!stack.empty(), !is_outdated(stack.back()));
    pub unsafe fn has_next(&self) -> bool { !self.stack.empty() }

    pub const NOT_VISITED_GENERATION: usize = 0;

    pub const GENERATION_FOR_FIRST_VISIT: usize = 1;

    #[inline]
    pub unsafe fn is_outdated(&self, node: StackNode) -> bool {
        *self.visited.index(node.block.index()) >= node.generation
    }
}

impl rt::Destroy for AnalyzerIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut AnalyzerIterator) { AnalyzerIterator::destroy(&*this) }
}

impl AnalyzerIterator {
    pub unsafe fn pop_outdated(&self) {
        while !self.stack.empty() {
            if self.is_outdated(*self.stack.back_mut()) {
                self.stack.pop_back();
            } else {
                return;
            }
        }
    }

    pub unsafe fn next(&self) -> Ptr<Block> {
        rt::dcheck!(self.has_next());
        // DCHECK(!is_outdated(stack.back()));
        self.m().curr = *self.stack.back_mut();
        self.stack.pop_back();
        let curr_header: Ptr<Block> =
            if self.curr.block.is_loop() { self.curr.block } else { self.loop_finder.get_loop_header(self.curr.block) };
        // Pushing on the stack the children that are not in the same loop as Next
        // (remember that since we're doing a DFS with a Last-In-First-Out stack,
        // pushing them first on the stack means that they will be visited last).
        let mut child = self.curr.block.last_child();
        while !child.is_null() {
            if self.loop_finder.get_loop_header(child) != curr_header {
                self.stack.push_back(Ptr::to(&mut StackNode { block: child, generation: self.current_generation }));
            }
            child = child.neighboring_child();
        }
        // Pushing on the stack the children that are in the same loop as Next (they
        // are pushed last, so that they will be visited first).
        let mut child = self.curr.block.last_child();
        while !child.is_null() {
            if self.loop_finder.get_loop_header(child) == curr_header {
                self.stack.push_back(Ptr::to(&mut StackNode { block: child, generation: self.current_generation }));
            }
            child = child.neighboring_child();
        }
        *self.visited.index_mut(self.curr.block.index()).m() = self.current_generation;
        // Note that pop_outdated must be called after updating {visited}, because
        // this way, if the stack contained initially [{Bx, 1}, {Bx, 2}] (where `Bx`
        // is the same block both time and it hasn't been visited before), then we
        // popped the second entry at the begining of this function, but if we call
        // PopOutdate before updating {visited}, then it won't pop the first entry.
        self.pop_outdated();
        self.curr.block
    }

    /// Schedule the loop pointed to by the current block (as a backedge)
    /// to be revisited on the next iteration.
    pub unsafe fn mark_loop_for_revisit(&self) {
        rt::dcheck!(!self.curr.block.is_null());
        rt::dcheck!(self.curr.generation != Self::NOT_VISITED_GENERATION);
        // DCHECK(curr.block->HasBackedge(graph));
        let header = (*self.curr.block.last_operation(self.graph)).cast::<GotoOp>().destination;
        self.stack.push_back(Ptr::to(&mut StackNode {
            block: header,
            generation: {
                self.m().current_generation = self.current_generation.wrapping_add(1);
                self.current_generation
            },
        }));
    }

    /// Schedule the loop pointed to by the current block (as a backedge) to be
    /// revisited on the next iteration but skip the loop header.
    pub unsafe fn mark_loop_for_revisit_skip_header(&self) {
        rt::dcheck!(!self.curr.block.is_null());
        rt::dcheck!(self.curr.generation != Self::NOT_VISITED_GENERATION);
        // DCHECK(curr.block->HasBackedge(graph));
        let header = (*self.curr.block.last_operation(self.graph)).cast::<GotoOp>().destination;
        let mut child = header.last_child();
        while !child.is_null() {
            self.stack.push_back(Ptr::to(&mut StackNode {
                block: child,
                generation: {
                    self.m().current_generation = self.current_generation.wrapping_add(1);
                    self.current_generation
                },
            }));
            child = child.neighboring_child();
        }
    }
}

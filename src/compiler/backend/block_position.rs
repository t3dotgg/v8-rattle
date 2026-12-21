// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/block-position.cc, src/compiler/backend/block-position.h

use crate::lib::set::SetRpoNumberAllocator;
use crate::lib::tree::ne_tree_const_iterator;
use crate::lib::utility::pair;
use crate::src::base::logging::check;
use crate::src::compiler::backend::instruction::{InstructionBlock, InstructionSequence, RpoNumber};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{InstructionBlocks, IntVector};
use rt::{Place as _, Ptr, Text as _};

/// Reorder InstructionBlocks using pgo execution count. The algorithm is based
/// on Pettis-Hansen (P.H.) code positioning heuristics using the top-down
/// approach. It starts by placing the entry block, thereafter selecting the best
/// successor from last placed block with the largest execution count as long as
/// it has not already been placed. If no more successors can be selected from
/// last block, pick the unselected block with largest connection to the selected
/// blocks. This contnues until all basic blocks are placed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockPositionNumberer {
    pub code: Ptr<InstructionSequence>,
    pub zone: Ptr<Zone>,
}

impl BlockPositionNumberer {
    #[inline]
    pub unsafe fn new(sequence: Ptr<InstructionSequence>, zone: Ptr<Zone>) -> Self { Self { code: sequence, zone } }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }

    /// Get best unvisited successor.
    pub unsafe fn get_best_successor(
        &self,
        block: Ptr<InstructionBlock>,
        visited: Ptr<SetRpoNumberAllocator>,
    ) -> pair<Ptr<InstructionBlock>, usize> {
        let mut best_succ: Ptr<InstructionBlock> = Ptr::null();
        let mut best_execution_count: usize = 0;
        if block.successor_count() == 1 {
            let index = *block.successors().index(0);
            if !visited.contains(index.p()) {
                best_succ = self.instruction_block_at(index);
                best_execution_count = block.pgo_execution_count();
            }
            return pair::with_u1(best_succ, best_execution_count);
        }
        let range = block.successors();
        for index in rt::values(range.begin(), range.end()) {
            if visited.contains(index.p()) {
                continue;
            }
            let succ = self.instruction_block_at(index);
            // In split form, when block has multiple successors, the successor won't
            // have multiple predecessors.
            let succ_count = succ.pgo_execution_count();
            // We dont miss succ with zero count.
            if succ_count > best_execution_count || best_succ.is_null() {
                best_execution_count = succ_count;
                best_succ = succ;
            }
        }
        pair::with_u1(best_succ, best_execution_count)
    }

    pub unsafe fn get_best_successor_from_placed_blocks(
        &self,
        visited: Ptr<SetRpoNumberAllocator>,
    ) -> Ptr<InstructionBlock> {
        let mut best_succ: Ptr<InstructionBlock> = Ptr::null();
        let mut best_execution_count: usize = 0;
        let begin = visited.begin_2();
        let end = visited.end_2();
        while ne_tree_const_iterator(begin, end) {
            'next: {
                let index = *begin.deref();
                let block = self.instruction_block_at(index);
                let pair { first: succ, second: succ_count } = self.get_best_successor(block, visited);
                if succ.is_null() {
                    break 'next;
                }
                //  We dont miss succ with zero count.
                if succ_count > best_execution_count || best_succ.is_null() {
                    best_execution_count = succ_count;
                    best_succ = succ;
                }
            }
            begin.inc();
        }
        best_succ
    }

    pub unsafe fn compute_topdown_position(&self, ret: Ptr<IntVector>, entry: Ptr<InstructionBlock>) {
        *ret.m() = IntVector::with_size_i32(self.code.instruction_blocks().size(), self.zone());
        let mut index: usize = 0;
        let mut start = entry;
        rt::object!(visited = SetRpoNumberAllocator::construct());
        while !start.is_null() {
            // Get blocks from start's successors.
            let mut next = start;
            while !next.is_null() {
                check!(index < ret.size(), c"index < block_permutation.size()");
                *ret.index_mut({
                    let v = index;
                    index += 1;
                    v
                })
                .m() = next.rpo_number().to_int();
                visited.insert_move_4(Ptr::to(&mut next.rpo_number()));
                let result = self.get_best_successor(next, visited);
                next = result.first;
            }
            // Find new start from connected blocks.
            start = self.get_best_successor_from_placed_blocks(visited);
        }
        check!(visited.size() == ret.size(), c"visited.size() == block_permutation.size()");
    }

    pub unsafe fn instruction_blocks(&self) -> Ptr<InstructionBlocks> { self.code.instruction_blocks() }

    pub unsafe fn instruction_block_at(&self, rpo_number: RpoNumber) -> Ptr<InstructionBlock> {
        self.code.instruction_block_at_mut(rpo_number)
    }

    pub unsafe fn compute_profile_guided_block_position(&self, ret: Ptr<IntVector>) {
        let entry = *self.instruction_blocks().at(0);
        self.compute_topdown_position(ret, entry);
    }
}

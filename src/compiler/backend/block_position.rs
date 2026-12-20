// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/block-position.cc, src/compiler/backend/block-position.h

use crate::lib::memory::allocator;
use crate::lib::set::SetRpoNumberAllocator;
use crate::lib::tree::{TreeConstIteratorRpoNumber, __tree_node_2, ne_tree_const_iterator};
use crate::lib::utility::pair;
use crate::src::base::logging::check;
use crate::src::compiler::backend::instruction::{InstructionBlock, InstructionSequence, RpoNumber};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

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
    pub code: *mut InstructionSequence,
    pub zone: *mut Zone,
}

impl BlockPositionNumberer {
    #[inline]
    pub unsafe fn new(sequence: *mut InstructionSequence, zone: *mut Zone) -> Self { Self { code: sequence, zone } }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone }

    /// Get best unvisited successor.
    pub unsafe fn get_best_successor(
        this: *const Self,
        block: *const InstructionBlock,
        visited: *const SetRpoNumberAllocator,
    ) -> pair<*const InstructionBlock, usize> {
        let mut best_succ: *const InstructionBlock = std::ptr::null::<InstructionBlock>();
        let mut best_execution_count: usize = 0;
        if InstructionBlock::successor_count(block) == 1 {
            let index = *ZoneVector::<RpoNumber>::index_const(InstructionBlock::successors_const(block), 0);
            if !SetRpoNumberAllocator::contains::<__tree_node_2<RpoNumber>, (), ()>(visited, &raw const index) {
                best_succ = Self::instruction_block_at(this, index);
                best_execution_count = InstructionBlock::pgo_execution_count(block);
            }
            return pair::with_u1(best_succ, best_execution_count);
        }
        let range = InstructionBlock::successors_const(block);
        for index in rt::values(ZoneVector::<RpoNumber>::begin_const(range), ZoneVector::<RpoNumber>::end_const(range))
        {
            if SetRpoNumberAllocator::contains::<__tree_node_2<RpoNumber>, (), ()>(visited, &raw const index) {
                continue;
            }
            let succ = Self::instruction_block_at(this, index);
            // In split form, when block has multiple successors, the successor won't
            // have multiple predecessors.
            let succ_count = InstructionBlock::pgo_execution_count(succ);
            // We dont miss succ with zero count.
            if succ_count > best_execution_count || best_succ.is_null() {
                best_execution_count = succ_count;
                best_succ = succ;
            }
        }
        pair::with_u1(best_succ, best_execution_count)
    }

    pub unsafe fn get_best_successor_from_placed_blocks(
        this: *const Self,
        visited: *const SetRpoNumberAllocator,
    ) -> *const InstructionBlock {
        let mut best_succ: *const InstructionBlock = std::ptr::null::<InstructionBlock>();
        let mut best_execution_count: usize = 0;
        let mut begin = SetRpoNumberAllocator::begin_const_2(visited);
        let end = SetRpoNumberAllocator::end_const_2(visited);
        while ne_tree_const_iterator::<RpoNumber, __tree_node_2<RpoNumber>>(begin, end) {
            'next: {
                let index = *TreeConstIteratorRpoNumber::deref::<RpoNumber>(&raw const begin);
                let block = Self::instruction_block_at(this, index) as *const InstructionBlock;
                let pair { first: succ, second: succ_count } = Self::get_best_successor(this, block, visited);
                if succ.is_null() {
                    break 'next;
                }
                //  We dont miss succ with zero count.
                if succ_count > best_execution_count || best_succ.is_null() {
                    best_execution_count = succ_count;
                    best_succ = succ;
                }
            }
            TreeConstIteratorRpoNumber::inc(&raw mut begin);
        }
        best_succ
    }

    pub unsafe fn compute_topdown_position(ret: *mut ZoneVector<i32>, this: *mut Self, entry: *const InstructionBlock) {
        *ret = ZoneVector::<i32>::with_size_i32(
            ZoneVector::<*mut InstructionBlock>::size(InstructionSequence::instruction_blocks((*this).code)),
            Self::zone(this),
        );
        let mut index: usize = 0;
        let mut start = entry;
        rt::object!(visited = SetRpoNumberAllocator::construct());
        while !start.is_null() {
            // Get blocks from start's successors.
            let mut next = start;
            while !next.is_null() {
                check!(index < ZoneVector::<i32>::size(ret), c"index < block_permutation.size()");
                let v = index;
                index += 1;
                *ZoneVector::<i32>::index(ret, v) = InstructionBlock::rpo_number(next).to_int();
                SetRpoNumberAllocator::insert_move_move_2::<
                    __tree_node_2<RpoNumber>,
                    (),
                    (),
                    allocator<__tree_node_2<RpoNumber>>,
                >(visited, &mut InstructionBlock::rpo_number(next));
                let result = Self::get_best_successor(this, next, visited);
                next = result.first;
            }
            // Find new start from connected blocks.
            start = Self::get_best_successor_from_placed_blocks(this, visited);
        }
        check!(
            SetRpoNumberAllocator::size(visited) == ZoneVector::<i32>::size(ret),
            c"visited.size() == block_permutation.size()"
        );
    }

    pub unsafe fn instruction_blocks(this: *const Self) -> *const ZoneVector<*mut InstructionBlock> {
        InstructionSequence::instruction_blocks((*this).code)
    }

    pub unsafe fn instruction_block_at(this: *const Self, rpo_number: RpoNumber) -> *mut InstructionBlock {
        InstructionSequence::instruction_block_at((*this).code, rpo_number)
    }

    pub unsafe fn compute_profile_guided_block_position(ret: *mut ZoneVector<i32>, this: *mut Self) {
        let entry = *ZoneVector::<*mut InstructionBlock>::at_const(Self::instruction_blocks(this), 0)
            as *const InstructionBlock;
        Self::compute_topdown_position(ret, this, entry);
    }
}

// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/block-position.cc, src/compiler/backend/block-position.h

use crate::lib::__tree::{__Cr___tree_node_51565, __Cr_op_ne_T_T_76893, __tree_const_iterator_RpoNumber_8633};
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, pair};
use crate::lib::set::set_RpoNumber;
use crate::src::base::logging::V8_Fatal;
use crate::src::compiler::backend::instruction::{InstructionBlock, InstructionSequence, RpoNumber};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

impl BlockPositionNumberer {
    /// Get best unvisited successor.
    pub unsafe fn GetBestSuccessor(
        this: *const Self,
        block: *const InstructionBlock,
        visited: *const set_RpoNumber,
    ) -> pair<*const InstructionBlock, usize> {
        let mut best_succ: *const InstructionBlock = std::ptr::null::<InstructionBlock>();
        let mut best_execution_count: usize = 0;
        if InstructionBlock::SuccessorCount(block) == 1 {
            let index = *ZoneVector::<RpoNumber>::op_index_const(InstructionBlock::successors_const(block), 0);
            if !set_RpoNumber::contains_RpoNumber_ref(visited, &raw const index) {
                best_succ = Self::InstructionBlockAt(this, index);
                best_execution_count = InstructionBlock::pgo_execution_count(block);
            }
            return pair::<*const InstructionBlock, usize>::__Cr_new_T_T_155_a811d(best_succ, best_execution_count);
        }
        let range_1 = InstructionBlock::successors_const(block);
        for index in
            rt::values(ZoneVector::<RpoNumber>::begin_const(range_1), ZoneVector::<RpoNumber>::end_const(range_1))
        {
            if set_RpoNumber::contains_RpoNumber_ref(visited, &raw const index) {
                continue;
            }
            let succ = Self::InstructionBlockAt(this, index);
            // In split form, when block has multiple successors, the successor won't
            // have multiple predecessors.
            let succ_count = InstructionBlock::pgo_execution_count(succ);
            // We dont miss succ with zero count.
            if succ_count > best_execution_count || best_succ.is_null() {
                best_execution_count = succ_count;
                best_succ = succ;
            }
        }
        pair::<*const InstructionBlock, usize>::__Cr_new_T_T_155_a811d(best_succ, best_execution_count)
    }

    pub unsafe fn GetBestSuccessorFromPlacedBlocks(
        this: *const Self,
        visited: *const set_RpoNumber,
    ) -> *const InstructionBlock {
        let mut best_succ: *const InstructionBlock = std::ptr::null::<InstructionBlock>();
        let mut best_execution_count: usize = 0;
        let mut begin_1 =
            set_RpoNumber::__Cr_begin_const_c3da7::<__Cr___tree_node_51565<RpoNumber, RpoNumber>>(visited);
        let end_1 = set_RpoNumber::__Cr_end_const_3a711::<__Cr___tree_node_51565<RpoNumber, RpoNumber>>(visited);
        while __Cr_op_ne_T_T_76893::<RpoNumber, __Cr___tree_node_51565<RpoNumber, RpoNumber>>(begin_1, end_1) {
            'next: {
                let index = *__tree_const_iterator_RpoNumber_8633::__Cr_op_deref_const_d92db(&raw const begin_1);
                let block = Self::InstructionBlockAt(this, index) as *const InstructionBlock;
                let mut parts = Self::GetBestSuccessor(this, block, visited);
                let succ = __Cr_get_T_610_8d36b::<*const InstructionBlock, usize>(&raw mut parts);
                let succ_count = __Cr_get_T_610_04e97::<*const InstructionBlock, usize>(&raw mut parts);
                if (*succ).is_null() {
                    break 'next;
                }
                //  We dont miss succ with zero count.
                if *succ_count > best_execution_count || best_succ.is_null() {
                    best_execution_count = *succ_count;
                    best_succ = *succ;
                }
            }
            __tree_const_iterator_RpoNumber_8633::op_inc(&raw mut begin_1);
        }
        best_succ
    }

    pub unsafe fn ComputeTopdownPosition(ret: *mut ZoneVector<i32>, this: *mut Self, entry: *const InstructionBlock) {
        *ret = ZoneVector::<i32>::internal_new_usize_Zone_ptr_a5152(
            ZoneVector::<*mut InstructionBlock>::size(InstructionSequence::instruction_blocks((*this).code_)),
            Self::zone(this),
        );
        let mut index: usize = 0;
        let mut start = entry;
        rt::local!(visited, set_RpoNumber);
        set_RpoNumber::ctor(visited);
        let _visited = rt::guard(visited);
        while !start.is_null() {
            // Get blocks from start's successors.
            let mut next = start;
            while !next.is_null() {
                rt::check!(index < ZoneVector::<i32>::size(ret), V8_Fatal, c"index < block_permutation.size()");
                let v_1 = index;
                index = v_1.wrapping_add(1);
                *ZoneVector::<i32>::op_index(ret, v_1) = InstructionBlock::rpo_number(next).ToInt();
                set_RpoNumber::__Cr_insert_RpoNumber_ref_458c2(visited, &mut InstructionBlock::rpo_number(next));
                let result = Self::GetBestSuccessor(this, next, visited);
                next = result.first;
            }
            // Find new start from connected blocks.
            start = Self::GetBestSuccessorFromPlacedBlocks(this, visited);
        }
        rt::check!(
            set_RpoNumber::__Cr_size_const_35003(visited) == ZoneVector::<i32>::size(ret),
            V8_Fatal,
            c"visited.size() == block_permutation.size()"
        );
    }

    pub unsafe fn instruction_blocks(this: *const Self) -> *const ZoneVector<*mut InstructionBlock> {
        InstructionSequence::instruction_blocks((*this).code_)
    }

    pub unsafe fn InstructionBlockAt(this: *const Self, rpo_number: RpoNumber) -> *mut InstructionBlock {
        InstructionSequence::InstructionBlockAt((*this).code_, rpo_number)
    }

    pub unsafe fn ComputeProfileGuidedBlockPosition(ret: *mut ZoneVector<i32>, this: *mut Self) {
        let entry = *ZoneVector::<*mut InstructionBlock>::at_const(Self::instruction_blocks(this), 0)
            as *const InstructionBlock;
        Self::ComputeTopdownPosition(ret, this, entry);
    }
}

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
    pub code_: *mut InstructionSequence,
    pub zone_: *mut Zone,
}

impl BlockPositionNumberer {
    #[inline]
    pub unsafe fn new(sequence: *mut InstructionSequence, zone: *mut Zone) -> Self {
        Self { code_: sequence, zone_: zone }
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone_ }
}

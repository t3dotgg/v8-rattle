// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/move-optimizer.cc, src/compiler/backend/move-optimizer.h

use crate::lib::__algorithm::sort::sort_MoveOperands_ptr_ptr_fn;
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_76855, __Cr_get_T_610_8d36b};
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::src::base::small_map::{SmallMap_c691, SmallMap_c691_iterator, SmallMap_efe5, SmallMap_efe5_iterator};
use crate::src::codegen::machine_type::machine_representation;
use crate::src::compiler::backend::instruction::{
    Instruction, InstructionBlock, InstructionOperand, InstructionSequence, LocationOperand, MoveOperands,
    ParallelMove, RpoNumber,
};
use crate::src::copies::lib::tuple::{op_eq_aa5d, tie_a4f4};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{SmallZoneMap_MoveKey_Dummy_16, SmallZoneMap_MoveKey_usize_16, ZoneVector};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveKey {
    pub source: InstructionOperand,
    pub destination: InstructionOperand,
}

impl MoveKey {
    #[inline]
    pub unsafe fn op_lt(this: *const Self, other: *const Self) -> bool {
        if InstructionOperand::op_ne(&raw const (*this).source, &raw const (*other).source) {
            return (*this).source.Compare((*other).source);
        }
        (*this).destination.Compare((*other).destination)
    }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        op_eq_aa5d(
            &tie_a4f4(&raw const (*this).source, &raw const (*this).destination),
            &tie_a4f4(&raw const (*other).source, &raw const (*other).destination),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandSet {
    pub set_: *mut ZoneVector<InstructionOperand>,
}

impl OperandSet {
    #[inline]
    pub unsafe fn new(buffer: *mut ZoneVector<InstructionOperand>) -> Self {
        let this = Self { set_: buffer };
        ZoneVector::<InstructionOperand>::internal_clear_b4641(buffer);
        this
    }

    #[inline]
    pub unsafe fn InsertOp(this: *mut Self, op: *const InstructionOperand) {
        ZoneVector::<InstructionOperand>::internal_push_back_T_8c5cf((*this).set_, op);
    }

    #[inline]
    pub unsafe fn ContainsOpOrAlias(self, op: *const InstructionOperand) -> bool {
        for elem in rt::each(
            ZoneVector::<InstructionOperand>::begin(self.set_),
            ZoneVector::<InstructionOperand>::end(self.set_),
        ) {
            if InstructionOperand::InterferesWith(elem, op) {
                return true;
            }
        }
        false
    }
}

pub unsafe fn FindFirstNonEmptySlot(instr: *const Instruction) -> i32 {
    let mut i = Instruction::FIRST_GAP_POSITION as i32;
    while i <= Instruction::LAST_GAP_POSITION as i32 {
        'next: {
            let moves = *Instruction::parallel_moves_const(instr).offset(i as isize);
            if moves.is_null() {
                break 'next;
            }
            for move_ in rt::values(
                ZoneVector::<*mut MoveOperands>::begin(moves as *mut ZoneVector<*mut MoveOperands>),
                ZoneVector::<*mut MoveOperands>::end(moves as *mut ZoneVector<*mut MoveOperands>),
            ) {
                if !MoveOperands::IsRedundant(move_) {
                    return i;
                }
                MoveOperands::Eliminate(move_);
            }
            ZoneVector::<*mut MoveOperands>::internal_clear_b4641(moves as *mut ZoneVector<*mut MoveOperands>); // Clear this redundant move.
        }
        i = i.wrapping_add(1);
    }
    i
}

impl MoveOptimizer {
    pub unsafe fn ctor(this: *mut Self, local_zone: *mut Zone, code: *mut InstructionSequence) {
        (*this).local_zone_ = local_zone;
        (*this).code_ = code;
        (*this).local_vector_ = ZoneVector::<*mut MoveOperands>::new(local_zone);
        (*this).operand_buffer1 = ZoneVector::<InstructionOperand>::new(local_zone);
        (*this).operand_buffer2 = ZoneVector::<InstructionOperand>::new(local_zone);
    }

    pub unsafe fn Run(this: *mut Self) {
        let range_1 = InstructionSequence::instructions(Self::code(this));
        for instruction in rt::values(
            ZoneVector::<*mut Instruction>::begin_const(range_1),
            ZoneVector::<*mut Instruction>::end_const(range_1),
        ) {
            Self::CompressGaps(this, instruction);
        }
        let range_2 = InstructionSequence::instruction_blocks(Self::code(this));
        for block in rt::values(
            ZoneVector::<*mut InstructionBlock>::begin_const(range_2),
            ZoneVector::<*mut InstructionBlock>::end_const(range_2),
        ) {
            Self::CompressBlock(this, block);
        }
        let range_3 = InstructionSequence::instruction_blocks(Self::code(this));
        for block in rt::values(
            ZoneVector::<*mut InstructionBlock>::begin_const(range_3),
            ZoneVector::<*mut InstructionBlock>::end_const(range_3),
        ) {
            if InstructionBlock::PredecessorCount(block) <= 1 {
                continue;
            }
            if !InstructionBlock::IsDeferred(block) {
                let mut has_only_deferred = true;
                let range_4 = InstructionBlock::predecessors(block);
                for pred_id in rt::each(ZoneVector::<RpoNumber>::begin(range_4), ZoneVector::<RpoNumber>::end(range_4))
                {
                    if !InstructionBlock::IsDeferred(InstructionSequence::InstructionBlockAt(
                        Self::code(this),
                        *pred_id,
                    )) {
                        has_only_deferred = false;
                        break;
                    }
                }
                // This would pull down common moves. If the moves occur in deferred
                // blocks, and the closest common successor is not deferred, we lose the
                // optimization of just spilling/filling in deferred blocks, when the
                // current block is not deferred.
                if has_only_deferred {
                    continue;
                }
            }
            Self::OptimizeMerge(this, block);
        }
        let range_5 = InstructionSequence::instructions(Self::code(this));
        for gap in rt::values(
            ZoneVector::<*mut Instruction>::begin_const(range_5),
            ZoneVector::<*mut Instruction>::end_const(range_5),
        ) {
            Self::FinalizeMoves(this, gap);
        }
    }

    pub unsafe fn RemoveClobberedDestinations(this: *mut Self, instruction: *mut Instruction) {
        if Instruction::IsCall(instruction) {
            return;
        }
        let moves = *Instruction::parallel_moves(instruction).add(0);
        if moves.is_null() {
            return;
        }
        let mut outputs = OperandSet::new(&raw mut (*this).operand_buffer1);
        let mut inputs = OperandSet::new(&raw mut (*this).operand_buffer2);
        // Outputs and temps are treated together as potentially clobbering a
        // destination operand.
        let mut i: usize = 0;
        while i < Instruction::OutputCount(instruction) {
            OperandSet::InsertOp(&raw mut outputs, Instruction::OutputAt(instruction, i));
            i = i.wrapping_add(1);
        }
        let mut i: usize = 0;
        while i < Instruction::TempCount(instruction) {
            OperandSet::InsertOp(&raw mut outputs, Instruction::TempAt(instruction, i));
            i = i.wrapping_add(1);
        }
        // Input operands block elisions.
        let mut i: usize = 0;
        while i < Instruction::InputCount(instruction) {
            OperandSet::InsertOp(&raw mut inputs, Instruction::InputAt(instruction, i));
            i = i.wrapping_add(1);
        }
        // Elide moves made redundant by the instruction.
        for move_ in rt::values(
            ZoneVector::<*mut MoveOperands>::begin(moves as *mut ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end(moves as *mut ZoneVector<*mut MoveOperands>),
        ) {
            if outputs.ContainsOpOrAlias(MoveOperands::destination(move_))
                && !inputs.ContainsOpOrAlias(MoveOperands::destination(move_))
            {
                MoveOperands::Eliminate(move_);
            }
        }
        // The ret instruction makes any assignment before it unnecessary, except for
        // the one for its input.
        if Instruction::IsRet(instruction) || Instruction::IsTailCall(instruction) {
            for move_ in rt::values(
                ZoneVector::<*mut MoveOperands>::begin(moves as *mut ZoneVector<*mut MoveOperands>),
                ZoneVector::<*mut MoveOperands>::end(moves as *mut ZoneVector<*mut MoveOperands>),
            ) {
                if !inputs.ContainsOpOrAlias(MoveOperands::destination(move_)) {
                    MoveOperands::Eliminate(move_);
                }
            }
        }
    }

    /// Push down those moves in the gap of from that do not change the
    /// semantics of the from instruction, nor the semantics of the moves
    /// that remain behind.
    pub unsafe fn MigrateMoves(this: *mut Self, to: *mut Instruction, from: *mut Instruction) {
        if Instruction::IsCall(from) {
            return;
        }
        let from_moves = *Instruction::parallel_moves(from).add(0);
        if from_moves.is_null()
            || ZoneVector::<*mut MoveOperands>::empty(from_moves as *const ZoneVector<*mut MoveOperands>)
        {
            return;
        }
        let mut dst_cant_be = OperandSet::new(&raw mut (*this).operand_buffer1);
        let mut src_cant_be = OperandSet::new(&raw mut (*this).operand_buffer2);
        // If an operand is an input to the instruction, we cannot move assignments
        // where it appears on the LHS.
        let mut i: usize = 0;
        while i < Instruction::InputCount(from) {
            OperandSet::InsertOp(&raw mut dst_cant_be, Instruction::InputAt(from, i));
            i = i.wrapping_add(1);
        }
        // If an operand is output to the instruction, we cannot move assignments
        // where it appears on the RHS, because we would lose its value before the
        // instruction.
        // Same for temp operands.
        // The output can't appear on the LHS because we performed
        // RemoveClobberedDestinations for the "from" instruction.
        let mut i: usize = 0;
        while i < Instruction::OutputCount(from) {
            OperandSet::InsertOp(&raw mut src_cant_be, Instruction::OutputAt(from, i));
            i = i.wrapping_add(1);
        }
        let mut i: usize = 0;
        while i < Instruction::TempCount(from) {
            OperandSet::InsertOp(&raw mut src_cant_be, Instruction::TempAt(from, i));
            i = i.wrapping_add(1);
        }
        for move_ in rt::values(
            ZoneVector::<*mut MoveOperands>::begin(from_moves as *mut ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end(from_moves as *mut ZoneVector<*mut MoveOperands>),
        ) {
            if MoveOperands::IsRedundant(move_) {
                continue;
            }
            // Assume dest has a value "V". If we have a "dest = y" move, then we can't
            // move "z = dest", because z would become y rather than "V".
            // We assume CompressMoves has happened before this, which means we don't
            // have more than one assignment to dest.
            OperandSet::InsertOp(&raw mut src_cant_be, MoveOperands::destination(move_));
        }
        // This set is usually small, e.g., for JetStream2 it has 16 elements or less
        // in 99.99% of the cases, hence use inline storage and fast linear search.
        // It is encoded as a `SmallMap` to `Dummy` values, since we don't have an
        // equivalent `SmallSet` type.
        rt::local!(move_candidates, SmallZoneMap_MoveKey_Dummy_16);
        SmallZoneMap_MoveKey_Dummy_16::internal_ctor_Zone_ptr_b8ca5(move_candidates, Self::local_zone(this));
        let _move_candidates = rt::guard(move_candidates);
        // We start with all the moves that don't have conflicting source or
        // destination operands are eligible for being moved down.
        for move_ in rt::values(
            ZoneVector::<*mut MoveOperands>::begin(from_moves as *mut ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end(from_moves as *mut ZoneVector<*mut MoveOperands>),
        ) {
            if MoveOperands::IsRedundant(move_) {
                continue;
            }
            if !dst_cant_be.ContainsOpOrAlias(MoveOperands::destination(move_)) {
                let mut key =
                    MoveKey { source: *MoveOperands::source(move_), destination: *MoveOperands::destination(move_) };
                SmallMap_c691::emplace_MoveKey_ref_Dummy(
                    move_candidates as *mut SmallMap_c691,
                    &raw mut key,
                    &mut MoveOptimizer_MigrateMoves_Dummy { _empty: 0 },
                );
            }
        }
        if SmallMap_c691::base_empty_const_ed267(move_candidates as *const SmallMap_c691) {
            return;
        }
        // Stabilize the candidate set.
        let mut changed = false;
        loop {
            changed = false;
            let mut iter = SmallMap_c691::base_begin_fc31d(move_candidates as *mut SmallMap_c691);
            while !SmallMap_c691_iterator::base_op_eq_iterator_ref_const_965ef(
                &raw const iter,
                SmallMap_c691::base_end_0742d(move_candidates as *mut SmallMap_c691),
            ) {
                let mut parts = *SmallMap_c691_iterator::base_op_deref_const_335bd(&raw const iter);
                let move_ = __Cr_get_T_610_76855::<MoveKey, MoveOptimizer_MigrateMoves_Dummy>(&raw mut parts);
                if src_cant_be.ContainsOpOrAlias(&raw const (*move_).source) {
                    OperandSet::InsertOp(&raw mut src_cant_be, &raw const (*move_).destination);
                    iter = SmallMap_c691::base_erase_iterator_ref_968f3(
                        move_candidates as *mut SmallMap_c691,
                        &raw const iter,
                    );
                    changed = true;
                } else {
                    SmallMap_c691_iterator::base_op_inc_20aad(&raw mut iter);
                }
            }
            if !changed {
                break;
            }
        }
        let mut to_move = ParallelMove::new(Self::local_zone(this));
        for move_ in rt::values(
            ZoneVector::<*mut MoveOperands>::begin(from_moves as *mut ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end(from_moves as *mut ZoneVector<*mut MoveOperands>),
        ) {
            if MoveOperands::IsRedundant(move_) {
                continue;
            }
            let mut key =
                MoveKey { source: *MoveOperands::source(move_), destination: *MoveOperands::destination(move_) };
            if !SmallMap_c691_iterator::base_op_eq_iterator_ref_const_965ef(
                &SmallMap_c691::find_MoveKey_ref(move_candidates as *mut SmallMap_c691, &raw const key),
                SmallMap_c691::base_end_0742d(move_candidates as *mut SmallMap_c691),
            ) {
                ParallelMove::AddMove_Zone_ptr(
                    &raw mut to_move,
                    MoveOperands::source(move_),
                    MoveOperands::destination(move_),
                    Self::code_zone(this),
                );
                MoveOperands::Eliminate(move_);
            }
        }
        if ZoneVector::<*mut MoveOperands>::empty(&raw const to_move.base) {
            return;
        }
        let dest = Instruction::GetOrCreateParallelMove(to, Instruction::START, Self::code_zone(this));
        Self::CompressMoves(this, &raw mut to_move, dest as *mut ZoneVector<*mut MoveOperands>);
        for m in rt::values(
            ZoneVector::<*mut MoveOperands>::begin(&raw mut to_move.base),
            ZoneVector::<*mut MoveOperands>::end(&raw mut to_move.base),
        ) {
            ZoneVector::<*mut MoveOperands>::internal_push_back_T_8c5cf(
                dest as *mut ZoneVector<*mut MoveOperands>,
                &raw const m,
            );
        }
    }
}

/// This set is usually small, e.g., for JetStream2 it has 16 elements or less
/// in 99.99% of the cases, hence use inline storage and fast linear search.
/// It is encoded as a `SmallMap` to `Dummy` values, since we don't have an
/// equivalent `SmallSet` type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizer_MigrateMoves_Dummy {
    pub _empty: u8,
}

impl MoveOptimizer {
    /// Consolidate moves into the first gap.
    pub unsafe fn CompressMoves(this: *mut Self, left: *mut ParallelMove, right: *mut ZoneVector<*mut MoveOperands>) {
        if right.is_null() {
            return;
        }
        let eliminated = Self::local_vector(this);
        if !ZoneVector::<*mut MoveOperands>::empty(left as *const ZoneVector<*mut MoveOperands>) {
            // Modify the right moves in place and collect moves that will be killed by
            // merging the two gaps.
            for move_ in
                rt::values(ZoneVector::<*mut MoveOperands>::begin(right), ZoneVector::<*mut MoveOperands>::end(right))
            {
                if MoveOperands::IsRedundant(move_) {
                    continue;
                }
                ParallelMove::PrepareInsertAfter(left, move_, eliminated);
            }
            // Eliminate dead moves.
            for to_eliminate in rt::values(
                ZoneVector::<*mut MoveOperands>::begin(eliminated),
                ZoneVector::<*mut MoveOperands>::end(eliminated),
            ) {
                MoveOperands::Eliminate(to_eliminate);
            }
            ZoneVector::<*mut MoveOperands>::internal_clear_b4641(eliminated);
        }
        // Add all possibly modified moves from right side.
        for move_ in
            rt::values(ZoneVector::<*mut MoveOperands>::begin(right), ZoneVector::<*mut MoveOperands>::end(right))
        {
            if MoveOperands::IsRedundant(move_) {
                continue;
            }
            ZoneVector::<*mut MoveOperands>::internal_push_back_T_8c5cf(
                left as *mut ZoneVector<*mut MoveOperands>,
                &raw const move_,
            );
        }
        // Nuke right.
        ZoneVector::<*mut MoveOperands>::internal_clear_b4641(right);
    }

    /// Consolidate moves into the first gap.
    pub unsafe fn CompressGaps(this: *mut Self, instruction: *mut Instruction) {
        let i = FindFirstNonEmptySlot(instruction);
        if i == Instruction::LAST_GAP_POSITION as i32 {
            __Cr_swap_T_T_41_4e003::<*mut ParallelMove>(
                Instruction::parallel_moves(instruction).offset(Instruction::FIRST_GAP_POSITION as isize),
                Instruction::parallel_moves(instruction).offset(Instruction::LAST_GAP_POSITION as isize),
            );
        } else if i == Instruction::FIRST_GAP_POSITION as i32 {
            Self::CompressMoves(
                this,
                *Instruction::parallel_moves(instruction).offset(Instruction::FIRST_GAP_POSITION as isize),
                *Instruction::parallel_moves(instruction).offset(Instruction::LAST_GAP_POSITION as isize)
                    as *mut ZoneVector<*mut MoveOperands>,
            );
        }
        // We either have no moves, or, after swapping or compressing, we have
        // all the moves in the first gap position, and none in the second/end gap
        // position.
        Instruction::parallel_moves(instruction).offset(Instruction::FIRST_GAP_POSITION as isize);
        Instruction::parallel_moves(instruction).offset(Instruction::LAST_GAP_POSITION as isize);
    }

    /// Attempt to push down to the last instruction those moves that can.
    pub unsafe fn CompressBlock(this: *mut Self, block: *mut InstructionBlock) {
        let first_instr_index = InstructionBlock::first_instruction_index(block);
        let last_instr_index = InstructionBlock::last_instruction_index(block);
        // Start by removing gap assignments where the output of the subsequent
        // instruction appears on LHS, as long as they are not needed by its input.
        let mut prev_instr = *ZoneVector::<*mut Instruction>::op_index_const(
            InstructionSequence::instructions(Self::code(this)),
            first_instr_index as usize,
        );
        Self::RemoveClobberedDestinations(this, prev_instr);
        let mut index = first_instr_index.wrapping_add(1);
        while index <= last_instr_index {
            let instr = *ZoneVector::<*mut Instruction>::op_index_const(
                InstructionSequence::instructions(Self::code(this)),
                index as usize,
            );
            // Migrate to the gap of prev_instr eligible moves from instr.
            Self::MigrateMoves(this, instr, prev_instr);
            // Remove gap assignments clobbered by instr's output.
            Self::RemoveClobberedDestinations(this, instr);
            prev_instr = instr;
            index = index.wrapping_add(1);
        }
    }

    pub unsafe fn LastInstruction(this: *const Self, block: *const InstructionBlock) -> *const Instruction {
        *ZoneVector::<*mut Instruction>::op_index_const(
            InstructionSequence::instructions(Self::code(this)),
            InstructionBlock::last_instruction_index(block) as usize,
        )
    }

    /// Consolidate common moves appearing across all predecessors of a block.
    pub unsafe fn OptimizeMerge(this: *mut Self, block: *mut InstructionBlock) {
        // Ensure that the last instruction in all incoming blocks don't contain
        // things that would prevent moving gap moves across them.
        let range_1 = InstructionBlock::predecessors(block);
        for pred_index in rt::each(ZoneVector::<RpoNumber>::begin(range_1), ZoneVector::<RpoNumber>::end(range_1)) {
            let pred =
                InstructionSequence::InstructionBlockAt(Self::code(this), *pred_index) as *const InstructionBlock;
            // If the predecessor has more than one successor, we shouldn't attempt to
            // move down to this block (one of the successors) any of the gap moves,
            // because their effect may be necessary to the other successors.
            if InstructionBlock::SuccessorCount(pred) > 1 {
                return;
            }
            let last_instr = *ZoneVector::<*mut Instruction>::op_index_const(
                InstructionSequence::instructions(Self::code(this)),
                InstructionBlock::last_instruction_index(pred) as usize,
            ) as *const Instruction;
            if Instruction::IsCall(last_instr) {
                return;
            }
            if Instruction::TempCount(last_instr) != 0 {
                return;
            }
            if Instruction::OutputCount(last_instr) != 0 {
                return;
            }
            for i in 0..Instruction::InputCount(last_instr) {
                let op = Instruction::InputAt_const(last_instr, i);
                if !(*op).IsConstant() && !(*op).IsImmediate() {
                    return;
                }
            }
        }
        // This map is usually small, e.g., for JetStream2 in 99.5% of the cases it
        // has 16 elements or less. Hence use a `SmallMap` with inline storage and
        // fast linear search in the common case.
        // count
        rt::local!(move_map, SmallZoneMap_MoveKey_usize_16);
        SmallZoneMap_MoveKey_usize_16::internal_ctor_Zone_ptr_58df7(move_map, Self::local_zone(this));
        let _move_map = rt::guard(move_map);
        let mut correct_counts: usize = 0;
        // Accumulate set of shared moves.
        let range_2 = InstructionBlock::predecessors(block);
        for pred_index in rt::each(ZoneVector::<RpoNumber>::begin(range_2), ZoneVector::<RpoNumber>::end(range_2)) {
            let pred =
                InstructionSequence::InstructionBlockAt(Self::code(this), *pred_index) as *const InstructionBlock;
            let instr = Self::LastInstruction(this, pred);
            if (*Instruction::parallel_moves_const(instr).add(0)).is_null()
                || ZoneVector::<*mut MoveOperands>::empty(
                    *Instruction::parallel_moves_const(instr).add(0) as *const ZoneVector<*mut MoveOperands>
                )
            {
                return;
            }
            let range_3 = *Instruction::parallel_moves_const(instr).add(0);
            for at_3 in rt::each(
                ZoneVector::<*mut MoveOperands>::begin(range_3 as *mut ZoneVector<*mut MoveOperands>),
                ZoneVector::<*mut MoveOperands>::end(range_3 as *mut ZoneVector<*mut MoveOperands>),
            ) {
                let move_ = *at_3 as *const MoveOperands;
                if MoveOperands::IsRedundant(move_) {
                    continue;
                }
                let src = *MoveOperands::source_const(move_);
                let dst = *MoveOperands::destination_const(move_);
                let mut key = MoveKey { source: src, destination: dst };
                let mut parts =
                    SmallMap_efe5::emplace_MoveKey_ref_i32(move_map as *mut SmallMap_efe5, &raw mut key, &mut 1);
                let it = __Cr_get_T_610_8d36b::<SmallMap_efe5_iterator, bool>(&raw mut parts);
                let inserted = __Cr_get_T_610_04e97::<SmallMap_efe5_iterator, bool>(&raw mut parts);
                if !*inserted {
                    let p_1 = &raw mut (*SmallMap_efe5_iterator::base_op_arrow_const_945fd(it)).second;
                    *p_1 = (*p_1).wrapping_add(1);
                    if (*SmallMap_efe5_iterator::base_op_arrow_const_945fd(it)).second
                        == InstructionBlock::PredecessorCount(block)
                    {
                        correct_counts = correct_counts.wrapping_add(1);
                    }
                }
            }
        }
        if SmallMap_efe5::base_empty_const_97cb3(move_map as *const SmallMap_efe5) || correct_counts == 0 {
            return;
        }
        // Find insertion point.
        let instr = *ZoneVector::<*mut Instruction>::op_index_const(
            InstructionSequence::instructions(Self::code(this)),
            InstructionBlock::first_instruction_index(block) as usize,
        );
        if correct_counts != SmallMap_efe5::base_size_const_a991d(move_map as *const SmallMap_efe5) {
            // Moves that are unique to each predecessor won't be pushed to the common
            // successor.
            let mut conflicting_srcs = OperandSet::new(&raw mut (*this).operand_buffer1);
            let mut iter = SmallMap_efe5::base_begin_0637f(move_map as *mut SmallMap_efe5);
            while !SmallMap_efe5_iterator::base_op_eq_iterator_ref_const_965ef(
                &raw const iter,
                SmallMap_efe5::base_end_df363(move_map as *mut SmallMap_efe5),
            ) {
                let mut parts_2 = *SmallMap_efe5_iterator::base_op_deref_const_335bd(&raw const iter);
                let move_ = __Cr_get_T_610_76855::<MoveKey, usize>(&raw mut parts_2);
                let count = __Cr_get_T_610_04e97::<MoveKey, usize>(&raw mut parts_2);
                if *count != InstructionBlock::PredecessorCount(block) {
                    // Not all the moves in all the gaps are the same. Maybe some are. If
                    // there are such moves, we could move them, but the destination of the
                    // moves staying behind can't appear as a source of a common move,
                    // because the move staying behind will clobber this destination.
                    OperandSet::InsertOp(&raw mut conflicting_srcs, &raw const (*move_).destination);
                    iter =
                        SmallMap_efe5::base_erase_iterator_ref_39d1c(move_map as *mut SmallMap_efe5, &raw const iter);
                } else {
                    SmallMap_efe5_iterator::base_op_inc_20aad(&raw mut iter);
                }
            }
            let mut changed = false;
            loop {
                // If a common move can't be pushed to the common successor, then its
                // destination also can't appear as source to any move being pushed.
                changed = false;
                let mut iter = SmallMap_efe5::base_begin_0637f(move_map as *mut SmallMap_efe5);
                while !SmallMap_efe5_iterator::base_op_eq_iterator_ref_const_965ef(
                    &raw const iter,
                    SmallMap_efe5::base_end_df363(move_map as *mut SmallMap_efe5),
                ) {
                    let mut parts_3 = *SmallMap_efe5_iterator::base_op_deref_const_335bd(&raw const iter);
                    let move_ = __Cr_get_T_610_76855::<MoveKey, usize>(&raw mut parts_3);
                    if conflicting_srcs.ContainsOpOrAlias(&raw const (*move_).source) {
                        OperandSet::InsertOp(&raw mut conflicting_srcs, &raw const (*move_).destination);
                        iter = SmallMap_efe5::base_erase_iterator_ref_39d1c(
                            move_map as *mut SmallMap_efe5,
                            &raw const iter,
                        );
                        changed = true;
                    } else {
                        SmallMap_efe5_iterator::base_op_inc_20aad(&raw mut iter);
                    }
                }
                if !changed {
                    break;
                }
            }
        }
        if SmallMap_efe5::base_empty_const_97cb3(move_map as *const SmallMap_efe5) {
            return;
        }
        let mut gap_initialized = true;
        if !(*Instruction::parallel_moves(instr).add(0)).is_null()
            && !ZoneVector::<*mut MoveOperands>::empty(
                *Instruction::parallel_moves(instr).add(0) as *const ZoneVector<*mut MoveOperands>
            )
        {
            // Will compress after insertion.
            gap_initialized = false;
            __Cr_swap_T_T_41_4e003::<*mut ParallelMove>(
                Instruction::parallel_moves(instr).add(0),
                Instruction::parallel_moves(instr).add(1),
            );
        }
        let moves = Instruction::GetOrCreateParallelMove(instr, 0, Self::code_zone(this));
        // Delete relevant entries in predecessors and move everything to block.
        let mut first_iteration = true;
        let range_4 = InstructionBlock::predecessors(block);
        for pred_index in rt::each(ZoneVector::<RpoNumber>::begin(range_4), ZoneVector::<RpoNumber>::end(range_4)) {
            let pred =
                InstructionSequence::InstructionBlockAt(Self::code(this), *pred_index) as *const InstructionBlock;
            let range_5 = *Instruction::parallel_moves_const(Self::LastInstruction(this, pred)).add(0);
            for move_ in rt::values(
                ZoneVector::<*mut MoveOperands>::begin(range_5 as *mut ZoneVector<*mut MoveOperands>),
                ZoneVector::<*mut MoveOperands>::end(range_5 as *mut ZoneVector<*mut MoveOperands>),
            ) {
                if MoveOperands::IsRedundant(move_) {
                    continue;
                }
                let mut key =
                    MoveKey { source: *MoveOperands::source(move_), destination: *MoveOperands::destination(move_) };
                let it = SmallMap_efe5::find_MoveKey_ref(move_map as *mut SmallMap_efe5, &raw const key);
                if !SmallMap_efe5_iterator::base_op_eq_iterator_ref_const_965ef(
                    &raw const it,
                    SmallMap_efe5::base_end_df363(move_map as *mut SmallMap_efe5),
                ) {
                    if first_iteration {
                        ParallelMove::AddMove(moves, MoveOperands::source(move_), MoveOperands::destination(move_));
                    }
                    MoveOperands::Eliminate(move_);
                }
            }
            first_iteration = false;
        }
        // Compress.
        if !gap_initialized {
            Self::CompressMoves(
                this,
                *Instruction::parallel_moves(instr).add(0),
                *Instruction::parallel_moves(instr).add(1) as *mut ZoneVector<*mut MoveOperands>,
            );
        }
        Self::CompressBlock(this, block);
    }
}

pub unsafe fn IsSlot(op: *const InstructionOperand) -> bool {
    InstructionOperand::IsStackSlot(op) || InstructionOperand::IsFPStackSlot(op)
}

pub unsafe fn Is64BitsWide(op: *const InstructionOperand) -> bool {
    let rep = (*LocationOperand::compiler_cast_InstructionOperand_ptr_def07(op)).representation();
    // We can't use {ElementSizeInBytes} because it's made for on-heap object
    // slots and assumes that kTagged == kCompressed, whereas for the purpose
    // here we specifically need to distinguish those cases.
    rep == machine_representation::kTagged
        || rep == machine_representation::kTaggedPointer
        || rep == machine_representation::kWord64
}

pub unsafe fn IsSimd256(op: *const InstructionOperand) -> bool {
    (*op).IsAnyLocationOperand()
        && (*LocationOperand::compiler_cast_InstructionOperand_ptr_def07(op)).representation()
            == machine_representation::kSimd256
}

pub unsafe fn LoadCompare(a: *const MoveOperands, b: *const MoveOperands) -> bool {
    if !InstructionOperand::EqualsCanonicalized(MoveOperands::source_const(a), MoveOperands::source_const(b)) {
        return InstructionOperand::CompareCanonicalized(MoveOperands::source_const(a), MoveOperands::source_const(b));
    }
    // Simd256 must be preferred over Simd128 as the group's representative
    // destination. kSimd256 and kSimd128 may share the same virtual register
    // (e.g. an elided 128-bit lane-0 extraction aliased to its 256-bit
    // producer on x64), so a Simd256 destination must never be rewritten to
    // source from a Simd128 one, which would silently zero the upper 128 bits.
    if IsSimd256(MoveOperands::destination_const(a)) && !IsSimd256(MoveOperands::destination_const(b)) {
        return true;
    }
    if !IsSimd256(MoveOperands::destination_const(a)) && IsSimd256(MoveOperands::destination_const(b)) {
        return false;
    }
    // The replacements below are only safe if wider values are preferred.
    // In particular, replacing an uncompressed pointer with a compressed
    // pointer is disallowed.
    if InstructionOperand::IsLocationOperand(MoveOperands::destination_const(a))
        && InstructionOperand::IsLocationOperand(MoveOperands::destination_const(b))
    {
        if Is64BitsWide(MoveOperands::destination_const(a)) && !Is64BitsWide(MoveOperands::destination_const(b)) {
            return true;
        }
        if !Is64BitsWide(MoveOperands::destination_const(a)) && Is64BitsWide(MoveOperands::destination_const(b)) {
            return false;
        }
    }
    if IsSlot(MoveOperands::destination_const(a)) && !IsSlot(MoveOperands::destination_const(b)) {
        return false;
    }
    if !IsSlot(MoveOperands::destination_const(a)) && IsSlot(MoveOperands::destination_const(b)) {
        return true;
    }
    InstructionOperand::CompareCanonicalized(MoveOperands::destination_const(a), MoveOperands::destination_const(b))
}

impl MoveOptimizer {
    /// Split multiple loads of the same constant or stack slot off into the second
    /// slot and keep remaining moves in the first slot.
    pub unsafe fn FinalizeMoves(this: *mut Self, instr: *mut Instruction) {
        let loads = Self::local_vector(this);
        let parallel_moves = *Instruction::parallel_moves(instr).add(0);
        if parallel_moves.is_null() {
            return;
        }
        // Find all the loads.
        for move_ in rt::values(
            ZoneVector::<*mut MoveOperands>::begin(parallel_moves as *mut ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end(parallel_moves as *mut ZoneVector<*mut MoveOperands>),
        ) {
            if MoveOperands::IsRedundant(move_) {
                continue;
            }
            if (*MoveOperands::source(move_)).IsConstant() || IsSlot(MoveOperands::source(move_)) {
                ZoneVector::<*mut MoveOperands>::internal_push_back_T_8c5cf(loads, &raw const move_);
            }
        }
        if ZoneVector::<*mut MoveOperands>::empty(loads) {
            return;
        }
        // Group the loads by source, moving the preferred destination to the
        // beginning of the group.
        sort_MoveOperands_ptr_ptr_fn(
            ZoneVector::<*mut MoveOperands>::begin(loads),
            ZoneVector::<*mut MoveOperands>::end(loads),
            Some(LoadCompare),
        );
        let mut group_begin: *mut MoveOperands = std::ptr::null_mut::<MoveOperands>();
        for load in
            rt::values(ZoneVector::<*mut MoveOperands>::begin(loads), ZoneVector::<*mut MoveOperands>::end(loads))
        {
            // New group.
            if group_begin.is_null()
                || !InstructionOperand::EqualsCanonicalized(
                    MoveOperands::source(load),
                    MoveOperands::source(group_begin),
                )
            {
                group_begin = load;
                continue;
            }
            // Nothing to be gained from splitting here. However, due to the sorting
            // scheme, there could be optimizable groups of loads later in the group,
            // so bump the {group_begin} along.
            if IsSlot(MoveOperands::destination(group_begin)) {
                group_begin = load;
                continue;
            }
            // Insert new move into slot 1.
            ParallelMove::AddMove(
                Instruction::GetOrCreateParallelMove(instr, 1, Self::code_zone(this)),
                MoveOperands::destination(group_begin),
                MoveOperands::destination(load),
            );
            MoveOperands::Eliminate(load);
        }
        ZoneVector::<*mut MoveOperands>::internal_clear_b4641(loads);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizer {
    pub local_zone_: *mut Zone,
    pub code_: *mut InstructionSequence,
    pub local_vector_: ZoneVector<*mut MoveOperands>,
    /// Reusable buffers for storing operand sets. We need at most two sets
    /// at any given time, so we create two buffers.
    pub operand_buffer1: ZoneVector<InstructionOperand>,
    pub operand_buffer2: ZoneVector<InstructionOperand>,
}

impl MoveOptimizer {
    #[inline]
    pub unsafe fn code(this: *const Self) -> *mut InstructionSequence { (*this).code_ }

    #[inline]
    pub unsafe fn local_zone(this: *const Self) -> *mut Zone { (*this).local_zone_ }

    #[inline]
    pub unsafe fn code_zone(this: *const Self) -> *mut Zone { InstructionSequence::zone(Self::code(this)) }

    #[inline]
    pub unsafe fn local_vector(this: *mut Self) -> *mut ZoneVector<*mut MoveOperands> { &raw mut (*this).local_vector_ }
}

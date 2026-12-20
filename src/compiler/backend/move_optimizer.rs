// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/move-optimizer.cc, src/compiler/backend/move-optimizer.h

use crate::lib::algorithm::sort_with_comp_ptr;
use crate::lib::tuple::tie;
use crate::lib::utility::{get, pair, swap_ref};
use crate::src::codegen::signature::Eq;
#[cfg(feature = "v8")]
use crate::src::base::small_map::{
    SmallMapIteratorMoveKeyMigrateMovesDummy, SmallMapIteratorMoveKeyUsize, SmallMapMigrateMovesDummy, SmallMapUsize,
};
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::MachineRepresentation;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{
    GapPosition, Instruction, InstructionBlock, InstructionOperand, InstructionSequence, LocationOperand, MoveOperands,
    ParallelMove, RpoNumber,
};
#[cfg(feature = "v8")]
use crate::src::copies::lib::tuple::eq_instruction_operand;
#[cfg(feature = "v8")]
use crate::src::zone::zone::Zone;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::{SmallZoneMap, SmallZoneMapMigrateMovesDummy, ZoneVector};

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizer {
    pub local_zone: *mut Zone,
    pub code: *mut InstructionSequence,
    pub local_vector: ZoneVector<*mut MoveOperands>,
    /// Reusable buffers for storing operand sets. We need at most two sets
    /// at any given time, so we create two buffers.
    pub operand_buffer1: ZoneVector<InstructionOperand>,
    pub operand_buffer2: ZoneVector<InstructionOperand>,
}

#[cfg(feature = "v8")]
impl MoveOptimizer {
    #[inline]
    pub unsafe fn code(this: *const Self) -> *mut InstructionSequence { (*this).code }

    #[inline]
    pub unsafe fn local_zone(this: *const Self) -> *mut Zone { (*this).local_zone }

    #[inline]
    pub unsafe fn code_zone(this: *const Self) -> *mut Zone { InstructionSequence::zone(Self::code(this)) }

    #[inline]
    pub unsafe fn local_vector(this: *mut Self) -> *mut ZoneVector<*mut MoveOperands> { &raw mut (*this).local_vector }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveKey {
    pub source: InstructionOperand,
    pub destination: InstructionOperand,
}

#[cfg(feature = "v8")]
impl MoveKey {
    #[inline]
    pub unsafe fn lt(this: *const Self, other: *const Self) -> bool {
        if InstructionOperand::ne(&raw const (*this).source, &raw const (*other).source) {
            return (*this).source.compare((*other).source);
        }
        (*this).destination.compare((*other).destination)
    }

    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        eq_instruction_operand(
            &tie::<*const InstructionOperand, *const InstructionOperand>(
                &raw const (*this).source,
                &raw const (*this).destination,
            ),
            &tie::<*const InstructionOperand, *const InstructionOperand>(
                &raw const (*other).source,
                &raw const (*other).destination,
            ),
        )
    }
}

pub trait Lt: Sized {
    unsafe fn lt(this: *const Self, other: *const Self) -> bool;
}

#[cfg(feature = "v8")]
impl Lt for MoveKey {
    #[inline(always)]
    unsafe fn lt(this: *const Self, other: *const Self) -> bool { MoveKey::lt(this, other) }
}

#[cfg(feature = "v8")]
impl Eq for MoveKey {
    #[inline(always)]
    unsafe fn eq(this: *const Self, other: *const Self) -> bool { MoveKey::eq(this, other) }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandSet {
    pub set: *mut ZoneVector<InstructionOperand>,
}

#[cfg(feature = "v8")]
impl OperandSet {
    #[inline]
    pub unsafe fn new(buffer: *mut ZoneVector<InstructionOperand>) -> Self {
        let this = Self { set: buffer };
        ZoneVector::<InstructionOperand>::clear(buffer);
        this
    }

    #[inline]
    pub unsafe fn insert_op(this: *mut Self, op: *const InstructionOperand) {
        ZoneVector::<InstructionOperand>::push_back((*this).set, op);
    }

    #[inline]
    pub unsafe fn contains_op_or_alias(self, op: *const InstructionOperand) -> bool {
        for elem in
            rt::each(ZoneVector::<InstructionOperand>::begin(self.set), ZoneVector::<InstructionOperand>::end(self.set))
        {
            if InstructionOperand::interferes_with(elem, op) {
                return true;
            }
        }
        false
    }
}

#[cfg(feature = "v8")]
pub unsafe fn find_first_non_empty_slot(instr: *const Instruction) -> i32 {
    let mut i = GapPosition::FIRST_GAP_POSITION as i32;
    while i <= GapPosition::LAST_GAP_POSITION as i32 {
        'next: {
            let moves = *Instruction::parallel_moves(instr).offset(i as isize);
            if moves.is_null() {
                break 'next;
            }
            for move_ in rt::values(
                ZoneVector::<*mut MoveOperands>::begin(moves as *mut ZoneVector<*mut MoveOperands>),
                ZoneVector::<*mut MoveOperands>::end(moves as *mut ZoneVector<*mut MoveOperands>),
            ) {
                if !MoveOperands::is_redundant(move_) {
                    return i;
                }
                MoveOperands::eliminate(move_);
            }
            ZoneVector::<*mut MoveOperands>::clear(moves as *mut ZoneVector<*mut MoveOperands>); // Clear this redundant move.
        }
        i += 1;
    }
    i
}

#[cfg(feature = "v8")]
impl MoveOptimizer {
    pub unsafe fn construct(this: *mut Self, local_zone: *mut Zone, code: *mut InstructionSequence) {
        (*this).local_zone = local_zone;
        (*this).code = code;
        (*this).local_vector = ZoneVector::<*mut MoveOperands>::new(local_zone);
        (*this).operand_buffer1 = ZoneVector::<InstructionOperand>::new(local_zone);
        (*this).operand_buffer2 = ZoneVector::<InstructionOperand>::new(local_zone);
    }

    pub unsafe fn run(this: *mut Self) {
        let range = InstructionSequence::instructions(Self::code(this));
        for instruction in rt::values(
            ZoneVector::<*mut Instruction>::begin_const(range),
            ZoneVector::<*mut Instruction>::end_const(range),
        ) {
            Self::compress_gaps(this, instruction);
        }
        let range_2 = InstructionSequence::instruction_blocks(Self::code(this));
        for block in rt::values(
            ZoneVector::<*mut InstructionBlock>::begin_const(range_2),
            ZoneVector::<*mut InstructionBlock>::end_const(range_2),
        ) {
            Self::compress_block(this, block);
        }
        let range_3 = InstructionSequence::instruction_blocks(Self::code(this));
        for block in rt::values(
            ZoneVector::<*mut InstructionBlock>::begin_const(range_3),
            ZoneVector::<*mut InstructionBlock>::end_const(range_3),
        ) {
            if InstructionBlock::predecessor_count(block) <= 1 {
                continue;
            }
            if !InstructionBlock::is_deferred(block) {
                let mut has_only_deferred = true;
                let range_4 = InstructionBlock::predecessors(block);
                for pred_id in rt::each(ZoneVector::<RpoNumber>::begin(range_4), ZoneVector::<RpoNumber>::end(range_4))
                {
                    if !InstructionBlock::is_deferred(InstructionSequence::instruction_block_at(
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
            Self::optimize_merge(this, block);
        }
        let range_4 = InstructionSequence::instructions(Self::code(this));
        for gap in rt::values(
            ZoneVector::<*mut Instruction>::begin_const(range_4),
            ZoneVector::<*mut Instruction>::end_const(range_4),
        ) {
            Self::finalize_moves(this, gap);
        }
    }

    pub unsafe fn remove_clobbered_destinations(this: *mut Self, instruction: *mut Instruction) {
        if Instruction::is_call(instruction) {
            return;
        }
        let moves = *Instruction::parallel_moves_mut(instruction).add(0);
        if moves.is_null() {
            return;
        }
        let mut outputs = OperandSet::new(&raw mut (*this).operand_buffer1);
        let mut inputs = OperandSet::new(&raw mut (*this).operand_buffer2);
        // Outputs and temps are treated together as potentially clobbering a
        // destination operand.
        let mut i: usize = 0;
        while i < Instruction::output_count(instruction) {
            OperandSet::insert_op(&raw mut outputs, Instruction::output_at_mut(instruction, i));
            i += 1;
        }
        let mut i: usize = 0;
        while i < Instruction::temp_count(instruction) {
            OperandSet::insert_op(&raw mut outputs, Instruction::temp_at_mut(instruction, i));
            i += 1;
        }
        // Input operands block elisions.
        let mut i: usize = 0;
        while i < Instruction::input_count(instruction) {
            OperandSet::insert_op(&raw mut inputs, Instruction::input_at_mut(instruction, i));
            i += 1;
        }
        // Elide moves made redundant by the instruction.
        for move_ in rt::values(
            ZoneVector::<*mut MoveOperands>::begin(moves as *mut ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end(moves as *mut ZoneVector<*mut MoveOperands>),
        ) {
            if outputs.contains_op_or_alias(MoveOperands::destination_mut(move_))
                && !inputs.contains_op_or_alias(MoveOperands::destination_mut(move_))
            {
                MoveOperands::eliminate(move_);
            }
        }
        // The ret instruction makes any assignment before it unnecessary, except for
        // the one for its input.
        if Instruction::is_ret(instruction) || Instruction::is_tail_call(instruction) {
            for move_ in rt::values(
                ZoneVector::<*mut MoveOperands>::begin(moves as *mut ZoneVector<*mut MoveOperands>),
                ZoneVector::<*mut MoveOperands>::end(moves as *mut ZoneVector<*mut MoveOperands>),
            ) {
                if !inputs.contains_op_or_alias(MoveOperands::destination_mut(move_)) {
                    MoveOperands::eliminate(move_);
                }
            }
        }
    }

    /// Push down those moves in the gap of from that do not change the
    /// semantics of the from instruction, nor the semantics of the moves
    /// that remain behind.
    pub unsafe fn migrate_moves(this: *mut Self, to: *mut Instruction, from: *mut Instruction) {
        if Instruction::is_call(from) {
            return;
        }
        let from_moves = *Instruction::parallel_moves_mut(from).add(0);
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
        while i < Instruction::input_count(from) {
            OperandSet::insert_op(&raw mut dst_cant_be, Instruction::input_at_mut(from, i));
            i += 1;
        }
        // If an operand is output to the instruction, we cannot move assignments
        // where it appears on the RHS, because we would lose its value before the
        // instruction.
        // Same for temp operands.
        // The output can't appear on the LHS because we performed
        // remove_clobbered_destinations for the "from" instruction.
        let mut i: usize = 0;
        while i < Instruction::output_count(from) {
            OperandSet::insert_op(&raw mut src_cant_be, Instruction::output_at_mut(from, i));
            i += 1;
        }
        let mut i: usize = 0;
        while i < Instruction::temp_count(from) {
            OperandSet::insert_op(&raw mut src_cant_be, Instruction::temp_at_mut(from, i));
            i += 1;
        }
        for move_ in rt::values(
            ZoneVector::<*mut MoveOperands>::begin(from_moves as *mut ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end(from_moves as *mut ZoneVector<*mut MoveOperands>),
        ) {
            if MoveOperands::is_redundant(move_) {
                continue;
            }
            // Assume dest has a value "V". If we have a "dest = y" move, then we can't
            // move "z = dest", because z would become y rather than "V".
            // We assume compress_moves has happened before this, which means we don't
            // have more than one assignment to dest.
            OperandSet::insert_op(&raw mut src_cant_be, MoveOperands::destination_mut(move_));
        }
        // This set is usually small, e.g., for JetStream2 it has 16 elements or less
        // in 99.99% of the cases, hence use inline storage and fast linear search.
        // It is encoded as a `SmallMap` to `Dummy` values, since we don't have an
        // equivalent `SmallSet` type.
        rt::object!(move_candidates = SmallZoneMapMigrateMovesDummy::construct(Self::local_zone(this)));
        // We start with all the moves that don't have conflicting source or
        // destination operands are eligible for being moved down.
        for move_ in rt::values(
            ZoneVector::<*mut MoveOperands>::begin(from_moves as *mut ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end(from_moves as *mut ZoneVector<*mut MoveOperands>),
        ) {
            if MoveOperands::is_redundant(move_) {
                continue;
            }
            if !dst_cant_be.contains_op_or_alias(MoveOperands::destination_mut(move_)) {
                let mut key = MoveKey {
                    source: *MoveOperands::source_mut(move_),
                    destination: *MoveOperands::destination_mut(move_),
                };
                SmallMapMigrateMovesDummy::emplace_move_key(
                    move_candidates as *mut SmallMapMigrateMovesDummy,
                    &raw mut key,
                    &mut MigrateMovesDummy { _empty: 0 },
                );
            }
        }
        if SmallMapMigrateMovesDummy::empty(move_candidates as *const SmallMapMigrateMovesDummy) {
            return;
        }
        // Stabilize the candidate set.
        let mut changed = false;
        loop {
            changed = false;
            let mut iter = SmallMapMigrateMovesDummy::begin(move_candidates as *mut SmallMapMigrateMovesDummy);
            while !SmallMapIteratorMoveKeyMigrateMovesDummy::eq(
                &raw const iter,
                SmallMapMigrateMovesDummy::end(move_candidates as *mut SmallMapMigrateMovesDummy),
            ) {
                let mut parts = *SmallMapIteratorMoveKeyMigrateMovesDummy::deref(&raw const iter);
                let move_ = get::<MoveKey, MigrateMovesDummy>(&raw mut parts);
                if src_cant_be.contains_op_or_alias(&raw const (*move_).source) {
                    OperandSet::insert_op(&raw mut src_cant_be, &raw const (*move_).destination);
                    iter = SmallMapMigrateMovesDummy::erase(
                        move_candidates as *mut SmallMapMigrateMovesDummy,
                        &raw const iter,
                    );
                    changed = true;
                } else {
                    SmallMapIteratorMoveKeyMigrateMovesDummy::inc(&raw mut iter);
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
            if MoveOperands::is_redundant(move_) {
                continue;
            }
            let mut key = MoveKey {
                source: *MoveOperands::source_mut(move_),
                destination: *MoveOperands::destination_mut(move_),
            };
            if !SmallMapIteratorMoveKeyMigrateMovesDummy::eq(
                &SmallMapMigrateMovesDummy::find_move_key(
                    move_candidates as *mut SmallMapMigrateMovesDummy,
                    &raw const key,
                ),
                SmallMapMigrateMovesDummy::end(move_candidates as *mut SmallMapMigrateMovesDummy),
            ) {
                ParallelMove::add_move_with_operand_allocation_zone(
                    &raw mut to_move,
                    MoveOperands::source_mut(move_),
                    MoveOperands::destination_mut(move_),
                    Self::code_zone(this),
                );
                MoveOperands::eliminate(move_);
            }
        }
        if ZoneVector::<*mut MoveOperands>::empty(&raw const to_move.base) {
            return;
        }
        let dest = Instruction::get_or_create_parallel_move(to, GapPosition::START, Self::code_zone(this));
        Self::compress_moves(this, &raw mut to_move, dest as *mut ZoneVector<*mut MoveOperands>);
        for m in rt::values(
            ZoneVector::<*mut MoveOperands>::begin(&raw mut to_move.base),
            ZoneVector::<*mut MoveOperands>::end(&raw mut to_move.base),
        ) {
            ZoneVector::<*mut MoveOperands>::push_back(dest as *mut ZoneVector<*mut MoveOperands>, &raw const m);
        }
    }
}

/// This set is usually small, e.g., for JetStream2 it has 16 elements or less
/// in 99.99% of the cases, hence use inline storage and fast linear search.
/// It is encoded as a `SmallMap` to `Dummy` values, since we don't have an
/// equivalent `SmallSet` type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MigrateMovesDummy {
    pub _empty: u8,
}

#[cfg(feature = "v8")]
impl MoveOptimizer {
    /// Consolidate moves into the first gap.
    pub unsafe fn compress_moves(this: *mut Self, left: *mut ParallelMove, right: *mut ZoneVector<*mut MoveOperands>) {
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
                if MoveOperands::is_redundant(move_) {
                    continue;
                }
                ParallelMove::prepare_insert_after(left, move_, eliminated);
            }
            // Eliminate dead moves.
            for to_eliminate in rt::values(
                ZoneVector::<*mut MoveOperands>::begin(eliminated),
                ZoneVector::<*mut MoveOperands>::end(eliminated),
            ) {
                MoveOperands::eliminate(to_eliminate);
            }
            ZoneVector::<*mut MoveOperands>::clear(eliminated);
        }
        // Add all possibly modified moves from right side.
        for move_ in
            rt::values(ZoneVector::<*mut MoveOperands>::begin(right), ZoneVector::<*mut MoveOperands>::end(right))
        {
            if MoveOperands::is_redundant(move_) {
                continue;
            }
            ZoneVector::<*mut MoveOperands>::push_back(left as *mut ZoneVector<*mut MoveOperands>, &raw const move_);
        }
        // Nuke right.
        ZoneVector::<*mut MoveOperands>::clear(right);
    }

    /// Consolidate moves into the first gap.
    pub unsafe fn compress_gaps(this: *mut Self, instruction: *mut Instruction) {
        let i = find_first_non_empty_slot(instruction);
        if i == GapPosition::LAST_GAP_POSITION as i32 {
            swap_ref::<*mut ParallelMove>(
                Instruction::parallel_moves_mut(instruction).offset(GapPosition::FIRST_GAP_POSITION as isize),
                Instruction::parallel_moves_mut(instruction).offset(GapPosition::LAST_GAP_POSITION as isize),
            );
        } else if i == GapPosition::FIRST_GAP_POSITION as i32 {
            Self::compress_moves(
                this,
                *Instruction::parallel_moves_mut(instruction).offset(GapPosition::FIRST_GAP_POSITION as isize),
                *Instruction::parallel_moves_mut(instruction).offset(GapPosition::LAST_GAP_POSITION as isize)
                    as *mut ZoneVector<*mut MoveOperands>,
            );
        }
        // We either have no moves, or, after swapping or compressing, we have
        // all the moves in the first gap position, and none in the second/end gap
        // position.
        Instruction::parallel_moves_mut(instruction).offset(GapPosition::FIRST_GAP_POSITION as isize);
        Instruction::parallel_moves_mut(instruction).offset(GapPosition::LAST_GAP_POSITION as isize);
    }

    /// Attempt to push down to the last instruction those moves that can.
    pub unsafe fn compress_block(this: *mut Self, block: *mut InstructionBlock) {
        let first_instr_index = InstructionBlock::first_instruction_index(block);
        let last_instr_index = InstructionBlock::last_instruction_index(block);
        // Start by removing gap assignments where the output of the subsequent
        // instruction appears on LHS, as long as they are not needed by its input.
        let mut prev_instr = *ZoneVector::<*mut Instruction>::index_const(
            InstructionSequence::instructions(Self::code(this)),
            first_instr_index as usize,
        );
        Self::remove_clobbered_destinations(this, prev_instr);
        let mut index = first_instr_index.wrapping_add(1);
        while index <= last_instr_index {
            let instr = *ZoneVector::<*mut Instruction>::index_const(
                InstructionSequence::instructions(Self::code(this)),
                index as usize,
            );
            // Migrate to the gap of prev_instr eligible moves from instr.
            Self::migrate_moves(this, instr, prev_instr);
            // Remove gap assignments clobbered by instr's output.
            Self::remove_clobbered_destinations(this, instr);
            prev_instr = instr;
            index = index.wrapping_add(1);
        }
    }

    pub unsafe fn last_instruction(this: *const Self, block: *const InstructionBlock) -> *const Instruction {
        *ZoneVector::<*mut Instruction>::index_const(
            InstructionSequence::instructions(Self::code(this)),
            InstructionBlock::last_instruction_index(block) as usize,
        )
    }

    /// Consolidate common moves appearing across all predecessors of a block.
    pub unsafe fn optimize_merge(this: *mut Self, block: *mut InstructionBlock) {
        // Ensure that the last instruction in all incoming blocks don't contain
        // things that would prevent moving gap moves across them.
        let range = InstructionBlock::predecessors(block);
        for pred_index in rt::each(ZoneVector::<RpoNumber>::begin(range), ZoneVector::<RpoNumber>::end(range)) {
            let pred =
                InstructionSequence::instruction_block_at(Self::code(this), *pred_index) as *const InstructionBlock;
            // If the predecessor has more than one successor, we shouldn't attempt to
            // move down to this block (one of the successors) any of the gap moves,
            // because their effect may be necessary to the other successors.
            if InstructionBlock::successor_count(pred) > 1 {
                return;
            }
            let last_instr = *ZoneVector::<*mut Instruction>::index_const(
                InstructionSequence::instructions(Self::code(this)),
                InstructionBlock::last_instruction_index(pred) as usize,
            ) as *const Instruction;
            if Instruction::is_call(last_instr) {
                return;
            }
            if Instruction::temp_count(last_instr) != 0 {
                return;
            }
            if Instruction::output_count(last_instr) != 0 {
                return;
            }
            for i in 0..Instruction::input_count(last_instr) {
                let op = Instruction::input_at(last_instr, i);
                if !(*op).is_constant() && !(*op).is_immediate() {
                    return;
                }
            }
        }
        // This map is usually small, e.g., for JetStream2 in 99.5% of the cases it
        // has 16 elements or less. Hence use a `SmallMap` with inline storage and
        // fast linear search in the common case.
        // count
        rt::object!(SmallZoneMap<MoveKey, usize>, move_map = <SmallZoneMap<MoveKey, usize>>::construct(Self::local_zone(this)));
        let mut correct_counts: usize = 0;
        // Accumulate set of shared moves.
        let range_2 = InstructionBlock::predecessors(block);
        for pred_index in rt::each(ZoneVector::<RpoNumber>::begin(range_2), ZoneVector::<RpoNumber>::end(range_2)) {
            let pred =
                InstructionSequence::instruction_block_at(Self::code(this), *pred_index) as *const InstructionBlock;
            let instr = Self::last_instruction(this, pred);
            if (*Instruction::parallel_moves(instr).add(0)).is_null()
                || ZoneVector::<*mut MoveOperands>::empty(
                    *Instruction::parallel_moves(instr).add(0) as *const ZoneVector<*mut MoveOperands>
                )
            {
                return;
            }
            let range_3 = *Instruction::parallel_moves(instr).add(0);
            for at_3 in rt::each(
                ZoneVector::<*mut MoveOperands>::begin(range_3 as *mut ZoneVector<*mut MoveOperands>),
                ZoneVector::<*mut MoveOperands>::end(range_3 as *mut ZoneVector<*mut MoveOperands>),
            ) {
                let move_ = *at_3 as *const MoveOperands;
                if MoveOperands::is_redundant(move_) {
                    continue;
                }
                let src = *MoveOperands::source(move_);
                let dst = *MoveOperands::destination(move_);
                let mut key = MoveKey { source: src, destination: dst };
                let pair { first: it, second: inserted } =
                    SmallMapUsize::emplace(move_map as *mut SmallMapUsize, &raw mut key, &mut 1);
                if !inserted {
                    let p = &raw mut (*SmallMapIteratorMoveKeyUsize::arrow(&raw const it)).second;
                    *p = (*p).wrapping_add(1);
                    if (*SmallMapIteratorMoveKeyUsize::arrow(&raw const it)).second
                        == InstructionBlock::predecessor_count(block)
                    {
                        correct_counts = correct_counts.wrapping_add(1);
                    }
                }
            }
        }
        if SmallMapUsize::empty(move_map as *const SmallMapUsize) || correct_counts == 0 {
            return;
        }
        // Find insertion point.
        let instr = *ZoneVector::<*mut Instruction>::index_const(
            InstructionSequence::instructions(Self::code(this)),
            InstructionBlock::first_instruction_index(block) as usize,
        );
        if correct_counts != SmallMapUsize::size_move_key(move_map as *const SmallMapUsize) {
            // Moves that are unique to each predecessor won't be pushed to the common
            // successor.
            let mut conflicting_srcs = OperandSet::new(&raw mut (*this).operand_buffer1);
            let mut iter = SmallMapUsize::begin_2(move_map as *mut SmallMapUsize);
            while !SmallMapIteratorMoveKeyUsize::eq(
                &raw const iter,
                SmallMapUsize::end_2(move_map as *mut SmallMapUsize),
            ) {
                let pair { first: move_, second: count } = *SmallMapIteratorMoveKeyUsize::deref(&raw const iter);
                if count != InstructionBlock::predecessor_count(block) {
                    // Not all the moves in all the gaps are the same. Maybe some are. If
                    // there are such moves, we could move them, but the destination of the
                    // moves staying behind can't appear as a source of a common move,
                    // because the move staying behind will clobber this destination.
                    OperandSet::insert_op(&raw mut conflicting_srcs, &raw const move_.destination);
                    iter = SmallMapUsize::erase_move_key(move_map as *mut SmallMapUsize, &raw const iter);
                } else {
                    SmallMapIteratorMoveKeyUsize::inc(&raw mut iter);
                }
            }
            let mut changed = false;
            loop {
                // If a common move can't be pushed to the common successor, then its
                // destination also can't appear as source to any move being pushed.
                changed = false;
                let mut iter = SmallMapUsize::begin_2(move_map as *mut SmallMapUsize);
                while !SmallMapIteratorMoveKeyUsize::eq(
                    &raw const iter,
                    SmallMapUsize::end_2(move_map as *mut SmallMapUsize),
                ) {
                    let move_ = (*SmallMapIteratorMoveKeyUsize::deref(&raw const iter)).first;
                    if conflicting_srcs.contains_op_or_alias(&raw const move_.source) {
                        OperandSet::insert_op(&raw mut conflicting_srcs, &raw const move_.destination);
                        iter = SmallMapUsize::erase_move_key(move_map as *mut SmallMapUsize, &raw const iter);
                        changed = true;
                    } else {
                        SmallMapIteratorMoveKeyUsize::inc(&raw mut iter);
                    }
                }
                if !changed {
                    break;
                }
            }
        }
        if SmallMapUsize::empty(move_map as *const SmallMapUsize) {
            return;
        }
        let mut gap_initialized = true;
        if !(*Instruction::parallel_moves_mut(instr).add(0)).is_null()
            && !ZoneVector::<*mut MoveOperands>::empty(
                *Instruction::parallel_moves_mut(instr).add(0) as *const ZoneVector<*mut MoveOperands>
            )
        {
            // Will compress after insertion.
            gap_initialized = false;
            swap_ref::<*mut ParallelMove>(
                Instruction::parallel_moves_mut(instr).add(0),
                Instruction::parallel_moves_mut(instr).add(1),
            );
        }
        let moves = Instruction::get_or_create_parallel_move(instr, GapPosition::START, Self::code_zone(this));
        // Delete relevant entries in predecessors and move everything to block.
        let mut first_iteration = true;
        let range_3 = InstructionBlock::predecessors(block);
        for pred_index in rt::each(ZoneVector::<RpoNumber>::begin(range_3), ZoneVector::<RpoNumber>::end(range_3)) {
            let pred =
                InstructionSequence::instruction_block_at(Self::code(this), *pred_index) as *const InstructionBlock;
            let range_4 = *Instruction::parallel_moves(Self::last_instruction(this, pred)).add(0);
            for move_ in rt::values(
                ZoneVector::<*mut MoveOperands>::begin(range_4 as *mut ZoneVector<*mut MoveOperands>),
                ZoneVector::<*mut MoveOperands>::end(range_4 as *mut ZoneVector<*mut MoveOperands>),
            ) {
                if MoveOperands::is_redundant(move_) {
                    continue;
                }
                let mut key = MoveKey {
                    source: *MoveOperands::source_mut(move_),
                    destination: *MoveOperands::destination_mut(move_),
                };
                let it = SmallMapUsize::find_move_key(move_map as *mut SmallMapUsize, &raw const key);
                if !SmallMapIteratorMoveKeyUsize::eq(
                    &raw const it,
                    SmallMapUsize::end_2(move_map as *mut SmallMapUsize),
                ) {
                    if first_iteration {
                        ParallelMove::add_move(
                            moves,
                            MoveOperands::source_mut(move_),
                            MoveOperands::destination_mut(move_),
                        );
                    }
                    MoveOperands::eliminate(move_);
                }
            }
            first_iteration = false;
        }
        // Compress.
        if !gap_initialized {
            Self::compress_moves(
                this,
                *Instruction::parallel_moves_mut(instr).add(0),
                *Instruction::parallel_moves_mut(instr).add(1) as *mut ZoneVector<*mut MoveOperands>,
            );
        }
        Self::compress_block(this, block);
    }
}

#[cfg(feature = "v8")]
pub unsafe fn is_slot(op: *const InstructionOperand) -> bool {
    InstructionOperand::is_stack_slot(op) || InstructionOperand::is_fp_stack_slot(op)
}

#[cfg(feature = "v8")]
pub unsafe fn is64_bits_wide(op: *const InstructionOperand) -> bool {
    let rep = (*LocationOperand::cast_2(op)).representation();
    // We can't use {element_size_in_bytes} because it's made for on-heap object
    // slots and assumes that Tagged == kCompressed, whereas for the purpose
    // here we specifically need to distinguish those cases.
    matches!(rep, MachineRepresentation::Tagged | MachineRepresentation::TaggedPointer | MachineRepresentation::Word64)
}

#[cfg(feature = "v8")]
pub unsafe fn is_simd256(op: *const InstructionOperand) -> bool {
    (*op).is_any_location_operand()
        && matches!((*LocationOperand::cast_2(op)).representation(), MachineRepresentation::Simd256)
}

#[cfg(feature = "v8")]
pub unsafe fn load_compare(a: *const MoveOperands, b: *const MoveOperands) -> bool {
    if !InstructionOperand::equals_canonicalized(MoveOperands::source(a), MoveOperands::source(b)) {
        return InstructionOperand::compare_canonicalized(MoveOperands::source(a), MoveOperands::source(b));
    }
    // Simd256 must be preferred over Simd128 as the group's representative
    // destination. kSimd256 and kSimd128 may share the same virtual register
    // (e.g. an elided 128-bit lane-0 extraction aliased to its 256-bit
    // producer on x64), so a Simd256 destination must never be rewritten to
    // source from a Simd128 one, which would silently zero the upper 128 bits.
    if is_simd256(MoveOperands::destination(a)) && !is_simd256(MoveOperands::destination(b)) {
        return true;
    }
    if !is_simd256(MoveOperands::destination(a)) && is_simd256(MoveOperands::destination(b)) {
        return false;
    }
    // The replacements below are only safe if wider values are preferred.
    // In particular, replacing an uncompressed pointer with a compressed
    // pointer is disallowed.
    if InstructionOperand::is_location_operand(MoveOperands::destination(a))
        && InstructionOperand::is_location_operand(MoveOperands::destination(b))
    {
        if is64_bits_wide(MoveOperands::destination(a)) && !is64_bits_wide(MoveOperands::destination(b)) {
            return true;
        }
        if !is64_bits_wide(MoveOperands::destination(a)) && is64_bits_wide(MoveOperands::destination(b)) {
            return false;
        }
    }
    if is_slot(MoveOperands::destination(a)) && !is_slot(MoveOperands::destination(b)) {
        return false;
    }
    if !is_slot(MoveOperands::destination(a)) && is_slot(MoveOperands::destination(b)) {
        return true;
    }
    InstructionOperand::compare_canonicalized(MoveOperands::destination(a), MoveOperands::destination(b))
}

#[cfg(feature = "v8")]
impl MoveOptimizer {
    /// Split multiple loads of the same constant or stack slot off into the second
    /// slot and keep remaining moves in the first slot.
    pub unsafe fn finalize_moves(this: *mut Self, instr: *mut Instruction) {
        let loads = Self::local_vector(this);
        let parallel_moves = *Instruction::parallel_moves_mut(instr).add(0);
        if parallel_moves.is_null() {
            return;
        }
        // Find all the loads.
        for move_ in rt::values(
            ZoneVector::<*mut MoveOperands>::begin(parallel_moves as *mut ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end(parallel_moves as *mut ZoneVector<*mut MoveOperands>),
        ) {
            if MoveOperands::is_redundant(move_) {
                continue;
            }
            if (*MoveOperands::source_mut(move_)).is_constant() || is_slot(MoveOperands::source_mut(move_)) {
                ZoneVector::<*mut MoveOperands>::push_back(loads, &raw const move_);
            }
        }
        if ZoneVector::<*mut MoveOperands>::empty(loads) {
            return;
        }
        // Group the loads by source, moving the preferred destination to the
        // beginning of the group.
        sort_with_comp_ptr::<*mut MoveOperands, Option<unsafe fn(*const MoveOperands, *const MoveOperands) -> bool>>(
            ZoneVector::<*mut MoveOperands>::begin(loads),
            ZoneVector::<*mut MoveOperands>::end(loads),
            Some(load_compare),
        );
        let mut group_begin: *mut MoveOperands = std::ptr::null_mut::<MoveOperands>();
        for load in
            rt::values(ZoneVector::<*mut MoveOperands>::begin(loads), ZoneVector::<*mut MoveOperands>::end(loads))
        {
            // New group.
            if group_begin.is_null()
                || !InstructionOperand::equals_canonicalized(
                    MoveOperands::source_mut(load),
                    MoveOperands::source_mut(group_begin),
                )
            {
                group_begin = load;
                continue;
            }
            // Nothing to be gained from splitting here. However, due to the sorting
            // scheme, there could be optimizable groups of loads later in the group,
            // so bump the {group_begin} along.
            if is_slot(MoveOperands::destination_mut(group_begin)) {
                group_begin = load;
                continue;
            }
            // Insert new move into slot 1.
            ParallelMove::add_move(
                Instruction::get_or_create_parallel_move(instr, GapPosition::END, Self::code_zone(this)),
                MoveOperands::destination_mut(group_begin),
                MoveOperands::destination_mut(load),
            );
            MoveOperands::eliminate(load);
        }
        ZoneVector::<*mut MoveOperands>::clear(loads);
    }
}

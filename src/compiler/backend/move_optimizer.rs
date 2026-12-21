// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/move-optimizer.cc, src/compiler/backend/move-optimizer.h

use crate::lib::algorithm::sort_with_comp_ptr;
use crate::lib::tree::{TreeNodeMigrateMovesDummy, TreeNodeUsizeMoveKey, __tree_iterator};
use crate::lib::tuple::tie_with_2_args;
use crate::lib::utility::{get, pair, swap_mut};
use crate::opaque::__value_type;
use crate::src::base::small_map::SmallMapMigrateMovesDummy;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::compiler::backend::instruction::{
    GapPosition, Instruction, InstructionBlock, InstructionOperand, InstructionSequence, LocationOperand, MoveOperands,
    ParallelMove,
};
use crate::src::copies::lib::tuple::eq_instruction_operand;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{InstructionOperandVector, SmallZoneMap, SmallZoneMapMoveKey, ZoneVector};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizer {
    pub local_zone: Ptr<Zone>,
    pub code: Ptr<InstructionSequence>,
    pub local_vector: ZoneVector<Ptr<MoveOperands>>,
    /// Reusable buffers for storing operand sets. We need at most two sets
    /// at any given time, so we create two buffers.
    pub operand_buffer1: InstructionOperandVector,
    pub operand_buffer2: InstructionOperandVector,
}

impl MoveOptimizer {
    #[inline]
    pub unsafe fn code(&self) -> Ptr<InstructionSequence> { self.code }

    #[inline]
    pub unsafe fn local_zone(&self) -> Ptr<Zone> { self.local_zone }

    #[inline]
    pub unsafe fn code_zone(&self) -> Ptr<Zone> { self.code().zone() }

    #[inline]
    pub unsafe fn local_vector(&self) -> Ptr<ZoneVector<Ptr<MoveOperands>>> { self.local_vector.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveKey {
    pub source: InstructionOperand,
    pub destination: InstructionOperand,
}

impl MoveKey {
    #[inline]
    pub unsafe fn lt(&self, other: Ptr<Self>) -> bool {
        if self.source.ne(other.source.p()) {
            return self.source.compare(other.source);
        }
        self.destination.compare(other.destination)
    }

    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        eq_instruction_operand(
            Ptr::to(&mut tie_with_2_args(self.source.p(), self.destination.p())),
            Ptr::to(&mut tie_with_2_args(other.source.p(), other.destination.p())),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandSet {
    pub set: Ptr<InstructionOperandVector>,
}

impl OperandSet {
    #[inline]
    pub unsafe fn new(buffer: Ptr<InstructionOperandVector>) -> Self {
        let this = Self { set: buffer };
        buffer.clear();
        this
    }

    #[inline]
    pub unsafe fn insert_op(&self, op: Ptr<InstructionOperand>) { self.set.push_back_copy(op); }

    #[inline]
    pub unsafe fn contains_op_or_alias(self, op: Ptr<InstructionOperand>) -> bool {
        for elem in rt::each(self.set.begin_mut(), self.set.end_mut()) {
            if elem.interferes_with(op) {
                return true;
            }
        }
        false
    }
}

pub unsafe fn find_first_non_empty_slot(instr: Ptr<Instruction>) -> i32 {
    let mut i = GapPosition::FIRST_GAP_POSITION as i32;
    while i <= GapPosition::LAST_GAP_POSITION as i32 {
        'next: {
            let moves = *instr.parallel_moves().offset(i as isize);
            if moves.is_null() {
                break 'next;
            }
            for move_ in rt::values(moves.begin_mut(), moves.end_mut()) {
                if !move_.is_redundant() {
                    return i;
                }
                move_.eliminate();
            }
            moves.clear(); // Clear this redundant move.
        }
        i += 1;
    }
    i
}

impl MoveOptimizer {
    pub unsafe fn construct(&self, local_zone: Ptr<Zone>, code: Ptr<InstructionSequence>) {
        self.m().local_zone = local_zone;
        self.m().code = code;
        self.m().local_vector = ZoneVector::<Ptr<MoveOperands>>::new(local_zone);
        self.m().operand_buffer1 = InstructionOperandVector::new(local_zone);
        self.m().operand_buffer2 = InstructionOperandVector::new(local_zone);
    }

    pub unsafe fn run(&self) {
        let range = self.code().instructions();
        for instruction in rt::values(range.begin(), range.end()) {
            self.compress_gaps(instruction);
        }
        let range_2 = self.code().instruction_blocks();
        for block in rt::values(range_2.begin(), range_2.end()) {
            self.compress_block(block);
        }
        let range_3 = self.code().instruction_blocks();
        for block in rt::values(range_3.begin(), range_3.end()) {
            if block.predecessor_count() <= 1 {
                continue;
            }
            if !block.is_deferred() {
                let mut has_only_deferred = true;
                let range_4 = block.predecessors_mut();
                for pred_id in rt::each(range_4.begin_mut(), range_4.end_mut()) {
                    if !self.code().instruction_block_at_mut(*pred_id).is_deferred() {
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
            self.optimize_merge(block);
        }
        let range_4 = self.code().instructions();
        for gap in rt::values(range_4.begin(), range_4.end()) {
            self.finalize_moves(gap);
        }
    }

    pub unsafe fn remove_clobbered_destinations(&self, instruction: Ptr<Instruction>) {
        if instruction.is_call() {
            return;
        }
        let moves = *instruction.parallel_moves_mut().add(0);
        if moves.is_null() {
            return;
        }
        // DCHECK(instruction->parallel_moves()[1] == nullptr || instruction->parallel_moves()[1]->empty());
        let outputs = OperandSet::new(self.operand_buffer1.p());
        let inputs = OperandSet::new(self.operand_buffer2.p());
        // Outputs and temps are treated together as potentially clobbering a
        // destination operand.
        let mut i: usize = 0;
        while i < instruction.output_count() {
            outputs.insert_op(instruction.output_at_mut(i));
            i += 1;
        }
        let mut i: usize = 0;
        while i < instruction.temp_count() {
            outputs.insert_op(instruction.temp_at_mut(i));
            i += 1;
        }
        // Input operands block elisions.
        let mut i: usize = 0;
        while i < instruction.input_count() {
            inputs.insert_op(instruction.input_at_mut(i));
            i += 1;
        }
        // Elide moves made redundant by the instruction.
        for move_ in rt::values(moves.begin_mut(), moves.end_mut()) {
            if outputs.contains_op_or_alias(move_.destination_mut())
                && !inputs.contains_op_or_alias(move_.destination_mut())
            {
                move_.eliminate();
            }
        }
        // The ret instruction makes any assignment before it unnecessary, except for
        // the one for its input.
        if instruction.is_ret() || instruction.is_tail_call() {
            for move_ in rt::values(moves.begin_mut(), moves.end_mut()) {
                if !inputs.contains_op_or_alias(move_.destination_mut()) {
                    move_.eliminate();
                }
            }
        }
    }

    /// Push down those moves in the gap of from that do not change the
    /// semantics of the from instruction, nor the semantics of the moves
    /// that remain behind.
    pub unsafe fn migrate_moves(&self, to: Ptr<Instruction>, from: Ptr<Instruction>) {
        if from.is_call() {
            return;
        }
        let from_moves = *from.parallel_moves_mut().add(0);
        if from_moves.is_null() || from_moves.empty() {
            return;
        }
        let dst_cant_be = OperandSet::new(self.operand_buffer1.p());
        let src_cant_be = OperandSet::new(self.operand_buffer2.p());
        // If an operand is an input to the instruction, we cannot move assignments
        // where it appears on the LHS.
        let mut i: usize = 0;
        while i < from.input_count() {
            dst_cant_be.insert_op(from.input_at_mut(i));
            i += 1;
        }
        // If an operand is output to the instruction, we cannot move assignments
        // where it appears on the RHS, because we would lose its value before the
        // instruction.
        // Same for temp operands.
        // The output can't appear on the LHS because we performed
        // remove_clobbered_destinations for the "from" instruction.
        let mut i: usize = 0;
        while i < from.output_count() {
            src_cant_be.insert_op(from.output_at_mut(i));
            i += 1;
        }
        let mut i: usize = 0;
        while i < from.temp_count() {
            src_cant_be.insert_op(from.temp_at_mut(i));
            i += 1;
        }
        for move_ in rt::values(from_moves.begin_mut(), from_moves.end_mut()) {
            if move_.is_redundant() {
                continue;
            }
            // Assume dest has a value "V". If we have a "dest = y" move, then we can't
            // move "z = dest", because z would become y rather than "V".
            // We assume compress_moves has happened before this, which means we don't
            // have more than one assignment to dest.
            src_cant_be.insert_op(move_.destination_mut());
        }
        // This set is usually small, e.g., for JetStream2 it has 16 elements or less
        // in 99.99% of the cases, hence use inline storage and fast linear search.
        // It is encoded as a `SmallMap` to `Dummy` values, since we don't have an
        // equivalent `SmallSet` type.
        rt::object!(move_candidates = SmallZoneMapMoveKey::construct(self.local_zone()));
        // We start with all the moves that don't have conflicting source or
        // destination operands are eligible for being moved down.
        for move_ in rt::values(from_moves.begin_mut(), from_moves.end_mut()) {
            if move_.is_redundant() {
                continue;
            }
            if !dst_cant_be.contains_op_or_alias(move_.destination_mut()) {
                let mut key = MoveKey { source: *move_.source_mut(), destination: *move_.destination_mut() };
                SmallMapMigrateMovesDummy::emplace(
                    &*move_candidates,
                    key.p(),
                    Ptr::to(&mut MigrateMovesDummy { _empty: 0 }),
                );
            }
        }
        if SmallMapMigrateMovesDummy::empty(&*move_candidates) {
            return;
        }
        // Stabilize the candidate set.
        let mut changed = false;
        loop {
            changed = false;
            let mut iter = SmallMapMigrateMovesDummy::begin_mut(&*move_candidates);
            while !iter.eq::<__tree_iterator<__value_type<MoveKey, MigrateMovesDummy>, Ptr<TreeNodeMigrateMovesDummy>>>(
                SmallMapMigrateMovesDummy::end_mut(&*move_candidates),
            ) {
                let mut parts = *iter.deref();
                let move_ = get(parts.p());
                if src_cant_be.contains_op_or_alias(move_.source.p()) {
                    src_cant_be.insert_op(move_.destination.p());
                    iter = SmallMapMigrateMovesDummy::erase(&*move_candidates, iter.p());
                    changed = true;
                } else {
                    iter.inc();
                }
            }
            if !changed {
                break;
            }
        }
        let mut to_move = ParallelMove::new(self.local_zone());
        for move_ in rt::values(from_moves.begin_mut(), from_moves.end_mut()) {
            if move_.is_redundant() {
                continue;
            }
            let mut key = MoveKey { source: *move_.source_mut(), destination: *move_.destination_mut() };
            if !SmallMapMigrateMovesDummy::find(&*move_candidates, key.p()).eq::<__tree_iterator<
                __value_type<MoveKey, MigrateMovesDummy>,
                Ptr<TreeNodeMigrateMovesDummy>,
            >>(
                SmallMapMigrateMovesDummy::end_mut(&*move_candidates),
            ) {
                to_move.add_move_with_operand_allocation_zone(
                    move_.source_mut(),
                    move_.destination_mut(),
                    self.code_zone(),
                );
                move_.eliminate();
            }
        }
        if to_move.empty() {
            return;
        }
        let dest = to.get_or_create_parallel_move(GapPosition::START, self.code_zone());
        self.compress_moves(to_move.p(), dest.cast());
        // DCHECK(dest->empty());
        for m in rt::values(to_move.begin_mut(), to_move.end_mut()) {
            dest.push_back_copy(m.p());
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

impl MoveOptimizer {
    /// Consolidate moves into the first gap.
    pub unsafe fn compress_moves(&self, left: Ptr<ParallelMove>, right: Ptr<ZoneVector<Ptr<MoveOperands>>>) {
        if right.is_null() {
            return;
        }
        let eliminated = self.local_vector();
        // DCHECK(eliminated.empty());
        if !left.empty() {
            // Modify the right moves in place and collect moves that will be killed by
            // merging the two gaps.
            for move_ in rt::values(right.begin_mut(), right.end_mut()) {
                if move_.is_redundant() {
                    continue;
                }
                left.prepare_insert_after(move_, eliminated);
            }
            // Eliminate dead moves.
            for to_eliminate in rt::values(eliminated.begin_mut(), eliminated.end_mut()) {
                to_eliminate.eliminate();
            }
            eliminated.clear();
        }
        // Add all possibly modified moves from right side.
        for move_ in rt::values(right.begin_mut(), right.end_mut()) {
            if move_.is_redundant() {
                continue;
            }
            left.push_back_copy(move_.p());
        }
        // Nuke right.
        right.clear();
        // DCHECK(eliminated.empty());
    }

    /// Consolidate moves into the first gap.
    pub unsafe fn compress_gaps(&self, instruction: Ptr<Instruction>) {
        let i = find_first_non_empty_slot(instruction);
        if i == GapPosition::LAST_GAP_POSITION as i32 {
            swap_mut(
                instruction.parallel_moves_mut().offset(GapPosition::FIRST_GAP_POSITION as isize),
                instruction.parallel_moves_mut().offset(GapPosition::LAST_GAP_POSITION as isize),
            );
        } else if i == GapPosition::FIRST_GAP_POSITION as i32 {
            self.compress_moves(
                *instruction.parallel_moves_mut().offset(GapPosition::FIRST_GAP_POSITION as isize),
                (*instruction.parallel_moves_mut().offset(GapPosition::LAST_GAP_POSITION as isize)).cast(),
            );
        }
        // We either have no moves, or, after swapping or compressing, we have
        // all the moves in the first gap position, and none in the second/end gap
        // position.
        instruction.parallel_moves_mut().offset(GapPosition::FIRST_GAP_POSITION as isize);
        instruction.parallel_moves_mut().offset(GapPosition::LAST_GAP_POSITION as isize);
        // DCHECK(!has_moves || (first != nullptr && (last == nullptr || last->empty())));
    }

    /// Attempt to push down to the last instruction those moves that can.
    pub unsafe fn compress_block(&self, block: Ptr<InstructionBlock>) {
        let first_instr_index = block.first_instruction_index();
        let last_instr_index = block.last_instruction_index();
        // Start by removing gap assignments where the output of the subsequent
        // instruction appears on LHS, as long as they are not needed by its input.
        let mut prev_instr = *self.code().instructions().index(first_instr_index as usize);
        self.remove_clobbered_destinations(prev_instr);
        let mut index = first_instr_index.wrapping_add(1);
        while index <= last_instr_index {
            let instr = *self.code().instructions().index(index as usize);
            // Migrate to the gap of prev_instr eligible moves from instr.
            self.migrate_moves(instr, prev_instr);
            // Remove gap assignments clobbered by instr's output.
            self.remove_clobbered_destinations(instr);
            prev_instr = instr;
            index = index.wrapping_add(1);
        }
    }

    pub unsafe fn last_instruction(&self, block: Ptr<InstructionBlock>) -> Ptr<Instruction> {
        *self.code().instructions().index(block.last_instruction_index() as usize)
    }

    /// Consolidate common moves appearing across all predecessors of a block.
    pub unsafe fn optimize_merge(&self, block: Ptr<InstructionBlock>) {
        rt::dcheck!(1 < block.predecessor_count());
        // Ensure that the last instruction in all incoming blocks don't contain
        // things that would prevent moving gap moves across them.
        let range = block.predecessors_mut();
        for pred_index in rt::each(range.begin_mut(), range.end_mut()) {
            let pred = self.code().instruction_block_at_mut(*pred_index);
            // If the predecessor has more than one successor, we shouldn't attempt to
            // move down to this block (one of the successors) any of the gap moves,
            // because their effect may be necessary to the other successors.
            if pred.successor_count() > 1 {
                return;
            }
            let last_instr = *self.code().instructions().index(pred.last_instruction_index() as usize);
            if last_instr.is_call() {
                return;
            }
            if last_instr.temp_count() != 0 {
                return;
            }
            if last_instr.output_count() != 0 {
                return;
            }
            for i in 0..last_instr.input_count() {
                let op = last_instr.input_at(i);
                if !op.is_constant() && !op.is_immediate() {
                    return;
                }
            }
        }
        // This map is usually small, e.g., for JetStream2 in 99.5% of the cases it
        // has 16 elements or less. Hence use a `SmallMap` with inline storage and
        // fast linear search in the common case.
        // count
        rt::object!(SmallZoneMap<MoveKey, usize>, move_map = <SmallZoneMap<MoveKey, usize>>::construct(self.local_zone()));
        let mut correct_counts: usize = 0;
        // Accumulate set of shared moves.
        let range_2 = block.predecessors_mut();
        for pred_index in rt::each(range_2.begin_mut(), range_2.end_mut()) {
            let pred = self.code().instruction_block_at_mut(*pred_index);
            let instr = self.last_instruction(pred);
            if (*instr.parallel_moves().add(0)).is_null() || (*instr.parallel_moves().add(0)).empty() {
                return;
            }
            let range_3 = *instr.parallel_moves().add(0);
            for at_3 in rt::each(range_3.begin_mut(), range_3.end_mut()) {
                let move_ = *at_3;
                if move_.is_redundant() {
                    continue;
                }
                let src = *move_.source();
                let dst = *move_.destination();
                let mut key = MoveKey { source: src, destination: dst };
                let pair { first: it, second: inserted } = move_map.emplace(key.p(), Ptr::to(&mut 1));
                if !inserted {
                    let p = it.arrow().second.p();
                    *p.m() = (*p).wrapping_add(1);
                    if it.arrow().second == block.predecessor_count() {
                        correct_counts = correct_counts.wrapping_add(1);
                    }
                }
            }
        }
        if move_map.empty() || correct_counts == 0 {
            return;
        }
        // Find insertion point.
        let instr = *self.code().instructions().index(block.first_instruction_index() as usize);
        if correct_counts != move_map.size() {
            // Moves that are unique to each predecessor won't be pushed to the common
            // successor.
            let conflicting_srcs = OperandSet::new(self.operand_buffer1.p());
            let mut iter = move_map.begin();
            while !iter.eq::<__tree_iterator<__value_type<MoveKey, usize>, Ptr<TreeNodeUsizeMoveKey>>>(move_map.end()) {
                let pair { first: move_, second: count } = *iter.deref();
                if count != block.predecessor_count() {
                    // Not all the moves in all the gaps are the same. Maybe some are. If
                    // there are such moves, we could move them, but the destination of the
                    // moves staying behind can't appear as a source of a common move,
                    // because the move staying behind will clobber this destination.
                    conflicting_srcs.insert_op(move_.destination.p());
                    iter = move_map.erase(iter.p());
                } else {
                    iter.inc();
                }
            }
            let mut changed = false;
            loop {
                // If a common move can't be pushed to the common successor, then its
                // destination also can't appear as source to any move being pushed.
                changed = false;
                let mut iter = move_map.begin();
                while !iter
                    .eq::<__tree_iterator<__value_type<MoveKey, usize>, Ptr<TreeNodeUsizeMoveKey>>>(move_map.end())
                {
                    let move_ = iter.deref().first;
                    // DCHECK_EQ(block->predecessor_count(), count);
                    if conflicting_srcs.contains_op_or_alias(move_.source.p()) {
                        conflicting_srcs.insert_op(move_.destination.p());
                        iter = move_map.erase(iter.p());
                        changed = true;
                    } else {
                        iter.inc();
                    }
                }
                if !changed {
                    break;
                }
            }
        }
        if move_map.empty() {
            return;
        }
        rt::dcheck!(!instr.is_null());
        let mut gap_initialized = true;
        if !(*instr.parallel_moves_mut().add(0)).is_null() && !(*instr.parallel_moves_mut().add(0)).empty() {
            // Will compress after insertion.
            gap_initialized = false;
            swap_mut(instr.parallel_moves_mut().add(0), instr.parallel_moves_mut().add(1));
        }
        let moves = instr.get_or_create_parallel_move(GapPosition::START, self.code_zone());
        // Delete relevant entries in predecessors and move everything to block.
        let mut first_iteration = true;
        let range_3 = block.predecessors_mut();
        for pred_index in rt::each(range_3.begin_mut(), range_3.end_mut()) {
            let pred = self.code().instruction_block_at_mut(*pred_index);
            let range_4 = *self.last_instruction(pred).parallel_moves().add(0);
            for move_ in rt::values(range_4.begin_mut(), range_4.end_mut()) {
                if move_.is_redundant() {
                    continue;
                }
                let mut key = MoveKey { source: *move_.source_mut(), destination: *move_.destination_mut() };
                let it = move_map.find(key.p());
                if !it.eq::<__tree_iterator<__value_type<MoveKey, usize>, Ptr<TreeNodeUsizeMoveKey>>>(move_map.end()) {
                    if first_iteration {
                        moves.add_move(move_.source_mut(), move_.destination_mut());
                    }
                    move_.eliminate();
                }
            }
            first_iteration = false;
        }
        // Compress.
        if !gap_initialized {
            self.compress_moves(*instr.parallel_moves_mut().add(0), (*instr.parallel_moves_mut().add(1)).cast());
        }
        self.compress_block(block);
    }
}

pub unsafe fn is_slot(op: Ptr<InstructionOperand>) -> bool { op.is_stack_slot() || op.is_fp_stack_slot() }

pub unsafe fn is64_bits_wide(op: Ptr<InstructionOperand>) -> bool {
    let rep = LocationOperand::cast(op).representation();
    // We can't use {element_size_in_bytes} because it's made for on-heap object
    // slots and assumes that Tagged == kCompressed, whereas for the purpose
    // here we specifically need to distinguish those cases.
    matches!(rep, MachineRepresentation::Tagged | MachineRepresentation::TaggedPointer | MachineRepresentation::Word64)
}

pub unsafe fn is_simd256(op: Ptr<InstructionOperand>) -> bool {
    op.is_any_location_operand() && matches!(LocationOperand::cast(op).representation(), MachineRepresentation::Simd256)
}

pub unsafe fn load_compare(a: Ptr<MoveOperands>, b: Ptr<MoveOperands>) -> bool {
    if !a.source().equals_canonicalized(b.source()) {
        return a.source().compare_canonicalized(b.source());
    }
    // Simd256 must be preferred over Simd128 as the group's representative
    // destination. kSimd256 and kSimd128 may share the same virtual register
    // (e.g. an elided 128-bit lane-0 extraction aliased to its 256-bit
    // producer on x64), so a Simd256 destination must never be rewritten to
    // source from a Simd128 one, which would silently zero the upper 128 bits.
    if is_simd256(a.destination()) && !is_simd256(b.destination()) {
        return true;
    }
    if !is_simd256(a.destination()) && is_simd256(b.destination()) {
        return false;
    }
    // The replacements below are only safe if wider values are preferred.
    // In particular, replacing an uncompressed pointer with a compressed
    // pointer is disallowed.
    if a.destination().is_location_operand() && b.destination().is_location_operand() {
        if is64_bits_wide(a.destination()) && !is64_bits_wide(b.destination()) {
            return true;
        }
        if !is64_bits_wide(a.destination()) && is64_bits_wide(b.destination()) {
            return false;
        }
    }
    if is_slot(a.destination()) && !is_slot(b.destination()) {
        return false;
    }
    if !is_slot(a.destination()) && is_slot(b.destination()) {
        return true;
    }
    a.destination().compare_canonicalized(b.destination())
}

pub unsafe fn load_compare_plain(p0: *const MoveOperands, p1: *const MoveOperands) -> bool {
    load_compare(Ptr::new(p0), Ptr::new(p1))
}

impl MoveOptimizer {
    /// Split multiple loads of the same constant or stack slot off into the second
    /// slot and keep remaining moves in the first slot.
    pub unsafe fn finalize_moves(&self, instr: Ptr<Instruction>) {
        let loads = self.local_vector();
        // DCHECK(loads.empty());
        let parallel_moves = *instr.parallel_moves_mut().add(0);
        if parallel_moves.is_null() {
            return;
        }
        // Find all the loads.
        for move_ in rt::values(parallel_moves.begin_mut(), parallel_moves.end_mut()) {
            if move_.is_redundant() {
                continue;
            }
            if move_.source_mut().is_constant() || is_slot(move_.source_mut()) {
                loads.push_back_copy(move_.p());
            }
        }
        if loads.empty() {
            return;
        }
        // Group the loads by source, moving the preferred destination to the
        // beginning of the group.
        sort_with_comp_ptr::<Option<unsafe fn(*const MoveOperands, *const MoveOperands) -> bool>, _>(
            loads.begin_mut(),
            loads.end_mut(),
            Some(load_compare_plain),
        );
        let mut group_begin: Ptr<MoveOperands> = Ptr::null();
        for load in rt::values(loads.begin_mut(), loads.end_mut()) {
            // New group.
            if group_begin.is_null() || !load.source_mut().equals_canonicalized(group_begin.source_mut()) {
                group_begin = load;
                continue;
            }
            // Nothing to be gained from splitting here. However, due to the sorting
            // scheme, there could be optimizable groups of loads later in the group,
            // so bump the {group_begin} along.
            if is_slot(group_begin.destination_mut()) {
                group_begin = load;
                continue;
            }
            // Insert new move into slot 1.
            instr
                .get_or_create_parallel_move(GapPosition::END, self.code_zone())
                .add_move(group_begin.destination_mut(), load.destination_mut());
            load.eliminate();
        }
        loads.clear();
    }
}

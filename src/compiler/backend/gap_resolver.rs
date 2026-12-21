// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/gap-resolver.cc, src/compiler/backend/gap-resolver.h

use std::ptr;
use crate::lib::memory::allocator;
use crate::lib::utility::swap_mut;
use crate::lib::vector::vector;
use crate::src::base::enum_set::EnumSet;
use crate::src::codegen::machine_type::{MachineRepresentation, is_floating_point};
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, InstructionOperand, LocationKind, LocationOperand, MoveOperands, ParallelMove, is32_bit_operand,
};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::codegen::machine_type::element_size_in_pointers};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapResolver {
    /// Assembler used to emit moves and save registers.
    pub assembler: Ptr<GapResolverAssembler>,
}

/// Interface used by the gap resolver to emit moves and swaps.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapResolverAssembler {
    pub vptr: Ptr<rt::Table>,
    pub temp_slots: i32,
}

impl GapResolverAssembler {
    #[inline]
    pub unsafe fn destroy(&self) {}

    /// Assemble move.
    #[inline(always)]
    pub unsafe fn assemble_move(&self, source: Ptr<InstructionOperand>, destination: Ptr<InstructionOperand>) {
        ((*self.p().cast::<Ptr<GapResolverAssemblerVtable>>()).assemble_move)(
            self.p().raw(),
            source.raw(),
            destination.raw(),
        )
    }

    /// Assemble swap.
    #[inline(always)]
    pub unsafe fn assemble_swap(&self, source: Ptr<InstructionOperand>, destination: Ptr<InstructionOperand>) {
        ((*self.p().cast::<Ptr<GapResolverAssemblerVtable>>()).assemble_swap)(
            self.p().raw(),
            source.raw(),
            destination.raw(),
        )
    }

    /// Helper functions to resolve cyclic dependencies.
    /// - {Push} pushes {src} and returns an operand that encodes the new stack
    /// slot.
    /// - {Pop} pops the topmost stack operand and moves it to {dest}.
    /// - {pop_temp_stack_slots} pops all remaining unpopped stack slots.
    /// - {set_pending_move} reserves scratch registers needed to perform the moves
    /// in the cycle.
    /// - {move_to_temp_location} moves an operand to a temporary location, either
    /// a scratch register or a new stack slot, depending on the platform and the
    /// reserved registers.
    /// - {move_temp_location_to} moves the temp location to the destination,
    /// thereby completing the cycle.
    #[inline(always)]
    pub unsafe fn push(&self, src: Ptr<InstructionOperand>) -> AllocatedOperand {
        ((*self.p().cast::<Ptr<GapResolverAssemblerVtable>>()).push)(self.p().raw(), src.raw())
    }

    #[inline(always)]
    pub unsafe fn pop_temp_stack_slots(&self) {
        ((*self.p().cast::<Ptr<GapResolverAssemblerVtable>>()).pop_temp_stack_slots)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn move_to_temp_location(&self, src: Ptr<InstructionOperand>, rep: MachineRepresentation) {
        ((*self.p().cast::<Ptr<GapResolverAssemblerVtable>>()).move_to_temp_location)(
            self.p().raw(),
            src.raw(),
            rep as u8,
        )
    }

    #[inline(always)]
    pub unsafe fn move_temp_location_to(&self, dst: Ptr<InstructionOperand>, rep: MachineRepresentation) {
        ((*self.p().cast::<Ptr<GapResolverAssemblerVtable>>()).move_temp_location_to)(
            self.p().raw(),
            dst.raw(),
            rep as u8,
        )
    }

    #[inline(always)]
    pub unsafe fn set_pending_move(&self, move_: Ptr<MoveOperands>) {
        ((*self.p().cast::<Ptr<GapResolverAssemblerVtable>>()).set_pending_move)(self.p().raw(), move_.raw())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapResolverAssemblerVtable {
    pub destroy: unsafe fn(*mut GapResolverAssembler),
    pub delete: unsafe fn(*mut GapResolverAssembler),
    pub assemble_move: unsafe fn(*mut GapResolverAssembler, *mut InstructionOperand, *mut InstructionOperand),
    pub assemble_swap: unsafe fn(*mut GapResolverAssembler, *mut InstructionOperand, *mut InstructionOperand),
    pub push: unsafe fn(*mut GapResolverAssembler, *mut InstructionOperand) -> AllocatedOperand,
    pub pop: unsafe fn(*mut GapResolverAssembler, *mut InstructionOperand, u8),
    pub pop_temp_stack_slots: unsafe fn(*mut GapResolverAssembler),
    pub move_to_temp_location: unsafe fn(*mut GapResolverAssembler, *mut InstructionOperand, u8),
    pub move_temp_location_to: unsafe fn(*mut GapResolverAssembler, *mut InstructionOperand, u8),
    pub set_pending_move: unsafe fn(*mut GapResolverAssembler, *mut MoveOperands),
}

impl GapResolverAssembler {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(GAP_RESOLVER_ASSEMBLER_VTABLE)), temp_slots: 0 } }
}

pub static GAP_RESOLVER_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<GapResolverAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GapResolverAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            assemble_move: |p0, p1, p2| rt::pure_virtual(),
            assemble_swap: |p0, p1, p2| rt::pure_virtual(),
            push: |p0, p1| rt::pure_virtual(),
            pop: |p0, p1, p2| rt::pure_virtual(),
            pop_temp_stack_slots: |p0| rt::pure_virtual(),
            move_to_temp_location: |p0, p1, p2| rt::pure_virtual(),
            move_temp_location_to: |p0, p1, p2| rt::pure_virtual(),
            set_pending_move: |p0, p1| rt::pure_virtual(),
        },
    },));

impl GapResolver {
    #[inline]
    pub unsafe fn new(assembler: Ptr<GapResolverAssembler>) -> Self { Self { assembler } }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MoveOperandKind {
    Constant,
    GpReg,
    FpReg,
    Stack,
}

pub unsafe fn get_kind(move_: Ptr<InstructionOperand>) -> MoveOperandKind {
    if move_.is_constant() {
        return MoveOperandKind::Constant;
    }
    let loc_op = LocationOperand::cast_instruction_operand(move_);
    if !matches!(loc_op.location_kind(), LocationKind::REGISTER) {
        return MoveOperandKind::Stack;
    }
    if is_floating_point(loc_op.representation()) { MoveOperandKind::FpReg } else { MoveOperandKind::GpReg }
}

/// Returns the wider in-register GP representation (matching is32_bit_operand in
/// 64-bit backends' use32_bit_move helpers).
pub unsafe fn wider_gp_representation(
    src: Ptr<InstructionOperand>,
    dst: Ptr<InstructionOperand>,
) -> MachineRepresentation {
    let src_rep = LocationOperand::cast_instruction_operand(src).representation();
    if is32_bit_operand(src) {
        return LocationOperand::cast_instruction_operand(dst).representation();
    }
    src_rep
}

impl GapResolver {
    pub unsafe fn resolve(&self, moves: Ptr<ParallelMove>) {
        let source_kinds = EnumSet::<MoveOperandKind, u8>::new();
        let destination_kinds = EnumSet::<MoveOperandKind, u8>::new();
        // Remove redundant moves, collect source kinds and destination kinds to
        // detect simple non-overlapping moves, and collect FP move representations if
        // aliasing is non-simple.
        let mut nmoves = moves.size();
        let mut i: usize = 0;
        while i < nmoves {
            let move_ = *moves.index_mut(i);
            if move_.is_redundant() {
                nmoves -= 1;
                if i < nmoves {
                    *moves.index_mut(i).m() = *moves.index_mut(nmoves);
                }
                continue;
            }
            i += 1;
            source_kinds.add(get_kind(move_.source_mut()));
            destination_kinds.add(get_kind(move_.destination_mut()));
        }
        if nmoves != moves.size() {
            moves.resize_usize(nmoves);
        }
        if source_kinds.bitand(destination_kinds).empty() || moves.size() < 2 {
            // Fast path for non-conflicting parallel moves.
            for move_ in rt::values(moves.begin_mut(), moves.end_mut()) {
                self.assembler.assemble_move(move_.source_mut(), move_.destination_mut());
            }
            return;
        }
        let mut i: usize = 0;
        while i < moves.size() {
            let move_ = *moves.index_mut(i);
            if !move_.is_eliminated() {
                self.perform_move(moves, move_);
            }
            i += 1;
        }
        self.assembler.pop_temp_stack_slots();
        rt::dcheck!(self.assembler.temp_slots == 0);
    }
}

/// Check if a 2-move cycle is a swap. This is not always the case, for instance:
///
/// [fp_stack:-3|s128] = [xmm5|R|s128]
/// [xmm5|R|s128] = [fp_stack:-4|s128]
///
/// The two stack operands conflict but start at a different stack offset, so a
/// swap would be incorrect.
/// In general, swapping is allowed if:
/// - The conflicting operands have the same representation and are the same
///   register, or are stack slots with the same index, and
/// - The two swapped locations have the same representation (otherwise swapping
///   a wider register with a narrower stack slot would access past the slot).
pub unsafe fn is_swap(move1: Ptr<MoveOperands>, move2: Ptr<MoveOperands>) -> bool {
    (*move1.source_mut()).eq(move2.destination_mut())
        && (*move2.source_mut()).eq(move1.destination_mut())
        && LocationOperand::cast_instruction_operand(move1.source_mut()).representation()
            == LocationOperand::cast_instruction_operand(move1.destination_mut()).representation()
}

impl GapResolver {
    /// Take a vector of moves where each move blocks the next one, and the last
    /// one blocks the first one, and resolve it using a temporary location.
    pub unsafe fn perform_cycle(&self, cycle: Ptr<vector<Ptr<MoveOperands>, allocator<Ptr<MoveOperands>>>>) {
        // DCHECK(!cycle.empty());
        let move1 = *cycle.back();
        if cycle.size() == 2 && is_swap(*cycle.front(), *cycle.back()) {
            // Call {assemble_swap} which can generate better code than the generic
            // algorithm below in some cases.
            let move2 = *cycle.front();
            let mut source = move1.source_mut();
            let mut destination = move1.destination_mut();
            // Ensure source is a register or both are stack slots, to limit swap
            // cases.
            if source.is_any_stack_slot() {
                swap_mut(source.p(), destination.p());
            }
            self.assembler.assemble_swap(source, destination);
            move1.eliminate();
            move2.eliminate();
            return;
        }
        // Generic move-cycle algorithm. The cycle of size n is ordered such that the
        // move at index i % n blocks the move at index (i + 1) % n.
        // - Move the source of the last move to a platform-specific temporary
        // location.
        // - Assemble the remaining moves from left to right. The first move was
        // unblocked by the temporary location, and each move unblocks the next one.
        // - Move the temporary location to the last move's destination, thereby
        // completing the cycle.
        // To ensure that the temporary location does not conflict with any scratch
        // register used during the move cycle, the platform implements
        // {set_pending_move}, which marks the registers needed for the given moves.
        // {move_to_temp_location} will then choose the location accordingly.
        let src_rep = LocationOperand::cast_instruction_operand(move1.source_mut()).representation();
        // Splitting {source -> destination} into {source -> temp[rep]} followed by
        // {temp[rep] -> destination} must preserve all live bits of {source} in
        // {temp} and match the width behavior of a direct {source -> destination}
        // move:
        // - For FP/SIMD, {source} never holds valid bits wider than {src_rep} (and
        //   {Push} sizes stack temporaries from {src_rep}), so {rep = src_rep}
        //   preserves all bits in {temp}, makes {temp[src_rep] -> destination} match
        //   a direct move, and keeps {Push} and {Pop} balanced.
        // - For GP on 64-bit targets, virtual register renaming allows a 32-bit
        //   source to hold a zero-extended 64-bit value when {dst_rep} is 64-bit (so
        //   {source -> temp[rep]} needs a 64-bit {rep}), while same-as-input
        //   instructions such as x64 64-bit shifts with a 32-bit output require a
        //   64-bit source to keep its upper bits into a 32-bit destination (so
        //   {temp[rep] -> destination} also needs a 64-bit {rep}). Choosing the wider
        //   GP representation satisfies both legs and matches {use32_bit_move(source,
        //   destination)}.
        let rep: MachineRepresentation = if is_floating_point(src_rep) {
            src_rep
        } else {
            wider_gp_representation(move1.source_mut(), move1.destination_mut())
        };
        rt::dcheck!(element_size_in_pointers(src_rep) == element_size_in_pointers(rep));
        let mut i: usize = 0;
        while i < cycle.size().wrapping_sub(1) {
            self.assembler.set_pending_move(*cycle.index(i));
            i += 1;
        }
        self.assembler.move_to_temp_location(move1.source_mut(), rep);
        let mut destination = *move1.destination_mut();
        move1.eliminate();
        let mut i: usize = 0;
        while i < cycle.size().wrapping_sub(1) {
            self.assembler.assemble_move((*cycle.index(i)).source_mut(), (*cycle.index(i)).destination_mut());
            (*cycle.index(i)).eliminate();
            i += 1;
        }
        self.assembler.move_temp_location_to(destination.p(), rep);
        // We do not need to update the sources of the remaining moves in the parallel
        // move. If any of the remaining moves had the same source as one of the moves
        // in the cycle, it would block the cycle and would have already been
        // assembled by {perform_move_helper}.
    }

    /// Performs the given move, possibly performing other moves to unblock the
    /// destination operand.
    pub unsafe fn perform_move(&self, moves: Ptr<ParallelMove>, move_: Ptr<MoveOperands>) {
        // Try to perform the move and its dependencies with {perform_move_helper}.
        // This helper function will be able to solve most cases, including cycles.
        // But for some rare cases, it will bail out and return one of the
        // problematic moves. In this case, push the source to the stack to
        // break the cycles that it belongs to, and try again.
        rt::scoped!(
            vector<Ptr<MoveOperands>, allocator<Ptr<MoveOperands>>>,
            cycle = vector::<Ptr<MoveOperands>, allocator<Ptr<MoveOperands>>>::new()
        );
        loop {
            let blocking_move = self.perform_move_helper(moves, move_, cycle.p());
            if blocking_move.is_null() {
                break;
            }
            // Push an arbitrary operand of the cycle to break it.
            let scratch = self.assembler.push(blocking_move.source_mut());
            let source = *blocking_move.source_mut();
            for m in rt::values(moves.begin_mut(), moves.end_mut()) {
                if (*m.source_mut()).eq(source.p()) {
                    m.set_source(scratch.base.base);
                }
            }
            cycle.clear();
        }
    }

    /// Perform the move and its dependencies. Also performs simple cyclic
    /// dependencies. For more complex cases the method may bail out:
    /// in this case, it returns one of the problematic moves. The caller
    /// ({perform_move}) will use a temporary stack slot to unblock the dependencies
    /// and try again.
    pub unsafe fn perform_move_helper(
        &self,
        moves: Ptr<ParallelMove>,
        move_: Ptr<MoveOperands>,
        cycle: Ptr<vector<Ptr<MoveOperands>, allocator<Ptr<MoveOperands>>>>,
    ) -> Ptr<MoveOperands> {
        // We interpret moves as nodes in a graph. x is a successor of y (x blocks y)
        // if x.source() conflicts with y.destination(). We recursively assemble the
        // moves in this graph in post-order using a DFS traversal, such that all
        // blocking moves are assembled first.
        // We also mark moves in the current DFS branch as pending. If a move is
        // blocked by a pending move, this is a cycle. In this case we just
        // reconstruct the cycle on the way back, and assemble it using {perform_cycle}
        // when we reach the first move.
        // This algorithm can only process one cycle at a time. If another cycle is
        // found while the first one is still being processed, we bail out.
        // The caller breaks the cycle using a temporary stack slot, and we try
        // again.

        rt::dcheck!(!move_.is_pending());
        rt::dcheck!(!move_.is_redundant());
        // Clear this move's destination to indicate a pending move.  The actual
        // destination is saved on the side.
        let mut source = *move_.source_mut();
        rt::dcheck!(!source.is_invalid()); // Or else it will look eliminated.
        let mut destination = *move_.destination_mut();
        move_.set_pending();
        let mut blocking_move: Ptr<MoveOperands> = Ptr::null();
        let mut i: usize = 0;
        'outer: while i < moves.size() {
            'next: {
                let other = *moves.index_mut(i);
                if other.is_eliminated() {
                    break 'next;
                }
                if other == move_ {
                    break 'next;
                }
                if other.source_mut().interferes_with(destination.p()) {
                    if other.is_pending() {
                        // The conflicting move is pending, we found a cycle. Build the list of
                        // moves that belong to the cycle on the way back.
                        // If this move already belongs to a cycle, bail out.
                        if !cycle.empty() {
                            blocking_move = *cycle.front_mut();
                            break 'outer;
                        }
                        // Initialize the cycle with {other} and reconstruct the rest of the
                        // cycle on the way back.
                        cycle.push_back_copy(other);
                    } else {
                        rt::scoped!(
                            vector<Ptr<MoveOperands>, allocator<Ptr<MoveOperands>>>,
                            cycle_rec = vector::<Ptr<MoveOperands>, allocator<Ptr<MoveOperands>>>::new()
                        );
                        blocking_move = self.perform_move_helper(moves, other, cycle_rec.p());
                        if !blocking_move.is_null() {
                            break 'outer;
                        }
                        if !cycle.empty() && !cycle_rec.empty() {
                            blocking_move = *cycle_rec.front_mut();
                            break 'outer;
                        }
                        if cycle.empty() && !cycle_rec.empty() {
                            cycle.assign_move(cycle_rec.p());
                        }
                    }
                }
            }
            i += 1;
        }
        // We finished processing all the blocking moves and don't need this one
        // marked as pending anymore, restore its destination.
        move_.set_destination(destination);
        if !blocking_move.is_null() {
            return blocking_move;
        }
        if !cycle.empty() {
            if *cycle.front_mut() == move_ {
                // We returned to the topmost move in the cycle and assembled all the
                // other dependencies. Assemble the cycle.
                self.perform_cycle(cycle);
                cycle.clear();
            } else {
                cycle.push_back_copy(move_);
            }
        } else {
            self.assembler.assemble_move(source.p(), destination.p());
            move_.eliminate();
        }
        Ptr::null()
    }
}

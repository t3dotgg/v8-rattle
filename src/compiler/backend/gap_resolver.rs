// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/gap-resolver.cc, src/compiler/backend/gap-resolver.h

use crate::lib::utility::swap_ref;
use crate::lib::vector::VectorMoveOperands;
use crate::src::base::enum_set::EnumSet;
use crate::src::codegen::machine_type::{MachineRepresentation, is_floating_point};
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, InstructionOperand, LocationKind, LocationOperand, MoveOperands, ParallelMove, is32_bit_operand,
};
use crate::src::zone::zone_containers::ZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapResolver {
    /// Assembler used to emit moves and save registers.
    pub assembler: *mut GapResolverAssembler,
}

/// Interface used by the gap resolver to emit moves and swaps.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapResolverAssembler {
    pub vptr: *const rt::Table,
    pub temp_slots: i32,
}

impl GapResolverAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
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
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const GAP_RESOLVER_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table, temp_slots: 0 }
    }
}

pub static GAP_RESOLVER_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<GapResolverAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GapResolverAssemblerVtable {
            destroy: GapResolverAssembler::destroy,
            delete: |p0| unsafe {
                GapResolverAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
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
    pub unsafe fn new(assembler: *mut GapResolverAssembler) -> Self { Self { assembler } }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MoveOperandKind {
    Constant,
    GpReg,
    FpReg,
    Stack,
}

pub unsafe fn get_kind(move_: *const InstructionOperand) -> MoveOperandKind {
    if (*move_).is_constant() {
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
    src: *const InstructionOperand,
    dst: *const InstructionOperand,
) -> MachineRepresentation {
    let src_rep = LocationOperand::cast_instruction_operand(src).representation();
    if is32_bit_operand(src) {
        return LocationOperand::cast_instruction_operand(dst).representation();
    }
    src_rep
}

impl GapResolver {
    pub unsafe fn resolve(this: *mut Self, moves: *mut ParallelMove) {
        let mut source_kinds = EnumSet::<MoveOperandKind, u8>::new_move_operand_kind();
        let mut destination_kinds = EnumSet::<MoveOperandKind, u8>::new_move_operand_kind();
        // Remove redundant moves, collect source kinds and destination kinds to
        // detect simple non-overlapping moves, and collect FP move representations if
        // aliasing is non-simple.
        let mut nmoves = ZoneVector::<*mut MoveOperands>::size(moves as *const ZoneVector<*mut MoveOperands>);
        let mut i: usize = 0;
        while i < nmoves {
            let move_ = *ZoneVector::<*mut MoveOperands>::index(moves as *mut ZoneVector<*mut MoveOperands>, i);
            if MoveOperands::is_redundant(move_) {
                nmoves -= 1;
                if i < nmoves {
                    *ZoneVector::<*mut MoveOperands>::index(moves as *mut ZoneVector<*mut MoveOperands>, i) =
                        *ZoneVector::<*mut MoveOperands>::index(moves as *mut ZoneVector<*mut MoveOperands>, nmoves);
                }
                continue;
            }
            i += 1;
            EnumSet::<MoveOperandKind, u8>::add_move_operand_kind(
                &raw mut source_kinds,
                get_kind(MoveOperands::source_mut(move_)),
            );
            EnumSet::<MoveOperandKind, u8>::add_move_operand_kind(
                &raw mut destination_kinds,
                get_kind(MoveOperands::destination_mut(move_)),
            );
        }
        if nmoves != ZoneVector::<*mut MoveOperands>::size(moves as *const ZoneVector<*mut MoveOperands>) {
            ZoneVector::<*mut MoveOperands>::resize(moves as *mut ZoneVector<*mut MoveOperands>, nmoves);
        }
        if source_kinds.bitand(destination_kinds).empty_move_operand_kind()
            || ZoneVector::<*mut MoveOperands>::size(moves as *const ZoneVector<*mut MoveOperands>) < 2
        {
            // Fast path for non-conflicting parallel moves.
            for move_ in rt::values(
                ZoneVector::<*mut MoveOperands>::begin(moves as *mut ZoneVector<*mut MoveOperands>),
                ZoneVector::<*mut MoveOperands>::end(moves as *mut ZoneVector<*mut MoveOperands>),
            ) {
                ((**((*this).assembler as *const *const GapResolverAssemblerVtable)).assemble_move)(
                    (*this).assembler,
                    MoveOperands::source_mut(move_),
                    MoveOperands::destination_mut(move_),
                );
            }
            return;
        }
        let mut i: usize = 0;
        while i < ZoneVector::<*mut MoveOperands>::size(moves as *const ZoneVector<*mut MoveOperands>) {
            let move_ = *ZoneVector::<*mut MoveOperands>::index(moves as *mut ZoneVector<*mut MoveOperands>, i);
            if !MoveOperands::is_eliminated(move_) {
                Self::perform_move(this, moves, move_);
            }
            i += 1;
        }
        ((**((*this).assembler as *const *const GapResolverAssemblerVtable)).pop_temp_stack_slots)((*this).assembler);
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
pub unsafe fn is_swap(move1: *mut MoveOperands, move2: *mut MoveOperands) -> bool {
    InstructionOperand::eq(MoveOperands::source_mut(move1), MoveOperands::destination_mut(move2))
        && InstructionOperand::eq(MoveOperands::source_mut(move2), MoveOperands::destination_mut(move1))
        && LocationOperand::cast_instruction_operand(MoveOperands::source_mut(move1)).representation()
            == LocationOperand::cast_instruction_operand(MoveOperands::destination_mut(move1)).representation()
}

impl GapResolver {
    /// Take a vector of moves where each move blocks the next one, and the last
    /// one blocks the first one, and resolve it using a temporary location.
    pub unsafe fn perform_cycle(this: *mut Self, cycle: *const VectorMoveOperands) {
        let move1 = *VectorMoveOperands::back_const(cycle);
        if VectorMoveOperands::size(cycle) == 2
            && is_swap(*VectorMoveOperands::front_const(cycle), *VectorMoveOperands::back_const(cycle))
        {
            // Call {assemble_swap} which can generate better code than the generic
            // algorithm below in some cases.
            let move2 = *VectorMoveOperands::front_const(cycle);
            let mut source = MoveOperands::source_mut(move1);
            let mut destination = MoveOperands::destination_mut(move1);
            // Ensure source is a register or both are stack slots, to limit swap
            // cases.
            if InstructionOperand::is_any_stack_slot(source) {
                swap_ref::<*mut InstructionOperand>(&raw mut source, &raw mut destination);
            }
            ((**((*this).assembler as *const *const GapResolverAssemblerVtable)).assemble_swap)(
                (*this).assembler,
                source,
                destination,
            );
            MoveOperands::eliminate(move1);
            MoveOperands::eliminate(move2);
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
        let src_rep = LocationOperand::cast_instruction_operand(MoveOperands::source_mut(move1)).representation();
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
            wider_gp_representation(MoveOperands::source_mut(move1), MoveOperands::destination_mut(move1))
        };
        let mut i: usize = 0;
        while i < VectorMoveOperands::size(cycle).wrapping_sub(1) {
            ((**((*this).assembler as *const *const GapResolverAssemblerVtable)).set_pending_move)(
                (*this).assembler,
                *VectorMoveOperands::index_const(cycle, i),
            );
            i += 1;
        }
        ((**((*this).assembler as *const *const GapResolverAssemblerVtable)).move_to_temp_location)(
            (*this).assembler,
            MoveOperands::source_mut(move1),
            rep as u8,
        );
        let mut destination = *MoveOperands::destination_mut(move1);
        MoveOperands::eliminate(move1);
        let mut i: usize = 0;
        while i < VectorMoveOperands::size(cycle).wrapping_sub(1) {
            ((**((*this).assembler as *const *const GapResolverAssemblerVtable)).assemble_move)(
                (*this).assembler,
                MoveOperands::source_mut(*VectorMoveOperands::index_const(cycle, i)),
                MoveOperands::destination_mut(*VectorMoveOperands::index_const(cycle, i)),
            );
            MoveOperands::eliminate(*VectorMoveOperands::index_const(cycle, i));
            i += 1;
        }
        ((**((*this).assembler as *const *const GapResolverAssemblerVtable)).move_temp_location_to)(
            (*this).assembler,
            &raw mut destination,
            rep as u8,
        );
        // We do not need to update the sources of the remaining moves in the parallel
        // move. If any of the remaining moves had the same source as one of the moves
        // in the cycle, it would block the cycle and would have already been
        // assembled by {perform_move_helper}.
    }

    /// Performs the given move, possibly performing other moves to unblock the
    /// destination operand.
    pub unsafe fn perform_move(this: *mut Self, moves: *mut ParallelMove, move_: *mut MoveOperands) {
        // Try to perform the move and its dependencies with {perform_move_helper}.
        // This helper function will be able to solve most cases, including cycles.
        // But for some rare cases, it will bail out and return one of the
        // problematic moves. In this case, push the source to the stack to
        // break the cycles that it belongs to, and try again.
        rt::scoped!(VectorMoveOperands, cycle = VectorMoveOperands::new());
        loop {
            let blocking_move = Self::perform_move_helper(this, moves, move_, &raw mut cycle);
            if blocking_move.is_null() {
                break;
            }
            // Push an arbitrary operand of the cycle to break it.
            let scratch: AllocatedOperand = ((**((*this).assembler as *const *const GapResolverAssemblerVtable)).push)(
                (*this).assembler,
                MoveOperands::source_mut(blocking_move),
            );
            let source = *MoveOperands::source_mut(blocking_move);
            for m in rt::values(
                ZoneVector::<*mut MoveOperands>::begin(moves as *mut ZoneVector<*mut MoveOperands>),
                ZoneVector::<*mut MoveOperands>::end(moves as *mut ZoneVector<*mut MoveOperands>),
            ) {
                if InstructionOperand::eq(MoveOperands::source_mut(m), &raw const source) {
                    MoveOperands::set_source(m, scratch.base.base);
                }
            }
            VectorMoveOperands::clear(&raw mut cycle);
        }
    }

    /// Perform the move and its dependencies. Also performs simple cyclic
    /// dependencies. For more complex cases the method may bail out:
    /// in this case, it returns one of the problematic moves. The caller
    /// ({perform_move}) will use a temporary stack slot to unblock the dependencies
    /// and try again.
    pub unsafe fn perform_move_helper(
        this: *mut Self,
        moves: *mut ParallelMove,
        move_: *mut MoveOperands,
        cycle: *mut VectorMoveOperands,
    ) -> *mut MoveOperands {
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

        // Clear this move's destination to indicate a pending move.  The actual
        // destination is saved on the side.
        let mut source = *MoveOperands::source_mut(move_);
        let mut destination = *MoveOperands::destination_mut(move_);
        MoveOperands::set_pending(move_);
        let mut blocking_move: *mut MoveOperands = std::ptr::null_mut::<MoveOperands>();
        let mut i: usize = 0;
        'outer: while i < ZoneVector::<*mut MoveOperands>::size(moves as *const ZoneVector<*mut MoveOperands>) {
            'next: {
                let other = *ZoneVector::<*mut MoveOperands>::index(moves as *mut ZoneVector<*mut MoveOperands>, i);
                if MoveOperands::is_eliminated(other) {
                    break 'next;
                }
                if other == move_ {
                    break 'next;
                }
                if InstructionOperand::interferes_with(MoveOperands::source_mut(other), &raw const destination) {
                    if MoveOperands::is_pending(other) {
                        // The conflicting move is pending, we found a cycle. Build the list of
                        // moves that belong to the cycle on the way back.
                        // If this move already belongs to a cycle, bail out.
                        if !VectorMoveOperands::empty(cycle) {
                            blocking_move = *VectorMoveOperands::front(cycle);
                            break 'outer;
                        }
                        // Initialize the cycle with {other} and reconstruct the rest of the
                        // cycle on the way back.
                        VectorMoveOperands::push_back(cycle, other);
                    } else {
                        rt::scoped!(VectorMoveOperands, cycle_rec = VectorMoveOperands::new());
                        blocking_move = Self::perform_move_helper(this, moves, other, &raw mut cycle_rec);
                        if !blocking_move.is_null() {
                            break 'outer;
                        }
                        if !VectorMoveOperands::empty(cycle) && !VectorMoveOperands::empty(&raw const cycle_rec) {
                            blocking_move = *VectorMoveOperands::front(&raw mut cycle_rec);
                            break 'outer;
                        }
                        if VectorMoveOperands::empty(cycle) && !VectorMoveOperands::empty(&raw const cycle_rec) {
                            VectorMoveOperands::assign_move(cycle, &raw mut cycle_rec);
                        }
                    }
                }
            }
            i += 1;
        }
        // We finished processing all the blocking moves and don't need this one
        // marked as pending anymore, restore its destination.
        MoveOperands::set_destination(move_, destination);
        if !blocking_move.is_null() {
            return blocking_move;
        }
        if !VectorMoveOperands::empty(cycle) {
            if *VectorMoveOperands::front(cycle) == move_ {
                // We returned to the topmost move in the cycle and assembled all the
                // other dependencies. Assemble the cycle.
                Self::perform_cycle(this, cycle);
                VectorMoveOperands::clear(cycle);
            } else {
                VectorMoveOperands::push_back(cycle, move_);
            }
        } else {
            ((**((*this).assembler as *const *const GapResolverAssemblerVtable)).assemble_move)(
                (*this).assembler,
                &raw mut source,
                &raw mut destination,
            );
            MoveOperands::eliminate(move_);
        }
        std::ptr::null_mut::<MoveOperands>()
    }
}

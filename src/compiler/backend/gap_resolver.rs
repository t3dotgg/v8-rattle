// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/gap-resolver.cc, src/compiler/backend/gap-resolver.h

use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::__vector::vector::vector_MoveOperands_ptr;
use crate::src::base::enum_set::EnumSet;
use crate::src::codegen::machine_type::{IsFloatingPoint, MachineRepresentation};
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, InstructionOperand, Is32BitOperand_InstructionOperand_ref, LocationOperand, MoveOperands,
    ParallelMove,
};
use crate::src::zone::zone_containers::ZoneVector;

pub type MoveOperandKind = u8;
pub const kConstant: MoveOperandKind = 0;
pub const kGpReg: MoveOperandKind = 1;
pub const kFpReg: MoveOperandKind = 2;
pub const kStack: MoveOperandKind = 3;

pub unsafe fn GetKind(move_: *const InstructionOperand) -> MoveOperandKind {
    if (*move_).IsConstant() {
        return kConstant;
    }
    let loc_op = LocationOperand::cast_InstructionOperand_ref(move_);
    if loc_op.location_kind() != LocationOperand::REGISTER {
        return kStack;
    }
    if IsFloatingPoint(loc_op.representation()) { kFpReg } else { kGpReg }
}

/// Returns the wider in-register GP representation (matching Is32BitOperand in
/// 64-bit backends' Use32BitMove helpers).
pub unsafe fn WiderGpRepresentation(
    src: *const InstructionOperand,
    dst: *const InstructionOperand,
) -> MachineRepresentation {
    let src_rep = LocationOperand::cast_InstructionOperand_ref(src).representation();
    if Is32BitOperand_InstructionOperand_ref(src) {
        return LocationOperand::cast_InstructionOperand_ref(dst).representation();
    }
    src_rep
}

impl GapResolver {
    pub unsafe fn Resolve(this: *mut Self, moves: *mut ParallelMove) {
        let mut source_kinds = EnumSet::<u8, u8>::base_new_eaa76();
        let mut destination_kinds = EnumSet::<u8, u8>::base_new_eaa76();
        // Remove redundant moves, collect source kinds and destination kinds to
        // detect simple non-overlapping moves, and collect FP move representations if
        // aliasing is non-simple.
        let mut nmoves = ZoneVector::<*mut MoveOperands>::size(moves as *const ZoneVector<*mut MoveOperands>);
        let mut i: usize = 0;
        while i < nmoves {
            let move_ = *ZoneVector::<*mut MoveOperands>::op_index(moves as *mut ZoneVector<*mut MoveOperands>, i);
            if MoveOperands::IsRedundant(move_) {
                nmoves = nmoves.wrapping_sub(1);
                if i < nmoves {
                    *ZoneVector::<*mut MoveOperands>::op_index(moves as *mut ZoneVector<*mut MoveOperands>, i) =
                        *ZoneVector::<*mut MoveOperands>::op_index(moves as *mut ZoneVector<*mut MoveOperands>, nmoves);
                }
                continue;
            }
            i = i.wrapping_add(1);
            EnumSet::<u8, u8>::Add_MoveOperandKind(&raw mut source_kinds, GetKind(MoveOperands::source(move_)));
            EnumSet::<u8, u8>::Add_MoveOperandKind(
                &raw mut destination_kinds,
                GetKind(MoveOperands::destination(move_)),
            );
        }
        if nmoves != ZoneVector::<*mut MoveOperands>::size(moves as *const ZoneVector<*mut MoveOperands>) {
            ZoneVector::<*mut MoveOperands>::internal_resize_usize_c82b9(
                moves as *mut ZoneVector<*mut MoveOperands>,
                nmoves,
            );
        }
        if source_kinds.op_and_EnumSet_MoveOperandKind_u8(destination_kinds).base_empty_const_c795a()
            || ZoneVector::<*mut MoveOperands>::size(moves as *const ZoneVector<*mut MoveOperands>) < 2
        {
            // Fast path for non-conflicting parallel moves.
            for move_ in rt::values(
                ZoneVector::<*mut MoveOperands>::begin(moves as *mut ZoneVector<*mut MoveOperands>),
                ZoneVector::<*mut MoveOperands>::end(moves as *mut ZoneVector<*mut MoveOperands>),
            ) {
                ((**((*this).assembler_ as *const *const GapResolver_Assembler_vtable)).AssembleMove)(
                    (*this).assembler_,
                    MoveOperands::source(move_),
                    MoveOperands::destination(move_),
                );
            }
            return;
        }
        let mut i: usize = 0;
        while i < ZoneVector::<*mut MoveOperands>::size(moves as *const ZoneVector<*mut MoveOperands>) {
            let move_ = *ZoneVector::<*mut MoveOperands>::op_index(moves as *mut ZoneVector<*mut MoveOperands>, i);
            if !MoveOperands::IsEliminated(move_) {
                Self::PerformMove(this, moves, move_);
            }
            i = i.wrapping_add(1);
        }
        ((**((*this).assembler_ as *const *const GapResolver_Assembler_vtable)).PopTempStackSlots)((*this).assembler_);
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
pub unsafe fn IsSwap(move1: *mut MoveOperands, move2: *mut MoveOperands) -> bool {
    InstructionOperand::op_eq(MoveOperands::source(move1), MoveOperands::destination(move2))
        && InstructionOperand::op_eq(MoveOperands::source(move2), MoveOperands::destination(move1))
        && LocationOperand::cast_InstructionOperand_ref(MoveOperands::source(move1)).representation()
            == LocationOperand::cast_InstructionOperand_ref(MoveOperands::destination(move1)).representation()
}

impl GapResolver {
    /// Take a vector of moves where each move blocks the next one, and the last
    /// one blocks the first one, and resolve it using a temporary location.
    pub unsafe fn PerformCycle(this: *mut Self, cycle: *const vector_MoveOperands_ptr) {
        let move1 = *vector_MoveOperands_ptr::back_const(cycle);
        if vector_MoveOperands_ptr::size(cycle) == 2
            && IsSwap(*vector_MoveOperands_ptr::front_const(cycle), *vector_MoveOperands_ptr::back_const(cycle))
        {
            // Call {AssembleSwap} which can generate better code than the generic
            // algorithm below in some cases.
            let move2 = *vector_MoveOperands_ptr::front_const(cycle);
            let mut source = MoveOperands::source(move1);
            let mut destination = MoveOperands::destination(move1);
            // Ensure source is a register or both are stack slots, to limit swap
            // cases.
            if InstructionOperand::IsAnyStackSlot(source) {
                __Cr_swap_T_T_41_4e003::<*mut InstructionOperand>(&raw mut source, &raw mut destination);
            }
            ((**((*this).assembler_ as *const *const GapResolver_Assembler_vtable)).AssembleSwap)(
                (*this).assembler_,
                source,
                destination,
            );
            MoveOperands::Eliminate(move1);
            MoveOperands::Eliminate(move2);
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
        // {SetPendingMove}, which marks the registers needed for the given moves.
        // {MoveToTempLocation} will then choose the location accordingly.
        let src_rep = LocationOperand::cast_InstructionOperand_ref(MoveOperands::source(move1)).representation();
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
        //   GP representation satisfies both legs and matches {Use32BitMove(source,
        //   destination)}.
        let rep: MachineRepresentation = if IsFloatingPoint(src_rep) {
            src_rep
        } else {
            WiderGpRepresentation(MoveOperands::source(move1), MoveOperands::destination(move1))
        };
        let mut i: usize = 0;
        while i < vector_MoveOperands_ptr::size(cycle).wrapping_sub(1) {
            ((**((*this).assembler_ as *const *const GapResolver_Assembler_vtable)).SetPendingMove)(
                (*this).assembler_,
                *vector_MoveOperands_ptr::op_index_const(cycle, i),
            );
            i = i.wrapping_add(1);
        }
        ((**((*this).assembler_ as *const *const GapResolver_Assembler_vtable)).MoveToTempLocation)(
            (*this).assembler_,
            MoveOperands::source(move1),
            rep,
        );
        let mut destination = *MoveOperands::destination(move1);
        MoveOperands::Eliminate(move1);
        let mut i: usize = 0;
        while i < vector_MoveOperands_ptr::size(cycle).wrapping_sub(1) {
            ((**((*this).assembler_ as *const *const GapResolver_Assembler_vtable)).AssembleMove)(
                (*this).assembler_,
                MoveOperands::source(*vector_MoveOperands_ptr::op_index_const(cycle, i)),
                MoveOperands::destination(*vector_MoveOperands_ptr::op_index_const(cycle, i)),
            );
            MoveOperands::Eliminate(*vector_MoveOperands_ptr::op_index_const(cycle, i));
            i = i.wrapping_add(1);
        }
        ((**((*this).assembler_ as *const *const GapResolver_Assembler_vtable)).MoveTempLocationTo)(
            (*this).assembler_,
            &raw mut destination,
            rep,
        );
        // We do not need to update the sources of the remaining moves in the parallel
        // move. If any of the remaining moves had the same source as one of the moves
        // in the cycle, it would block the cycle and would have already been
        // assembled by {PerformMoveHelper}.
    }

    /// Performs the given move, possibly performing other moves to unblock the
    /// destination operand.
    pub unsafe fn PerformMove(this: *mut Self, moves: *mut ParallelMove, move_: *mut MoveOperands) {
        // Try to perform the move and its dependencies with {PerformMoveHelper}.
        // This helper function will be able to solve most cases, including cycles.
        // But for some rare cases, it will bail out and return one of the
        // problematic moves. In this case, push the source to the stack to
        // break the cycles that it belongs to, and try again.
        let mut cycle = vector_MoveOperands_ptr::new();
        let _cycle = rt::guard(&raw mut cycle);
        loop {
            let blocking_move = Self::PerformMoveHelper(this, moves, move_, &raw mut cycle);
            if blocking_move.is_null() {
                break;
            }
            // Push an arbitrary operand of the cycle to break it.
            let scratch: AllocatedOperand = ((**((*this).assembler_ as *const *const GapResolver_Assembler_vtable))
                .Push)(
                (*this).assembler_, MoveOperands::source(blocking_move)
            );
            let source = *MoveOperands::source(blocking_move);
            for m in rt::values(
                ZoneVector::<*mut MoveOperands>::begin(moves as *mut ZoneVector<*mut MoveOperands>),
                ZoneVector::<*mut MoveOperands>::end(moves as *mut ZoneVector<*mut MoveOperands>),
            ) {
                if InstructionOperand::op_eq(MoveOperands::source(m), &raw const source) {
                    MoveOperands::set_source(m, scratch.base.base);
                }
            }
            vector_MoveOperands_ptr::__Cr_clear_b473f(&raw mut cycle);
        }
    }

    /// Perform the move and its dependencies. Also performs simple cyclic
    /// dependencies. For more complex cases the method may bail out:
    /// in this case, it returns one of the problematic moves. The caller
    /// ({PerformMove}) will use a temporary stack slot to unblock the dependencies
    /// and try again.
    pub unsafe fn PerformMoveHelper(
        this: *mut Self,
        moves: *mut ParallelMove,
        move_: *mut MoveOperands,
        cycle: *mut vector_MoveOperands_ptr,
    ) -> *mut MoveOperands {
        // We interpret moves as nodes in a graph. x is a successor of y (x blocks y)
        // if x.source() conflicts with y.destination(). We recursively assemble the
        // moves in this graph in post-order using a DFS traversal, such that all
        // blocking moves are assembled first.
        // We also mark moves in the current DFS branch as pending. If a move is
        // blocked by a pending move, this is a cycle. In this case we just
        // reconstruct the cycle on the way back, and assemble it using {PerformCycle}
        // when we reach the first move.
        // This algorithm can only process one cycle at a time. If another cycle is
        // found while the first one is still being processed, we bail out.
        // The caller breaks the cycle using a temporary stack slot, and we try
        // again.

        // Clear this move's destination to indicate a pending move.  The actual
        // destination is saved on the side.
        let mut source = *MoveOperands::source(move_);
        let mut destination = *MoveOperands::destination(move_);
        MoveOperands::SetPending(move_);
        let mut blocking_move: *mut MoveOperands = std::ptr::null_mut::<MoveOperands>();
        let mut i: usize = 0;
        'outer: while i < ZoneVector::<*mut MoveOperands>::size(moves as *const ZoneVector<*mut MoveOperands>) {
            'next: {
                let other = *ZoneVector::<*mut MoveOperands>::op_index(moves as *mut ZoneVector<*mut MoveOperands>, i);
                if MoveOperands::IsEliminated(other) {
                    break 'next;
                }
                if other == move_ {
                    break 'next;
                }
                if InstructionOperand::InterferesWith(MoveOperands::source(other), &raw const destination) {
                    if MoveOperands::IsPending(other) {
                        // The conflicting move is pending, we found a cycle. Build the list of
                        // moves that belong to the cycle on the way back.
                        // If this move already belongs to a cycle, bail out.
                        if !vector_MoveOperands_ptr::empty(cycle) {
                            blocking_move = *vector_MoveOperands_ptr::front(cycle);
                            break 'outer;
                        }
                        // Initialize the cycle with {other} and reconstruct the rest of the
                        // cycle on the way back.
                        vector_MoveOperands_ptr::__Cr_push_back_T_7444b(cycle, other);
                    } else {
                        let mut cycle_rec = vector_MoveOperands_ptr::new();
                        let _cycle_rec = rt::guard(&raw mut cycle_rec);
                        blocking_move = Self::PerformMoveHelper(this, moves, other, &raw mut cycle_rec);
                        if !blocking_move.is_null() {
                            break 'outer;
                        }
                        if !vector_MoveOperands_ptr::empty(cycle)
                            && !vector_MoveOperands_ptr::empty(&raw const cycle_rec)
                        {
                            blocking_move = *vector_MoveOperands_ptr::front(&raw mut cycle_rec);
                            break 'outer;
                        }
                        if vector_MoveOperands_ptr::empty(cycle)
                            && !vector_MoveOperands_ptr::empty(&raw const cycle_rec)
                        {
                            vector_MoveOperands_ptr::__Cr_op_assign_T_3184f(cycle, &raw mut cycle_rec);
                        }
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        // We finished processing all the blocking moves and don't need this one
        // marked as pending anymore, restore its destination.
        MoveOperands::set_destination(move_, destination);
        if !blocking_move.is_null() {
            return blocking_move;
        }
        if !vector_MoveOperands_ptr::empty(cycle) {
            if *vector_MoveOperands_ptr::front(cycle) == move_ {
                // We returned to the topmost move in the cycle and assembled all the
                // other dependencies. Assemble the cycle.
                Self::PerformCycle(this, cycle);
                vector_MoveOperands_ptr::__Cr_clear_b473f(cycle);
            } else {
                vector_MoveOperands_ptr::__Cr_push_back_T_7444b(cycle, move_);
            }
        } else {
            ((**((*this).assembler_ as *const *const GapResolver_Assembler_vtable)).AssembleMove)(
                (*this).assembler_,
                &raw mut source,
                &raw mut destination,
            );
            MoveOperands::Eliminate(move_);
        }
        std::ptr::null_mut::<MoveOperands>()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapResolver {
    /// Assembler used to emit moves and save registers.
    pub assembler_: *mut GapResolver_Assembler,
}

/// Interface used by the gap resolver to emit moves and swaps.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapResolver_Assembler_vtable {
    pub destroy: unsafe fn(*mut GapResolver_Assembler),
    pub delete: unsafe fn(*mut GapResolver_Assembler),
    pub AssembleMove: unsafe fn(*mut GapResolver_Assembler, *mut InstructionOperand, *mut InstructionOperand),
    pub AssembleSwap: unsafe fn(*mut GapResolver_Assembler, *mut InstructionOperand, *mut InstructionOperand),
    pub Push: unsafe fn(*mut GapResolver_Assembler, *mut InstructionOperand) -> AllocatedOperand,
    pub Pop: unsafe fn(*mut GapResolver_Assembler, *mut InstructionOperand, MachineRepresentation),
    pub PopTempStackSlots: unsafe fn(*mut GapResolver_Assembler),
    pub MoveToTempLocation: unsafe fn(*mut GapResolver_Assembler, *mut InstructionOperand, MachineRepresentation),
    pub MoveTempLocationTo: unsafe fn(*mut GapResolver_Assembler, *mut InstructionOperand, MachineRepresentation),
    pub SetPendingMove: unsafe fn(*mut GapResolver_Assembler, *mut MoveOperands),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapResolver_Assembler {
    pub vptr: *const rt::Table,
    pub temp_slots_: i32,
}

pub static GapResolver_Assembler_VTABLE: rt::Const<(rt::VTable<GapResolver_Assembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GapResolver_Assembler_vtable {
            destroy: GapResolver_Assembler::dtor,
            delete: |p0| unsafe {
                GapResolver_Assembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            AssembleMove: |p0, p1, p2| rt::pure_virtual(),
            AssembleSwap: |p0, p1, p2| rt::pure_virtual(),
            Push: |p0, p1| rt::pure_virtual(),
            Pop: |p0, p1, p2| rt::pure_virtual(),
            PopTempStackSlots: |p0| rt::pure_virtual(),
            MoveToTempLocation: |p0, p1, p2| rt::pure_virtual(),
            MoveTempLocationTo: |p0, p1, p2| rt::pure_virtual(),
            SetPendingMove: |p0, p1| rt::pure_virtual(),
        },
    },));

impl GapResolver_Assembler {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const GapResolver_Assembler_VTABLE.0.0.slots as *const rt::Table, temp_slots_: 0 }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl GapResolver {
    #[inline]
    pub unsafe fn new(assembler: *mut GapResolver_Assembler) -> Self { Self { assembler_: assembler } }
}

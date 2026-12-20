// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/spill-placer.cc, src/compiler/backend/spill-placer.h

use crate::src::base::bits_iterator::{BitsIterator_usize, IterateBits_usize};
use crate::src::compiler::backend::instruction::{Instruction, InstructionBlock, InstructionSequence, RpoNumber};
use crate::src::compiler::backend::register_allocator::{
    DoubleEndedSplitVector, LifetimePosition, LiveRange, RegisterAllocationData, TopLevelLiveRange, UseInterval,
    UsePosition, use_position_type,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

impl SpillPlacer {
    pub unsafe fn ctor(this: *mut Self, data: *mut RegisterAllocationData, zone: *mut Zone) {
        (*this).data_ = data;
        (*this).zone_ = zone;
        (*this).entries_ = std::ptr::null_mut::<SpillPlacer_Entry>();
        (*this).vreg_numbers_ = std::ptr::null_mut::<i32>();
        (*this).assigned_indices_ = 0;
        (*this).first_block_ = RpoNumber::Invalid();
        (*this).last_block_ = RpoNumber::Invalid();
    }

    pub unsafe fn dtor(this: *mut Self) {
        if (*this).assigned_indices_ > 0 {
            Self::CommitSpills(this);
        }
    }

    /// Adds the given TopLevelLiveRange to the SpillPlacer's state. Will
    /// eventually commit spill moves for that range. However, those steps may
    /// happen during a later call to Add or during the destructor.
    pub unsafe fn Add(this: *mut Self, range: *mut TopLevelLiveRange) {
        TopLevelLiveRange::FilterSpillMoves(range, Self::data(this));
        let code = RegisterAllocationData::code((*this).data_);
        let top_start_block = InstructionSequence::GetInstructionBlock(
            code,
            LiveRange::Start(range as *const LiveRange).ToInstructionIndex(),
        );
        let top_start_block_number = InstructionBlock::rpo_number(top_start_block);
        // Check for several cases where spilling at the definition is best.
        // - The value is already moved on-stack somehow so the list of insertion
        //   locations for spilling at the definition is empty.
        // - If the first LiveRange is spilled, then there's no sense in doing
        //   anything other than spilling at the definition.
        // - If the value is defined in a deferred block, then the logic to select
        //   the earliest deferred block as the insertion point would cause
        //   incorrect behavior, so the value must be spilled at the definition.
        if !TopLevelLiveRange::HasSpillMoveInsertionLocations(range)
            || LiveRange::spilled(range as *const LiveRange)
            || InstructionBlock::IsDeferred(top_start_block)
        {
            TopLevelLiveRange::CommitSpillMoves(range, Self::data(this));
            return;
        }
        // Iterate through the range and mark every block that needs the value to be
        // spilled.
        let mut child = range as *const LiveRange;
        while !child.is_null() {
            if LiveRange::spilled(child) {
                // Add every block that contains part of this live range.
                let range_1 = LiveRange::intervals(child);
                for interval in rt::each(
                    DoubleEndedSplitVector::<UseInterval>::begin_const(range_1),
                    DoubleEndedSplitVector::<UseInterval>::end_const(range_1),
                ) {
                    let mut start_block = InstructionBlock::rpo_number(InstructionSequence::GetInstructionBlock(
                        code,
                        (*interval).start().ToInstructionIndex(),
                    ));
                    if start_block.op_eq(top_start_block_number) {
                        // Can't do late spilling if the first spill is within the
                        // definition block.
                        TopLevelLiveRange::CommitSpillMoves(range, Self::data(this));
                        // Verify that we never added any data for this range to the table.
                        return;
                    }
                    let end = (*interval).end();
                    let mut end_instruction = end.ToInstructionIndex();
                    // The end position is exclusive, so an end position exactly on a block
                    // boundary indicates that the range applies only to the prior block.
                    if RegisterAllocationData::IsBlockBoundary(Self::data(this), end) {
                        end_instruction = end_instruction.wrapping_sub(1);
                    }
                    let end_block =
                        InstructionBlock::rpo_number(InstructionSequence::GetInstructionBlock(code, end_instruction));
                    while start_block.op_le(end_block) {
                        Self::SetSpillRequired(
                            this,
                            InstructionSequence::InstructionBlockAt(code, start_block),
                            TopLevelLiveRange::vreg(range),
                            top_start_block_number,
                        );
                        start_block = start_block.Next();
                    }
                }
            } else {
                // Add every block that contains a use which requires the on-stack value.
                let range_2 = LiveRange::positions(child);
                for at_2 in rt::each(range_2.begin(), range_2.end()) {
                    let pos = *at_2 as *const UsePosition;
                    if UsePosition::type_(pos) != use_position_type::kRequiresSlot {
                        continue;
                    }
                    let block =
                        InstructionSequence::GetInstructionBlock(code, UsePosition::pos(pos).ToInstructionIndex());
                    let block_number = InstructionBlock::rpo_number(block);
                    if block_number.op_eq(top_start_block_number) {
                        // Can't do late spilling if the first spill is within the
                        // definition block.
                        TopLevelLiveRange::CommitSpillMoves(range, Self::data(this));
                        // Verify that we never added any data for this range to the table.
                        return;
                    }
                    Self::SetSpillRequired(this, block, TopLevelLiveRange::vreg(range), top_start_block_number);
                }
            }
            child = LiveRange::next(child);
        }
        // If we haven't yet marked anything for this range, then it never needs to
        // spill at all.
        if !Self::IsLatestVreg(this, TopLevelLiveRange::vreg(range)) {
            return;
        }
        Self::SetDefinition(this, top_start_block_number, TopLevelLiveRange::vreg(range));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpillPlacer_Entry {
    /// Storage for the states of up to 64 live ranges.
    pub first_bit_: usize,
    pub second_bit_: usize,
    pub third_bit_: usize,
}

impl SpillPlacer_Entry {
    #[inline]
    pub unsafe fn new() -> Self { Self { first_bit_: 0, second_bit_: 0, third_bit_: 0 } }

    // Functions operating on single values (during setup):

    #[inline]
    pub unsafe fn SetSpillRequiredSingleValue(this: *mut Self, value_index: i32) {
        let bit: usize = 1usize.wrapping_shl(value_index as u32);
        Self::SetSpillRequired(this, bit);
    }

    #[inline]
    pub unsafe fn SetDefinitionSingleValue(this: *mut Self, value_index: i32) {
        let bit: usize = 1usize.wrapping_shl(value_index as u32);
        Self::SetDefinition(this, bit);
    }

    // Functions operating on all values simultaneously, as bitfields:

    #[inline]
    pub unsafe fn SpillRequired(this: *const Self) -> usize { Self::GetValuesInState::<1>(this) }

    #[inline]
    pub unsafe fn SetSpillRequired(this: *mut Self, mask: usize) { Self::UpdateValuesToState_1(this, mask); }

    #[inline]
    pub unsafe fn SpillRequiredInNonDeferredSuccessor(this: *const Self) -> usize { Self::GetValuesInState::<2>(this) }

    #[inline]
    pub unsafe fn SetSpillRequiredInNonDeferredSuccessor(this: *mut Self, mask: usize) {
        Self::UpdateValuesToState_2(this, mask);
    }

    #[inline]
    pub unsafe fn SpillRequiredInDeferredSuccessor(this: *const Self) -> usize { Self::GetValuesInState::<3>(this) }

    #[inline]
    pub unsafe fn SetSpillRequiredInDeferredSuccessor(this: *mut Self, mask: usize) {
        Self::UpdateValuesToState_3(this, mask);
    }

    #[inline]
    pub unsafe fn Definition(this: *const Self) -> usize { Self::GetValuesInState::<4>(this) }

    #[inline]
    pub unsafe fn SetDefinition(this: *mut Self, mask: usize) { Self::UpdateValuesToState_4(this, mask); }

    #[inline]
    pub unsafe fn GetValuesInState<const N: i32>(this: *const Self) -> usize {
        (if (N & 1) != 0 { (*this).first_bit_ } else { !(*this).first_bit_ })
            & if (N & 2) != 0 { (*this).second_bit_ } else { !(*this).second_bit_ }
            & if (N & 4) != 0 { (*this).third_bit_ } else { !(*this).third_bit_ }
    }

    #[inline]
    pub unsafe fn UpdateValuesToState_4(this: *mut Self, mask: usize) {
        (*this).first_bit_ = Self::UpdateBitDataWithMask_0((*this).first_bit_, mask);
        (*this).second_bit_ = Self::UpdateBitDataWithMask_0((*this).second_bit_, mask);
        (*this).third_bit_ = Self::UpdateBitDataWithMask_1((*this).third_bit_, mask);
    }

    #[inline]
    pub unsafe fn UpdateValuesToState_1(this: *mut Self, mask: usize) {
        (*this).first_bit_ = Self::UpdateBitDataWithMask_1((*this).first_bit_, mask);
        (*this).second_bit_ = Self::UpdateBitDataWithMask_0((*this).second_bit_, mask);
        (*this).third_bit_ = Self::UpdateBitDataWithMask_0((*this).third_bit_, mask);
    }

    #[inline]
    pub unsafe fn UpdateValuesToState_3(this: *mut Self, mask: usize) {
        (*this).first_bit_ = Self::UpdateBitDataWithMask_1((*this).first_bit_, mask);
        (*this).second_bit_ = Self::UpdateBitDataWithMask_1((*this).second_bit_, mask);
        (*this).third_bit_ = Self::UpdateBitDataWithMask_0((*this).third_bit_, mask);
    }

    #[inline]
    pub unsafe fn UpdateValuesToState_2(this: *mut Self, mask: usize) {
        (*this).first_bit_ = Self::UpdateBitDataWithMask_0((*this).first_bit_, mask);
        (*this).second_bit_ = Self::UpdateBitDataWithMask_1((*this).second_bit_, mask);
        (*this).third_bit_ = Self::UpdateBitDataWithMask_0((*this).third_bit_, mask);
    }

    #[inline]
    pub unsafe fn UpdateBitDataWithMask_0(data: usize, mask: usize) -> usize { data & !mask }

    #[inline]
    pub unsafe fn UpdateBitDataWithMask_1(data: usize, mask: usize) -> usize { data | mask }
}

impl SpillPlacer {
    /// While initializing data for a range, returns the index within each Entry
    /// where data about that range should be stored. May cause data about previous
    /// ranges to be committed to make room if the table is full.
    pub unsafe fn GetOrCreateIndexForLatestVreg(this: *mut Self, vreg: i32) -> i32 {
        // If this vreg isn't yet the last one in the list, then add it.
        if !Self::IsLatestVreg(this, vreg) {
            if (*this).vreg_numbers_.is_null() {
                // We lazily allocate these arrays because many functions don't have any
                // values that use SpillPlacer.
                (*this).entries_ = Zone::internal_AllocateArray_usize_115_76b27::<SpillPlacer_Entry>(
                    (*this).zone_,
                    ZoneVector::<*mut InstructionBlock>::size(InstructionSequence::instruction_blocks(
                        RegisterAllocationData::code(Self::data(this)),
                    )),
                );
                let mut i: usize = 0;
                while i < ZoneVector::<*mut InstructionBlock>::size(InstructionSequence::instruction_blocks(
                    RegisterAllocationData::code(Self::data(this)),
                )) {
                    rt::new_at((*this).entries_.add(i), SpillPlacer_Entry::new());
                    i += 1;
                }
                (*this).vreg_numbers_ = Zone::internal_AllocateArray_usize_115_76b27::<i32>(
                    (*this).zone_,
                    Self::kValueIndicesPerEntry as usize,
                );
            }
            if (*this).assigned_indices_ == Self::kValueIndicesPerEntry {
                // The table is full; commit the current set of values and clear it.
                Self::CommitSpills(this);
                Self::ClearData(this);
            }
            *(*this).vreg_numbers_.offset((*this).assigned_indices_ as isize) = vreg;
            (*this).assigned_indices_ = (*this).assigned_indices_.wrapping_add(1);
        }
        (*this).assigned_indices_.wrapping_sub(1)
    }

    /// Processes all of the ranges which have been added and inserts spill moves
    /// for them to the instruction sequence.
    pub unsafe fn CommitSpills(this: *mut Self) {
        Self::FirstBackwardPass(this);
        Self::ForwardPass(this);
        Self::SecondBackwardPass(this);
    }

    pub unsafe fn ClearData(this: *mut Self) {
        (*this).assigned_indices_ = 0;
        let mut i: i32 = 0;
        while i < InstructionSequence::InstructionBlockCount(RegisterAllocationData::code(Self::data(this))) {
            rt::new_at((*this).entries_.offset(i as isize), SpillPlacer_Entry::new());
            i += 1;
        }
        (*this).first_block_ = RpoNumber::Invalid();
        (*this).last_block_ = RpoNumber::Invalid();
    }

    /// Updates the iteration bounds first_block_ and last_block_ so that they
    /// include the new value.
    pub unsafe fn ExpandBoundsToInclude(this: *mut Self, block: RpoNumber) {
        if !(*this).first_block_.IsValid() {
            (*this).first_block_ = block;
            (*this).last_block_ = block;
        } else {
            if (*this).first_block_.op_gt(block) {
                (*this).first_block_ = block;
            }
            if (*this).last_block_.op_lt(block) {
                (*this).last_block_ = block;
            }
        }
    }

    pub unsafe fn SetSpillRequired(
        this: *mut Self,
        mut block: *mut InstructionBlock,
        vreg: i32,
        top_start_block: RpoNumber,
    ) {
        // Spilling in loops is bad, so if the block is non-deferred and nested
        // within a loop, and the definition is before that loop, then mark the loop
        // top instead. Of course we must find the outermost such loop.
        if !InstructionBlock::IsDeferred(block) {
            while InstructionBlock::loop_header(block).IsValid()
                && InstructionBlock::loop_header(block).op_gt(top_start_block)
            {
                block = InstructionSequence::InstructionBlockAt(
                    RegisterAllocationData::code(Self::data(this)),
                    InstructionBlock::loop_header(block),
                );
            }
        }
        let value_index = Self::GetOrCreateIndexForLatestVreg(this, vreg);
        SpillPlacer_Entry::SetSpillRequiredSingleValue(
            (*this).entries_.add(InstructionBlock::rpo_number(block).ToSize()),
            value_index,
        );
        Self::ExpandBoundsToInclude(this, InstructionBlock::rpo_number(block));
    }

    pub unsafe fn SetDefinition(this: *mut Self, block: RpoNumber, vreg: i32) {
        let value_index = Self::GetOrCreateIndexForLatestVreg(this, vreg);
        SpillPlacer_Entry::SetDefinitionSingleValue((*this).entries_.add(block.ToSize()), value_index);
        Self::ExpandBoundsToInclude(this, block);
    }

    /// The first backward pass is responsible for marking blocks which do not
    /// themselves need the value to be on the stack, but which do have successors
    /// requiring the value to be on the stack.
    pub unsafe fn FirstBackwardPass(this: *mut Self) {
        let code = RegisterAllocationData::code(Self::data(this));
        let mut i = (*this).last_block_.ToInt();
        while i >= (*this).first_block_.ToInt() {
            let block_id = RpoNumber::FromInt(i);
            let block = *ZoneVector::<*mut InstructionBlock>::op_index_const(
                InstructionSequence::instruction_blocks(code),
                i as usize,
            );
            let entry = (*this).entries_.offset(i as isize);
            // State that will be accumulated from successors.
            let mut spill_required_in_non_deferred_successor: usize = 0;
            let mut spill_required_in_deferred_successor: usize = 0;
            let range_1 = InstructionBlock::successors(block);
            for successor_id in
                rt::values(ZoneVector::<RpoNumber>::begin(range_1), ZoneVector::<RpoNumber>::end(range_1))
            {
                // Ignore loop back-edges.
                if successor_id.op_le(block_id) {
                    continue;
                }
                let successor = InstructionSequence::InstructionBlockAt(code, successor_id);
                let successor_entry = (*this).entries_.add(successor_id.ToSize()) as *const SpillPlacer_Entry;
                if InstructionBlock::IsDeferred(successor) {
                    spill_required_in_deferred_successor |= SpillPlacer_Entry::SpillRequired(successor_entry);
                } else {
                    spill_required_in_non_deferred_successor |= SpillPlacer_Entry::SpillRequired(successor_entry);
                }
                spill_required_in_deferred_successor |=
                    SpillPlacer_Entry::SpillRequiredInDeferredSuccessor(successor_entry);
                spill_required_in_non_deferred_successor |=
                    SpillPlacer_Entry::SpillRequiredInNonDeferredSuccessor(successor_entry);
            }
            // Starting state of the current block.
            let defs = SpillPlacer_Entry::Definition(entry);
            let needs_spill = SpillPlacer_Entry::SpillRequired(entry);
            // Info about successors doesn't get to override existing info about
            // definitions and spills required by this block itself.
            spill_required_in_deferred_successor &= !(defs | needs_spill);
            spill_required_in_non_deferred_successor &= !(defs | needs_spill);
            SpillPlacer_Entry::SetSpillRequiredInDeferredSuccessor(entry, spill_required_in_deferred_successor);
            SpillPlacer_Entry::SetSpillRequiredInNonDeferredSuccessor(entry, spill_required_in_non_deferred_successor);
            i = i.wrapping_sub(1);
        }
    }

    /// The forward pass is responsible for selecting merge points that should
    /// require the value to be on the stack.
    pub unsafe fn ForwardPass(this: *mut Self) {
        let code = RegisterAllocationData::code(Self::data(this));
        let mut i = (*this).first_block_.ToInt();
        while i <= (*this).last_block_.ToInt() {
            'next: {
                let block_id = RpoNumber::FromInt(i);
                let block = *ZoneVector::<*mut InstructionBlock>::op_index_const(
                    InstructionSequence::instruction_blocks(code),
                    i as usize,
                );
                // Deferred blocks don't need to participate in the forward pass, because
                // their spills all get pulled forward to the earliest possible deferred
                // block (where a non-deferred block jumps to a deferred block), and
                // decisions about spill requirements for non-deferred blocks don't take
                // deferred blocks into account.
                if InstructionBlock::IsDeferred(block) {
                    break 'next;
                }
                let entry = (*this).entries_.offset(i as isize);
                // State that will be accumulated from predecessors.
                let mut spill_required_in_non_deferred_predecessor: usize = 0;
                let mut spill_required_in_all_non_deferred_predecessors: usize = usize::MAX;
                let range_1 = InstructionBlock::predecessors(block);
                for predecessor_id in
                    rt::values(ZoneVector::<RpoNumber>::begin(range_1), ZoneVector::<RpoNumber>::end(range_1))
                {
                    // Ignore loop back-edges.
                    if predecessor_id.op_ge(block_id) {
                        continue;
                    }
                    let predecessor = InstructionSequence::InstructionBlockAt(code, predecessor_id);
                    if InstructionBlock::IsDeferred(predecessor) {
                        continue;
                    }
                    let predecessor_entry = (*this).entries_.add(predecessor_id.ToSize()) as *const SpillPlacer_Entry;
                    spill_required_in_non_deferred_predecessor |= SpillPlacer_Entry::SpillRequired(predecessor_entry);
                    spill_required_in_all_non_deferred_predecessors &=
                        SpillPlacer_Entry::SpillRequired(predecessor_entry);
                }
                // Starting state of the current block.
                let spill_required_in_non_deferred_successor =
                    SpillPlacer_Entry::SpillRequiredInNonDeferredSuccessor(entry);
                let spill_required_in_any_successor = spill_required_in_non_deferred_successor
                    | SpillPlacer_Entry::SpillRequiredInDeferredSuccessor(entry);
                // If all of the predecessors agree that a spill is required, then a
                // spill is required. Note that we don't set anything for values that
                // currently have no markings in this block, to avoid pushing data too
                // far down the graph and confusing the next backward pass.
                SpillPlacer_Entry::SetSpillRequired(
                    entry,
                    spill_required_in_any_successor
                        & spill_required_in_non_deferred_predecessor
                        & spill_required_in_all_non_deferred_predecessors,
                );
                // If only some of the predecessors require a spill, but some successor
                // of this block also requires a spill, then this merge point requires a
                // spill. This ensures that no control-flow path through non-deferred
                // blocks ever has to spill twice.
                SpillPlacer_Entry::SetSpillRequired(
                    entry,
                    spill_required_in_non_deferred_successor & spill_required_in_non_deferred_predecessor,
                );
            }
            i = i.wrapping_add(1);
        }
    }

    /// The second backward pass is responsible for propagating the spill
    /// requirements to the earliest block where all successors can agree a spill
    /// is required. It also emits the actual spill instructions.
    pub unsafe fn SecondBackwardPass(this: *mut Self) {
        let code = RegisterAllocationData::code(Self::data(this));
        let mut i = (*this).last_block_.ToInt();
        while i >= (*this).first_block_.ToInt() {
            let block_id = RpoNumber::FromInt(i);
            let block = *ZoneVector::<*mut InstructionBlock>::op_index_const(
                InstructionSequence::instruction_blocks(code),
                i as usize,
            );
            let entry = (*this).entries_.offset(i as isize);
            // State that will be accumulated from successors.
            let mut spill_required_in_non_deferred_successor: usize = 0;
            let mut spill_required_in_deferred_successor: usize = 0;
            let mut spill_required_in_all_non_deferred_successors: usize = usize::MAX;
            let range_1 = InstructionBlock::successors(block);
            for successor_id in
                rt::values(ZoneVector::<RpoNumber>::begin(range_1), ZoneVector::<RpoNumber>::end(range_1))
            {
                // Ignore loop back-edges.
                if successor_id.op_le(block_id) {
                    continue;
                }
                let successor = InstructionSequence::InstructionBlockAt(code, successor_id);
                let successor_entry = (*this).entries_.add(successor_id.ToSize()) as *const SpillPlacer_Entry;
                if InstructionBlock::IsDeferred(successor) {
                    spill_required_in_deferred_successor |= SpillPlacer_Entry::SpillRequired(successor_entry);
                } else {
                    spill_required_in_non_deferred_successor |= SpillPlacer_Entry::SpillRequired(successor_entry);
                    spill_required_in_all_non_deferred_successors &= SpillPlacer_Entry::SpillRequired(successor_entry);
                }
            }
            // Starting state of the current block.
            let defs = SpillPlacer_Entry::Definition(entry);
            // If all of the successors of a definition need the value to be
            // spilled, then the value should be spilled at the definition.
            let spill_at_def =
                defs & spill_required_in_non_deferred_successor & spill_required_in_all_non_deferred_successors;
            let range_2 = IterateBits_usize(spill_at_def);
            let mut begin_2 = range_2.base_begin_const_9c209();
            let end_2 = range_2.base_end_const_3780d();
            while !BitsIterator_usize::op_eq(&raw mut begin_2, end_2) {
                let index_to_spill = begin_2.op_deref();
                let vreg_to_spill = *(*this).vreg_numbers_.offset(index_to_spill as isize);
                let top = *ZoneVector::<*mut TopLevelLiveRange>::op_index(
                    RegisterAllocationData::live_ranges(Self::data(this)),
                    vreg_to_spill as usize,
                );
                TopLevelLiveRange::CommitSpillMoves(top, Self::data(this));
                BitsIterator_usize::op_inc(&raw mut begin_2);
            }
            if InstructionBlock::IsDeferred(block) {
                // Any deferred successor needing a spill is sufficient to make the
                // current block need a spill.
                SpillPlacer_Entry::SetSpillRequired(entry, spill_required_in_deferred_successor);
            }
            // Propagate data upward if there are non-deferred successors and they
            // all need a spill, regardless of whether the current block is
            // deferred.
            SpillPlacer_Entry::SetSpillRequired(
                entry,
                !defs & spill_required_in_non_deferred_successor & spill_required_in_all_non_deferred_successors,
            );
            // Iterate the successors again to find out which ones require spills at
            // their beginnings, and insert those spills.
            let range_3 = InstructionBlock::successors(block);
            for successor_id in
                rt::values(ZoneVector::<RpoNumber>::begin(range_3), ZoneVector::<RpoNumber>::end(range_3))
            {
                // Ignore loop back-edges.
                if successor_id.op_le(block_id) {
                    continue;
                }
                let successor = InstructionSequence::InstructionBlockAt(code, successor_id);
                let successor_entry = (*this).entries_.add(successor_id.ToSize()) as *const SpillPlacer_Entry;
                let range_4 = IterateBits_usize(
                    SpillPlacer_Entry::SpillRequired(successor_entry)
                        & !SpillPlacer_Entry::SpillRequired(entry)
                        & !spill_at_def,
                );
                let mut begin_4 = range_4.base_begin_const_9c209();
                let end_4 = range_4.base_end_const_3780d();
                while !BitsIterator_usize::op_eq(&raw mut begin_4, end_4) {
                    let index_to_spill = begin_4.op_deref();
                    Self::CommitSpill(this, *(*this).vreg_numbers_.offset(index_to_spill as isize), block, successor);
                    BitsIterator_usize::op_inc(&raw mut begin_4);
                }
            }
            i = i.wrapping_sub(1);
        }
    }

    pub unsafe fn CommitSpill(
        this: *mut Self,
        vreg: i32,
        predecessor: *mut InstructionBlock,
        successor: *mut InstructionBlock,
    ) {
        let live_range = *ZoneVector::<*mut TopLevelLiveRange>::op_index(
            RegisterAllocationData::live_ranges(Self::data(this)),
            vreg as usize,
        );
        let pred_end =
            LifetimePosition::InstructionFromInstructionIndex(InstructionBlock::last_instruction_index(predecessor));
        let child_range = TopLevelLiveRange::GetChildCovers(live_range, pred_end);
        let pred_op = LiveRange::GetAssignedOperand(child_range);
        RegisterAllocationData::AddGapMove(
            Self::data(this),
            InstructionBlock::first_instruction_index(successor),
            Instruction::START,
            &raw const pred_op,
            &TopLevelLiveRange::GetSpillRangeOperand(live_range).base.base,
        );
        InstructionBlock::mark_needs_frame(successor);
    }
}

/// SpillPlacer is an implementation of an algorithm to find optimal spill
/// insertion positions, where optimal is defined as:
///
/// 1. Spills needed by deferred code don't affect non-deferred code.
/// 2. No control-flow path spills the same value more than once in non-deferred
///    blocks.
/// 3. Where possible based on #2, control-flow paths through non-deferred code
///    that don't need the value to be on the stack don't execute any spills.
/// 4. The fewest number of spill instructions is written to meet these rules.
/// 5. Spill instructions are placed as early as possible.
///
/// These rules are an attempt to make code paths that don't need to spill faster
/// while not increasing code size too much.
///
/// Considering just one value at a time for now, the steps are:
///
/// 1. If the value is defined in a deferred block, or needs its value to be on
///    the stack during the definition block, emit a move right after the
///    definition and exit.
/// 2. Build an array representing the state at each block, where the state can
///    be any of the following:
///    - unmarked (default/initial state)
///    - definition
///    - spill required
///    - spill required in non-deferred successor
///    - spill required in deferred successor
/// 3. Mark the block containing the definition.
/// 4. Mark as "spill required" all blocks that contain any part of a spilled
///    LiveRange, or any use that requires the value to be on the stack.
/// 5. Walk the block list backward, setting the "spill required in successor"
///    values where appropriate. If both deferred and non-deferred successors
///    require a spill, then the result should be "spill required in non-deferred
///    successor".
/// 6. Walk the block list forward, updating marked blocks to "spill required" if
///    all of their predecessors agree that a spill is required. Furthermore, if
///    a block is marked as "spill required in non-deferred successor" and any
///    non-deferred predecessor is marked as "spill required", then the current
///    block is updated to "spill required". We must mark these merge points as
///    "spill required" to obey rule #2 above: if we didn't, then there would
///    exist a control-flow path through two different spilled regions.
/// 7. Walk the block list backward again, updating blocks to "spill required" if
///    all of their successors agree that a spill is required, or if the current
///    block is deferred and any of its successors require spills. If only some
///    successors of a non-deferred block require spills, then insert spill moves
///    at the beginning of those successors. If we manage to smear the "spill
///    required" value all the way to the definition block, then insert a spill
///    move at the definition instead. (Spilling at the definition implies that
///    we didn't emit any other spill moves.)
///
/// Loop back-edges can be safely ignored in every step. Anything that the loop
/// header needs on-stack will be spilled either in the loop header itself or
/// sometime before entering the loop, so its back-edge predecessors don't need
/// to contain any data about the loop header.
///
/// The operations described in those steps are simple Boolean logic, so we can
/// easily process a batch of values at the same time as an optimization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpillPlacer {
    /// Objects provided to the constructor, which all outlive this SpillPlacer.
    pub data_: *mut RegisterAllocationData,
    pub zone_: *mut Zone,
    /// An array of one Entry per block, where blocks are in reverse post-order.
    pub entries_: *mut SpillPlacer_Entry,
    /// An array representing which TopLevelLiveRange is in each bit.
    pub vreg_numbers_: *mut i32,
    /// The number of vreg_numbers_ that have been assigned.
    pub assigned_indices_: i32,
    /// The first and last block that have any definitions or uses in the current
    /// batch of values. In large functions, tracking these bounds can help prevent
    /// additional work.
    pub first_block_: RpoNumber,
    pub last_block_: RpoNumber,
}

impl rt::Destroy for SpillPlacer {
    #[inline(always)]
    unsafe fn destroy(this: *mut SpillPlacer) { SpillPlacer::dtor(this) }
}

impl SpillPlacer {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut RegisterAllocationData { (*this).data_ }

    #[inline]
    pub unsafe fn IsLatestVreg(this: *const Self, vreg: i32) -> bool {
        (*this).assigned_indices_ > 0
            && *(*this).vreg_numbers_.offset((*this).assigned_indices_.wrapping_sub(1) as isize) == vreg
    }

    pub const kValueIndicesPerEntry: i32 = 64;
}

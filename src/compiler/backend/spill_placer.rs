// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/spill-placer.cc, src/compiler/backend/spill-placer.h

use std::ptr;
use crate::src::base::bits_iterator::{BitsIterator, iterate_bits};
use crate::src::compiler::backend::instruction::{GapPosition, InstructionBlock, InstructionSequence, RpoNumber};
use crate::src::compiler::backend::register_allocator::{
    LifetimePosition, LiveRange, RegisterAllocationData, TopLevelLiveRange, UseIntervalVector, UsePosition,
    UsePositionType,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{InstructionBlocks, ZoneVector};
#[cfg(feature = "dchecks")]
use crate::{src::compiler::backend::instruction::InstructionOperand};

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
    pub data: *mut RegisterAllocationData,
    pub zone: *mut Zone,
    /// An array of one Entry per block, where blocks are in reverse post-order.
    pub entries: *mut SpillPlacerEntry,
    /// An array representing which TopLevelLiveRange is in each bit.
    pub vreg_numbers: *mut i32,
    /// The number of vreg_numbers that have been assigned.
    pub assigned_indices: i32,
    /// The first and last block that have any definitions or uses in the current
    /// batch of values. In large functions, tracking these bounds can help prevent
    /// additional work.
    pub first_block: RpoNumber,
    pub last_block: RpoNumber,
}

impl SpillPlacer {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut RegisterAllocationData { (*this).data }

    #[inline]
    pub unsafe fn is_latest_vreg(this: *const Self, vreg: i32) -> bool {
        (*this).assigned_indices > 0
            && *(*this).vreg_numbers.offset((*this).assigned_indices.wrapping_sub(1) as isize) == vreg
    }

    pub const VALUE_INDICES_PER_ENTRY: i32 = 64;
}

impl rt::Destroy for SpillPlacer {
    #[inline(always)]
    unsafe fn destroy(this: *mut SpillPlacer) { SpillPlacer::destroy(this) }
}

impl SpillPlacer {
    pub unsafe fn construct(this: *mut Self, data: *mut RegisterAllocationData, zone: *mut Zone) {
        (*this).data = data;
        (*this).zone = zone;
        (*this).entries = ptr::null_mut();
        (*this).vreg_numbers = ptr::null_mut();
        (*this).assigned_indices = 0;
        (*this).first_block = RpoNumber::invalid();
        (*this).last_block = RpoNumber::invalid();
    }

    pub unsafe fn destroy(this: *mut Self) {
        if (*this).assigned_indices > 0 {
            Self::commit_spills(this);
        }
    }

    /// Adds the given TopLevelLiveRange to the SpillPlacer's state. Will
    /// eventually commit spill moves for that range. However, those steps may
    /// happen during a later call to Add or during the destructor.
    pub unsafe fn add(this: *mut Self, range: *mut TopLevelLiveRange) {
        rt::dcheck!(TopLevelLiveRange::has_spill_range(range));
        TopLevelLiveRange::filter_spill_moves(range, Self::data(this));
        let code = RegisterAllocationData::code((*this).data);
        let top_start_block = InstructionSequence::get_instruction_block(
            code,
            LiveRange::start(range as *const LiveRange).to_instruction_index(),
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
        if !TopLevelLiveRange::has_spill_move_insertion_locations(range)
            || LiveRange::spilled(range as *const LiveRange)
            || InstructionBlock::is_deferred(top_start_block)
        {
            TopLevelLiveRange::commit_spill_moves(range, Self::data(this));
            return;
        }
        // Iterate through the range and mark every block that needs the value to be
        // spilled.
        let mut child = range as *const LiveRange;
        while !child.is_null() {
            if LiveRange::spilled(child) {
                // Add every block that contains part of this live range.
                let range_2 = LiveRange::intervals(child);
                for interval in rt::each(UseIntervalVector::begin(range_2), UseIntervalVector::end(range_2)) {
                    let mut start_block = InstructionBlock::rpo_number(InstructionSequence::get_instruction_block(
                        code,
                        (*interval).start().to_instruction_index(),
                    ));
                    if start_block.eq(top_start_block_number) {
                        // Can't do late spilling if the first spill is within the
                        // definition block.
                        TopLevelLiveRange::commit_spill_moves(range, Self::data(this));
                        // Verify that we never added any data for this range to the table.
                        rt::dcheck!(!Self::is_latest_vreg(this, TopLevelLiveRange::vreg(range)));
                        return;
                    }
                    let end = (*interval).end();
                    let mut end_instruction = end.to_instruction_index();
                    // The end position is exclusive, so an end position exactly on a block
                    // boundary indicates that the range applies only to the prior block.
                    if RegisterAllocationData::is_block_boundary(Self::data(this), end) {
                        end_instruction = end_instruction.wrapping_sub(1);
                    }
                    let end_block =
                        InstructionBlock::rpo_number(InstructionSequence::get_instruction_block(code, end_instruction));
                    while start_block.le(end_block) {
                        Self::set_spill_required(
                            this,
                            InstructionSequence::instruction_block_at_mut(code, start_block),
                            TopLevelLiveRange::vreg(range),
                            top_start_block_number,
                        );
                        start_block = start_block.next();
                    }
                }
            } else {
                // Add every block that contains a use which requires the on-stack value.
                let range_2 = LiveRange::positions(child);
                for at_2 in rt::each(range_2.begin(), range_2.end()) {
                    let pos = *at_2 as *const UsePosition;
                    if !matches!(UsePosition::type_(pos), UsePositionType::RequiresSlot) {
                        continue;
                    }
                    let block =
                        InstructionSequence::get_instruction_block(code, UsePosition::pos(pos).to_instruction_index());
                    let block_number = InstructionBlock::rpo_number(block);
                    if block_number.eq(top_start_block_number) {
                        // Can't do late spilling if the first spill is within the
                        // definition block.
                        TopLevelLiveRange::commit_spill_moves(range, Self::data(this));
                        // Verify that we never added any data for this range to the table.
                        rt::dcheck!(!Self::is_latest_vreg(this, TopLevelLiveRange::vreg(range)));
                        return;
                    }
                    Self::set_spill_required(this, block, TopLevelLiveRange::vreg(range), top_start_block_number);
                }
            }
            child = LiveRange::next(child);
        }
        // If we haven't yet marked anything for this range, then it never needs to
        // spill at all.
        if !Self::is_latest_vreg(this, TopLevelLiveRange::vreg(range)) {
            return;
        }
        Self::set_definition(this, top_start_block_number, TopLevelLiveRange::vreg(range));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpillPlacerEntry {
    /// Storage for the states of up to 64 live ranges.
    pub first_bit: usize,
    pub second_bit: usize,
    pub third_bit: usize,
}

impl SpillPlacerEntry {
    #[inline]
    pub unsafe fn new() -> Self { Self { first_bit: 0, second_bit: 0, third_bit: 0 } }
}

/// Possible states for every value, at every block.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EntryState {
    /// This block is not (yet) known to require the on-stack value.
    Unmarked,
    /// The value must be on the stack in this block.
    SpillRequired,
    /// The value doesn't need to be on-stack in this block, but some
    /// non-deferred successor needs it.
    SpillRequiredInNonDeferredSuccessor,
    /// The value doesn't need to be on-stack in this block, but some
    /// deferred successor needs it.
    SpillRequiredInDeferredSuccessor,
    /// The value is defined in this block.
    Definition,
}

impl SpillPlacerEntry {
    // Functions operating on single values (during setup):

    #[inline]
    pub unsafe fn set_spill_required_single_value(this: *mut Self, value_index: i32) {
        rt::dcheck!(value_index < SpillPlacer::VALUE_INDICES_PER_ENTRY);
        let bit: usize = 1usize.wrapping_shl(value_index as u32);
        Self::set_spill_required(this, bit);
    }

    #[inline]
    pub unsafe fn set_definition_single_value(this: *mut Self, value_index: i32) {
        rt::dcheck!(value_index < SpillPlacer::VALUE_INDICES_PER_ENTRY);
        let bit: usize = 1usize.wrapping_shl(value_index as u32);
        Self::set_definition(this, bit);
    }

    // Functions operating on all values simultaneously, as bitfields:

    #[inline]
    pub unsafe fn spill_required(this: *const Self) -> usize {
        Self::get_values_in_state::<{ EntryState::SpillRequired as u32 }>(this)
    }

    #[inline]
    pub unsafe fn set_spill_required(this: *mut Self, mask: usize) {
        Self::update_values_to_state::<true, false, false>(this, mask);
    }

    #[inline]
    pub unsafe fn spill_required_in_non_deferred_successor(this: *const Self) -> usize {
        Self::get_values_in_state::<{ EntryState::SpillRequiredInNonDeferredSuccessor as u32 }>(this)
    }

    #[inline]
    pub unsafe fn set_spill_required_in_non_deferred_successor(this: *mut Self, mask: usize) {
        Self::update_values_to_state::<false, true, false>(this, mask);
    }

    #[inline]
    pub unsafe fn spill_required_in_deferred_successor(this: *const Self) -> usize {
        Self::get_values_in_state::<{ EntryState::SpillRequiredInDeferredSuccessor as u32 }>(this)
    }

    #[inline]
    pub unsafe fn set_spill_required_in_deferred_successor(this: *mut Self, mask: usize) {
        Self::update_values_to_state::<true, true, false>(this, mask);
    }

    #[inline]
    pub unsafe fn definition(this: *const Self) -> usize {
        Self::get_values_in_state::<{ EntryState::Definition as u32 }>(this)
    }

    #[inline]
    pub unsafe fn set_definition(this: *mut Self, mask: usize) {
        Self::update_values_to_state::<false, false, true>(this, mask);
    }

    #[inline]
    pub unsafe fn get_values_in_state<const STATE: u32>(this: *const Self) -> usize {
        (if (STATE as i32 & 1) != 0 { (*this).first_bit } else { !(*this).first_bit })
            & if (STATE as i32 & 2) != 0 { (*this).second_bit } else { !(*this).second_bit }
            & if (STATE as i32 & 4) != 0 { (*this).third_bit } else { !(*this).third_bit }
    }

    #[inline]
    pub unsafe fn update_values_to_state<const N: bool, const M: bool, const K: bool>(this: *mut Self, mask: usize)
    where
        Self: UpdateBitDataWithMask<N> + UpdateBitDataWithMask<M> + UpdateBitDataWithMask<K>,
    {
        (*this).first_bit = <Self as UpdateBitDataWithMask<N>>::update_bit_data_with_mask((*this).first_bit, mask);
        (*this).second_bit = <Self as UpdateBitDataWithMask<M>>::update_bit_data_with_mask((*this).second_bit, mask);
        (*this).third_bit = <Self as UpdateBitDataWithMask<K>>::update_bit_data_with_mask((*this).third_bit, mask);
    }

    #[inline]
    pub unsafe fn update_bit_data_with_mask_no_set_ones(data: usize, mask: usize) -> usize { data & !mask }

    #[inline]
    pub unsafe fn update_bit_data_with_mask_set_ones(data: usize, mask: usize) -> usize { data | mask }
}

pub trait UpdateBitDataWithMask<const SET_ONES: bool>: Sized {
    unsafe fn update_bit_data_with_mask(data: usize, mask: usize) -> usize;
}

rt::forward!(SpillPlacerEntry as UpdateBitDataWithMask<false>: update_bit_data_with_mask(data: usize, mask: usize) -> usize = Self::update_bit_data_with_mask_no_set_ones);
rt::forward!(SpillPlacerEntry as UpdateBitDataWithMask<true>: update_bit_data_with_mask(data: usize, mask: usize) -> usize = Self::update_bit_data_with_mask_set_ones);

impl SpillPlacer {
    /// While initializing data for a range, returns the index within each Entry
    /// where data about that range should be stored. May cause data about previous
    /// ranges to be committed to make room if the table is full.
    pub unsafe fn get_or_create_index_for_latest_vreg(this: *mut Self, vreg: i32) -> i32 {
        rt::dcheck!((*this).assigned_indices <= Self::VALUE_INDICES_PER_ENTRY);
        // If this vreg isn't yet the last one in the list, then add it.
        if !Self::is_latest_vreg(this, vreg) {
            if (*this).vreg_numbers.is_null() {
                rt::dcheck!((*this).assigned_indices == 0);
                rt::dcheck!((*this).entries.is_null());
                // We lazily allocate these arrays because many functions don't have any
                // values that use SpillPlacer.
                (*this).entries = Zone::allocate_array::<SpillPlacerEntry>(
                    (*this).zone,
                    InstructionBlocks::size(InstructionSequence::instruction_blocks(RegisterAllocationData::code(
                        Self::data(this),
                    ))),
                );
                let mut i: usize = 0;
                while i < InstructionBlocks::size(InstructionSequence::instruction_blocks(
                    RegisterAllocationData::code(Self::data(this)),
                )) {
                    rt::new_at((*this).entries.add(i), SpillPlacerEntry::new());
                    i += 1;
                }
                (*this).vreg_numbers =
                    Zone::allocate_array::<i32>((*this).zone, Self::VALUE_INDICES_PER_ENTRY as usize);
            }
            if (*this).assigned_indices == Self::VALUE_INDICES_PER_ENTRY {
                // The table is full; commit the current set of values and clear it.
                Self::commit_spills(this);
                Self::clear_data(this);
            }
            *(*this).vreg_numbers.offset((*this).assigned_indices as isize) = vreg;
            (*this).assigned_indices = (*this).assigned_indices.wrapping_add(1);
        }
        (*this).assigned_indices.wrapping_sub(1)
    }

    /// Processes all of the ranges which have been added and inserts spill moves
    /// for them to the instruction sequence.
    pub unsafe fn commit_spills(this: *mut Self) {
        Self::first_backward_pass(this);
        Self::forward_pass(this);
        Self::second_backward_pass(this);
    }

    pub unsafe fn clear_data(this: *mut Self) {
        (*this).assigned_indices = 0;
        let mut i: i32 = 0;
        while i < InstructionSequence::instruction_block_count(RegisterAllocationData::code(Self::data(this))) {
            rt::new_at((*this).entries.offset(i as isize), SpillPlacerEntry::new());
            i += 1;
        }
        (*this).first_block = RpoNumber::invalid();
        (*this).last_block = RpoNumber::invalid();
    }

    /// Updates the iteration bounds first_block and last_block so that they
    /// include the new value.
    pub unsafe fn expand_bounds_to_include(this: *mut Self, block: RpoNumber) {
        if !(*this).first_block.is_valid() {
            rt::dcheck!(!(*this).last_block.is_valid());
            (*this).first_block = block;
            (*this).last_block = block;
        } else {
            if (*this).first_block.gt(block) {
                (*this).first_block = block;
            }
            if (*this).last_block.lt(block) {
                (*this).last_block = block;
            }
        }
    }

    pub unsafe fn set_spill_required(
        this: *mut Self,
        mut block: *mut InstructionBlock,
        vreg: i32,
        top_start_block: RpoNumber,
    ) {
        // Spilling in loops is bad, so if the block is non-deferred and nested
        // within a loop, and the definition is before that loop, then mark the loop
        // top instead. Of course we must find the outermost such loop.
        if !InstructionBlock::is_deferred(block) {
            while InstructionBlock::loop_header(block).is_valid()
                && InstructionBlock::loop_header(block).gt(top_start_block)
            {
                block = InstructionSequence::instruction_block_at_mut(
                    RegisterAllocationData::code(Self::data(this)),
                    InstructionBlock::loop_header(block),
                );
            }
        }
        let value_index = Self::get_or_create_index_for_latest_vreg(this, vreg);
        SpillPlacerEntry::set_spill_required_single_value(
            (*this).entries.add(InstructionBlock::rpo_number(block).to_size()),
            value_index,
        );
        Self::expand_bounds_to_include(this, InstructionBlock::rpo_number(block));
    }

    pub unsafe fn set_definition(this: *mut Self, block: RpoNumber, vreg: i32) {
        let value_index = Self::get_or_create_index_for_latest_vreg(this, vreg);
        SpillPlacerEntry::set_definition_single_value((*this).entries.add(block.to_size()), value_index);
        Self::expand_bounds_to_include(this, block);
    }

    /// The first backward pass is responsible for marking blocks which do not
    /// themselves need the value to be on the stack, but which do have successors
    /// requiring the value to be on the stack.
    pub unsafe fn first_backward_pass(this: *mut Self) {
        let code = RegisterAllocationData::code(Self::data(this));
        let mut i = (*this).last_block.to_int();
        while i >= (*this).first_block.to_int() {
            let block_id = RpoNumber::from_int(i);
            let block = *InstructionBlocks::index(InstructionSequence::instruction_blocks(code), i as usize);
            let entry = (*this).entries.offset(i as isize);
            // State that will be accumulated from successors.
            let mut spill_required_in_non_deferred_successor: usize = 0;
            let mut spill_required_in_deferred_successor: usize = 0;
            let range = InstructionBlock::successors_mut(block);
            for successor_id in rt::values(ZoneVector::begin_mut(range), ZoneVector::end_mut(range)) {
                // Ignore loop back-edges.
                if successor_id.le(block_id) {
                    continue;
                }
                let successor = InstructionSequence::instruction_block_at_mut(code, successor_id);
                let successor_entry = (*this).entries.add(successor_id.to_size()) as *const SpillPlacerEntry;
                if InstructionBlock::is_deferred(successor) {
                    spill_required_in_deferred_successor |= SpillPlacerEntry::spill_required(successor_entry);
                } else {
                    spill_required_in_non_deferred_successor |= SpillPlacerEntry::spill_required(successor_entry);
                }
                spill_required_in_deferred_successor |=
                    SpillPlacerEntry::spill_required_in_deferred_successor(successor_entry);
                spill_required_in_non_deferred_successor |=
                    SpillPlacerEntry::spill_required_in_non_deferred_successor(successor_entry);
            }
            // Starting state of the current block.
            let defs = SpillPlacerEntry::definition(entry);
            let needs_spill = SpillPlacerEntry::spill_required(entry);
            // Info about successors doesn't get to override existing info about
            // definitions and spills required by this block itself.
            spill_required_in_deferred_successor &= !(defs | needs_spill);
            spill_required_in_non_deferred_successor &= !(defs | needs_spill);
            SpillPlacerEntry::set_spill_required_in_deferred_successor(entry, spill_required_in_deferred_successor);
            SpillPlacerEntry::set_spill_required_in_non_deferred_successor(
                entry,
                spill_required_in_non_deferred_successor,
            );
            i = i.wrapping_sub(1);
        }
    }

    /// The forward pass is responsible for selecting merge points that should
    /// require the value to be on the stack.
    pub unsafe fn forward_pass(this: *mut Self) {
        let code = RegisterAllocationData::code(Self::data(this));
        let mut i = (*this).first_block.to_int();
        while i <= (*this).last_block.to_int() {
            'next: {
                let block_id = RpoNumber::from_int(i);
                let block = *InstructionBlocks::index(InstructionSequence::instruction_blocks(code), i as usize);
                // Deferred blocks don't need to participate in the forward pass, because
                // their spills all get pulled forward to the earliest possible deferred
                // block (where a non-deferred block jumps to a deferred block), and
                // decisions about spill requirements for non-deferred blocks don't take
                // deferred blocks into account.
                if InstructionBlock::is_deferred(block) {
                    break 'next;
                }
                let entry = (*this).entries.offset(i as isize);
                // State that will be accumulated from predecessors.
                let mut spill_required_in_non_deferred_predecessor: usize = 0;
                let mut spill_required_in_all_non_deferred_predecessors: usize = usize::MAX;
                let range = InstructionBlock::predecessors_mut(block);
                for predecessor_id in rt::values(ZoneVector::begin_mut(range), ZoneVector::end_mut(range)) {
                    // Ignore loop back-edges.
                    if predecessor_id.ge(block_id) {
                        continue;
                    }
                    let predecessor = InstructionSequence::instruction_block_at_mut(code, predecessor_id);
                    if InstructionBlock::is_deferred(predecessor) {
                        continue;
                    }
                    let predecessor_entry = (*this).entries.add(predecessor_id.to_size()) as *const SpillPlacerEntry;
                    spill_required_in_non_deferred_predecessor |= SpillPlacerEntry::spill_required(predecessor_entry);
                    spill_required_in_all_non_deferred_predecessors &=
                        SpillPlacerEntry::spill_required(predecessor_entry);
                }
                // Starting state of the current block.
                let spill_required_in_non_deferred_successor =
                    SpillPlacerEntry::spill_required_in_non_deferred_successor(entry);
                let spill_required_in_any_successor = spill_required_in_non_deferred_successor
                    | SpillPlacerEntry::spill_required_in_deferred_successor(entry);
                // If all of the predecessors agree that a spill is required, then a
                // spill is required. Note that we don't set anything for values that
                // currently have no markings in this block, to avoid pushing data too
                // far down the graph and confusing the next backward pass.
                SpillPlacerEntry::set_spill_required(
                    entry,
                    spill_required_in_any_successor
                        & spill_required_in_non_deferred_predecessor
                        & spill_required_in_all_non_deferred_predecessors,
                );
                // If only some of the predecessors require a spill, but some successor
                // of this block also requires a spill, then this merge point requires a
                // spill. This ensures that no control-flow path through non-deferred
                // blocks ever has to spill twice.
                SpillPlacerEntry::set_spill_required(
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
    pub unsafe fn second_backward_pass(this: *mut Self) {
        let code = RegisterAllocationData::code(Self::data(this));
        let mut i = (*this).last_block.to_int();
        while i >= (*this).first_block.to_int() {
            let block_id = RpoNumber::from_int(i);
            let block = *InstructionBlocks::index(InstructionSequence::instruction_blocks(code), i as usize);
            let entry = (*this).entries.offset(i as isize);
            // State that will be accumulated from successors.
            let mut spill_required_in_non_deferred_successor: usize = 0;
            let mut spill_required_in_deferred_successor: usize = 0;
            let mut spill_required_in_all_non_deferred_successors: usize = usize::MAX;
            let range = InstructionBlock::successors_mut(block);
            for successor_id in rt::values(ZoneVector::begin_mut(range), ZoneVector::end_mut(range)) {
                // Ignore loop back-edges.
                if successor_id.le(block_id) {
                    continue;
                }
                let successor = InstructionSequence::instruction_block_at_mut(code, successor_id);
                let successor_entry = (*this).entries.add(successor_id.to_size()) as *const SpillPlacerEntry;
                if InstructionBlock::is_deferred(successor) {
                    spill_required_in_deferred_successor |= SpillPlacerEntry::spill_required(successor_entry);
                } else {
                    spill_required_in_non_deferred_successor |= SpillPlacerEntry::spill_required(successor_entry);
                    spill_required_in_all_non_deferred_successors &= SpillPlacerEntry::spill_required(successor_entry);
                }
            }
            // Starting state of the current block.
            let defs = SpillPlacerEntry::definition(entry);
            // If all of the successors of a definition need the value to be
            // spilled, then the value should be spilled at the definition.
            let spill_at_def =
                defs & spill_required_in_non_deferred_successor & spill_required_in_all_non_deferred_successors;
            let range_2 = iterate_bits(spill_at_def);
            let mut begin = range_2.begin();
            let end = range_2.end();
            while !BitsIterator::eq(&raw mut begin, end) {
                let index_to_spill = begin.deref();
                let vreg_to_spill = *(*this).vreg_numbers.offset(index_to_spill as isize);
                let top = *ZoneVector::index_mut(
                    RegisterAllocationData::live_ranges_mut(Self::data(this)),
                    vreg_to_spill as usize,
                );
                TopLevelLiveRange::commit_spill_moves(top, Self::data(this));
                BitsIterator::inc(&raw mut begin);
            }
            if InstructionBlock::is_deferred(block) {
                rt::dcheck!(defs == 0);
                // Any deferred successor needing a spill is sufficient to make the
                // current block need a spill.
                SpillPlacerEntry::set_spill_required(entry, spill_required_in_deferred_successor);
            }
            // Propagate data upward if there are non-deferred successors and they
            // all need a spill, regardless of whether the current block is
            // deferred.
            SpillPlacerEntry::set_spill_required(
                entry,
                !defs & spill_required_in_non_deferred_successor & spill_required_in_all_non_deferred_successors,
            );
            // Iterate the successors again to find out which ones require spills at
            // their beginnings, and insert those spills.
            let range_3 = InstructionBlock::successors_mut(block);
            for successor_id in rt::values(ZoneVector::begin_mut(range_3), ZoneVector::end_mut(range_3)) {
                // Ignore loop back-edges.
                if successor_id.le(block_id) {
                    continue;
                }
                let successor = InstructionSequence::instruction_block_at_mut(code, successor_id);
                let successor_entry = (*this).entries.add(successor_id.to_size()) as *const SpillPlacerEntry;
                let range_4 = iterate_bits(
                    SpillPlacerEntry::spill_required(successor_entry)
                        & !SpillPlacerEntry::spill_required(entry)
                        & !spill_at_def,
                );
                let mut begin_2 = range_4.begin();
                let end_2 = range_4.end();
                while !BitsIterator::eq(&raw mut begin_2, end_2) {
                    let index_to_spill = begin_2.deref();
                    Self::commit_spill(this, *(*this).vreg_numbers.offset(index_to_spill as isize), block, successor);
                    BitsIterator::inc(&raw mut begin_2);
                }
            }
            i = i.wrapping_sub(1);
        }
    }

    pub unsafe fn commit_spill(
        this: *mut Self,
        vreg: i32,
        predecessor: *mut InstructionBlock,
        successor: *mut InstructionBlock,
    ) {
        let live_range =
            *ZoneVector::index_mut(RegisterAllocationData::live_ranges_mut(Self::data(this)), vreg as usize);
        let pred_end =
            LifetimePosition::instruction_from_instruction_index(InstructionBlock::last_instruction_index(predecessor));
        let child_range = TopLevelLiveRange::get_child_covers(live_range, pred_end);
        rt::dcheck!(!child_range.is_null());
        let pred_op = LiveRange::get_assigned_operand(child_range);
        rt::dcheck!(InstructionOperand::is_any_register(&raw const pred_op));
        rt::dcheck!(InstructionBlock::predecessor_count(successor) == 1);
        RegisterAllocationData::add_gap_move(
            Self::data(this),
            InstructionBlock::first_instruction_index(successor),
            GapPosition::START,
            &raw const pred_op,
            &TopLevelLiveRange::get_spill_range_operand(live_range).base.base,
        );
        InstructionBlock::mark_needs_frame(successor);
    }
}

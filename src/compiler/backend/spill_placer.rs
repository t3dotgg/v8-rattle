// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/spill-placer.cc, src/compiler/backend/spill-placer.h

use crate::src::base::bits_iterator::iterate_bits;
use crate::src::compiler::backend::instruction::{GapPosition, InstructionBlock, RpoNumber};
use crate::src::compiler::backend::register_allocator::{
    LifetimePosition, LiveRange, RegisterAllocationData, TopLevelLiveRange, UsePositionType,
};
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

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
    pub data: Ptr<RegisterAllocationData>,
    pub zone: Ptr<Zone>,
    /// An array of one Entry per block, where blocks are in reverse post-order.
    pub entries: Ptr<SpillPlacerEntry>,
    /// An array representing which TopLevelLiveRange is in each bit.
    pub vreg_numbers: Ptr<i32>,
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
    pub unsafe fn data(&self) -> Ptr<RegisterAllocationData> { self.data }

    #[inline]
    pub unsafe fn is_latest_vreg(&self, vreg: i32) -> bool {
        self.assigned_indices > 0 && *self.vreg_numbers.offset(self.assigned_indices.wrapping_sub(1) as isize) == vreg
    }

    pub const VALUE_INDICES_PER_ENTRY: i32 = 64;
}

impl rt::Destroy for SpillPlacer {
    #[inline(always)]
    unsafe fn destroy(this: *mut SpillPlacer) { SpillPlacer::destroy(&*this) }
}

impl SpillPlacer {
    pub unsafe fn construct(&self, data: Ptr<RegisterAllocationData>, zone: Ptr<Zone>) {
        self.m().data = data;
        self.m().zone = zone;
        self.m().entries = Ptr::null();
        self.m().vreg_numbers = Ptr::null();
        self.m().assigned_indices = 0;
        self.m().first_block = RpoNumber::invalid();
        self.m().last_block = RpoNumber::invalid();
    }

    pub unsafe fn destroy(&self) {
        if self.assigned_indices > 0 {
            self.commit_spills();
        }
    }

    /// Adds the given TopLevelLiveRange to the SpillPlacer's state. Will
    /// eventually commit spill moves for that range. However, those steps may
    /// happen during a later call to Add or during the destructor.
    pub unsafe fn add(&self, range: Ptr<TopLevelLiveRange>) {
        rt::dcheck!(range.has_spill_range());
        range.filter_spill_moves(self.data());
        let code = self.data.code();
        let top_start_block = code.get_instruction_block(range.start().to_instruction_index());
        let top_start_block_number = top_start_block.rpo_number();
        // Check for several cases where spilling at the definition is best.
        // - The value is already moved on-stack somehow so the list of insertion
        //   locations for spilling at the definition is empty.
        // - If the first LiveRange is spilled, then there's no sense in doing
        //   anything other than spilling at the definition.
        // - If the value is defined in a deferred block, then the logic to select
        //   the earliest deferred block as the insertion point would cause
        //   incorrect behavior, so the value must be spilled at the definition.
        if !range.has_spill_move_insertion_locations() || range.spilled() || top_start_block.is_deferred() {
            range.commit_spill_moves(self.data());
            return;
        }
        // Iterate through the range and mark every block that needs the value to be
        // spilled.
        let mut child = range.cast::<LiveRange>();
        while !child.is_null() {
            if child.spilled() {
                // Add every block that contains part of this live range.
                let range_2 = child.intervals();
                for interval in rt::each(range_2.begin(), range_2.end()) {
                    let mut start_block =
                        code.get_instruction_block(interval.start().to_instruction_index()).rpo_number();
                    if start_block.eq(top_start_block_number) {
                        // Can't do late spilling if the first spill is within the
                        // definition block.
                        range.commit_spill_moves(self.data());
                        // Verify that we never added any data for this range to the table.
                        rt::dcheck!(!self.is_latest_vreg(range.vreg()));
                        return;
                    }
                    let end = interval.end();
                    let mut end_instruction = end.to_instruction_index();
                    // The end position is exclusive, so an end position exactly on a block
                    // boundary indicates that the range applies only to the prior block.
                    if self.data().is_block_boundary(end) {
                        end_instruction = end_instruction.wrapping_sub(1);
                    }
                    let end_block = code.get_instruction_block(end_instruction).rpo_number();
                    while start_block.le(end_block) {
                        self.set_spill_required(
                            code.instruction_block_at_mut(start_block),
                            range.vreg(),
                            top_start_block_number,
                        );
                        start_block = start_block.next();
                    }
                }
            } else {
                // Add every block that contains a use which requires the on-stack value.
                let range_2 = child.positions();
                for at_2 in rt::each(range_2.begin(), range_2.end()) {
                    let pos = *at_2;
                    if !matches!(pos.type_(), UsePositionType::RequiresSlot) {
                        continue;
                    }
                    let block = code.get_instruction_block(pos.pos().to_instruction_index());
                    let block_number = block.rpo_number();
                    if block_number.eq(top_start_block_number) {
                        // Can't do late spilling if the first spill is within the
                        // definition block.
                        range.commit_spill_moves(self.data());
                        // Verify that we never added any data for this range to the table.
                        rt::dcheck!(!self.is_latest_vreg(range.vreg()));
                        return;
                    }
                    self.set_spill_required(block, range.vreg(), top_start_block_number);
                }
            }
            child = child.next();
        }
        // If we haven't yet marked anything for this range, then it never needs to
        // spill at all.
        if !self.is_latest_vreg(range.vreg()) {
            return;
        }
        self.set_definition(top_start_block_number, range.vreg());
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
    pub unsafe fn set_spill_required_single_value(&self, value_index: i32) {
        rt::dcheck!(value_index < SpillPlacer::VALUE_INDICES_PER_ENTRY);
        let bit: usize = 1usize.wrapping_shl(value_index as u32);
        self.set_spill_required(bit);
    }

    #[inline]
    pub unsafe fn set_definition_single_value(&self, value_index: i32) {
        rt::dcheck!(value_index < SpillPlacer::VALUE_INDICES_PER_ENTRY);
        let bit: usize = 1usize.wrapping_shl(value_index as u32);
        self.set_definition(bit);
    }

    // Functions operating on all values simultaneously, as bitfields:

    #[inline]
    pub unsafe fn spill_required(&self) -> usize { self.get_values_in_state::<{ EntryState::SpillRequired as u32 }>() }

    #[inline]
    pub unsafe fn set_spill_required(&self, mask: usize) { self.update_values_to_state::<true, false, false>(mask); }

    #[inline]
    pub unsafe fn spill_required_in_non_deferred_successor(&self) -> usize {
        self.get_values_in_state::<{ EntryState::SpillRequiredInNonDeferredSuccessor as u32 }>()
    }

    #[inline]
    pub unsafe fn set_spill_required_in_non_deferred_successor(&self, mask: usize) {
        self.update_values_to_state::<false, true, false>(mask);
    }

    #[inline]
    pub unsafe fn spill_required_in_deferred_successor(&self) -> usize {
        self.get_values_in_state::<{ EntryState::SpillRequiredInDeferredSuccessor as u32 }>()
    }

    #[inline]
    pub unsafe fn set_spill_required_in_deferred_successor(&self, mask: usize) {
        self.update_values_to_state::<true, true, false>(mask);
    }

    #[inline]
    pub unsafe fn definition(&self) -> usize { self.get_values_in_state::<{ EntryState::Definition as u32 }>() }

    #[inline]
    pub unsafe fn set_definition(&self, mask: usize) { self.update_values_to_state::<false, false, true>(mask); }

    #[inline]
    pub unsafe fn get_values_in_state<const STATE: u32>(&self) -> usize {
        (if (STATE as i32 & 1) != 0 { self.first_bit } else { !self.first_bit })
            & if (STATE as i32 & 2) != 0 { self.second_bit } else { !self.second_bit }
            & if (STATE as i32 & 4) != 0 { self.third_bit } else { !self.third_bit }
    }

    #[inline]
    pub unsafe fn update_values_to_state<const N: bool, const M: bool, const K: bool>(&self, mask: usize)
    where
        Self: UpdateBitDataWithMask<N> + UpdateBitDataWithMask<M> + UpdateBitDataWithMask<K>,
    {
        self.m().first_bit = <Self as UpdateBitDataWithMask<N>>::update_bit_data_with_mask(self.first_bit, mask);
        self.m().second_bit = <Self as UpdateBitDataWithMask<M>>::update_bit_data_with_mask(self.second_bit, mask);
        self.m().third_bit = <Self as UpdateBitDataWithMask<K>>::update_bit_data_with_mask(self.third_bit, mask);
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
    pub unsafe fn get_or_create_index_for_latest_vreg(&self, vreg: i32) -> i32 {
        rt::dcheck!(self.assigned_indices <= Self::VALUE_INDICES_PER_ENTRY);
        // If this vreg isn't yet the last one in the list, then add it.
        if !self.is_latest_vreg(vreg) {
            if self.vreg_numbers.is_null() {
                rt::dcheck!(self.assigned_indices == 0);
                rt::dcheck!(self.entries.is_null());
                // We lazily allocate these arrays because many functions don't have any
                // values that use SpillPlacer.
                self.m().entries =
                    self.zone.allocate_array::<SpillPlacerEntry>(self.data().code().instruction_blocks().size());
                let mut i: usize = 0;
                while i < self.data().code().instruction_blocks().size() {
                    rt::new_at(self.entries.add(i), SpillPlacerEntry::new());
                    i += 1;
                }
                self.m().vreg_numbers = self.zone.allocate_array::<i32>(Self::VALUE_INDICES_PER_ENTRY as usize);
            }
            if self.assigned_indices == Self::VALUE_INDICES_PER_ENTRY {
                // The table is full; commit the current set of values and clear it.
                self.commit_spills();
                self.clear_data();
            }
            *self.vreg_numbers.offset(self.assigned_indices as isize).m() = vreg;
            self.m().assigned_indices = self.assigned_indices.wrapping_add(1);
        }
        self.assigned_indices.wrapping_sub(1)
    }

    /// Processes all of the ranges which have been added and inserts spill moves
    /// for them to the instruction sequence.
    pub unsafe fn commit_spills(&self) {
        self.first_backward_pass();
        self.forward_pass();
        self.second_backward_pass();
    }

    pub unsafe fn clear_data(&self) {
        self.m().assigned_indices = 0;
        let mut i: i32 = 0;
        while i < self.data().code().instruction_block_count() {
            rt::new_at(self.entries.offset(i as isize), SpillPlacerEntry::new());
            i += 1;
        }
        self.m().first_block = RpoNumber::invalid();
        self.m().last_block = RpoNumber::invalid();
    }

    /// Updates the iteration bounds first_block and last_block so that they
    /// include the new value.
    pub unsafe fn expand_bounds_to_include(&self, block: RpoNumber) {
        if !self.first_block.is_valid() {
            rt::dcheck!(!self.last_block.is_valid());
            self.m().first_block = block;
            self.m().last_block = block;
        } else {
            if self.first_block.gt(block) {
                self.m().first_block = block;
            }
            if self.last_block.lt(block) {
                self.m().last_block = block;
            }
        }
    }

    pub unsafe fn set_spill_required(&self, mut block: Ptr<InstructionBlock>, vreg: i32, top_start_block: RpoNumber) {
        // Spilling in loops is bad, so if the block is non-deferred and nested
        // within a loop, and the definition is before that loop, then mark the loop
        // top instead. Of course we must find the outermost such loop.
        if !block.is_deferred() {
            while block.loop_header().is_valid() && block.loop_header().gt(top_start_block) {
                block = self.data().code().instruction_block_at_mut(block.loop_header());
            }
        }
        let value_index = self.get_or_create_index_for_latest_vreg(vreg);
        self.entries.add(block.rpo_number().to_size()).set_spill_required_single_value(value_index);
        self.expand_bounds_to_include(block.rpo_number());
    }

    pub unsafe fn set_definition(&self, block: RpoNumber, vreg: i32) {
        let value_index = self.get_or_create_index_for_latest_vreg(vreg);
        self.entries.add(block.to_size()).set_definition_single_value(value_index);
        self.expand_bounds_to_include(block);
    }

    /// The first backward pass is responsible for marking blocks which do not
    /// themselves need the value to be on the stack, but which do have successors
    /// requiring the value to be on the stack.
    pub unsafe fn first_backward_pass(&self) {
        let code = self.data().code();
        let mut i = self.last_block.to_int();
        while i >= self.first_block.to_int() {
            let block_id = RpoNumber::from_int(i);
            let block = *code.instruction_blocks().index(i as usize);
            let entry = self.entries.offset(i as isize);
            // State that will be accumulated from successors.
            let mut spill_required_in_non_deferred_successor: usize = 0;
            let mut spill_required_in_deferred_successor: usize = 0;
            let range = block.successors_mut();
            for successor_id in rt::values(range.begin_mut(), range.end_mut()) {
                // Ignore loop back-edges.
                if successor_id.le(block_id) {
                    continue;
                }
                let successor = code.instruction_block_at_mut(successor_id);
                let successor_entry = self.entries.add(successor_id.to_size());
                if successor.is_deferred() {
                    spill_required_in_deferred_successor |= successor_entry.spill_required();
                } else {
                    spill_required_in_non_deferred_successor |= successor_entry.spill_required();
                }
                spill_required_in_deferred_successor |= successor_entry.spill_required_in_deferred_successor();
                spill_required_in_non_deferred_successor |= successor_entry.spill_required_in_non_deferred_successor();
            }
            // Starting state of the current block.
            let defs = entry.definition();
            let needs_spill = entry.spill_required();
            // Info about successors doesn't get to override existing info about
            // definitions and spills required by this block itself.
            spill_required_in_deferred_successor &= !(defs | needs_spill);
            spill_required_in_non_deferred_successor &= !(defs | needs_spill);
            entry.set_spill_required_in_deferred_successor(spill_required_in_deferred_successor);
            entry.set_spill_required_in_non_deferred_successor(spill_required_in_non_deferred_successor);
            i = i.wrapping_sub(1);
        }
    }

    /// The forward pass is responsible for selecting merge points that should
    /// require the value to be on the stack.
    pub unsafe fn forward_pass(&self) {
        let code = self.data().code();
        let mut i = self.first_block.to_int();
        while i <= self.last_block.to_int() {
            'next: {
                let block_id = RpoNumber::from_int(i);
                let block = *code.instruction_blocks().index(i as usize);
                // Deferred blocks don't need to participate in the forward pass, because
                // their spills all get pulled forward to the earliest possible deferred
                // block (where a non-deferred block jumps to a deferred block), and
                // decisions about spill requirements for non-deferred blocks don't take
                // deferred blocks into account.
                if block.is_deferred() {
                    break 'next;
                }
                let entry = self.entries.offset(i as isize);
                // State that will be accumulated from predecessors.
                let mut spill_required_in_non_deferred_predecessor: usize = 0;
                let mut spill_required_in_all_non_deferred_predecessors: usize = usize::MAX;
                let range = block.predecessors_mut();
                for predecessor_id in rt::values(range.begin_mut(), range.end_mut()) {
                    // Ignore loop back-edges.
                    if predecessor_id.ge(block_id) {
                        continue;
                    }
                    let predecessor = code.instruction_block_at_mut(predecessor_id);
                    if predecessor.is_deferred() {
                        continue;
                    }
                    let predecessor_entry = self.entries.add(predecessor_id.to_size());
                    spill_required_in_non_deferred_predecessor |= predecessor_entry.spill_required();
                    spill_required_in_all_non_deferred_predecessors &= predecessor_entry.spill_required();
                }
                // Starting state of the current block.
                let spill_required_in_non_deferred_successor = entry.spill_required_in_non_deferred_successor();
                let spill_required_in_any_successor =
                    spill_required_in_non_deferred_successor | entry.spill_required_in_deferred_successor();
                // If all of the predecessors agree that a spill is required, then a
                // spill is required. Note that we don't set anything for values that
                // currently have no markings in this block, to avoid pushing data too
                // far down the graph and confusing the next backward pass.
                entry.set_spill_required(
                    spill_required_in_any_successor
                        & spill_required_in_non_deferred_predecessor
                        & spill_required_in_all_non_deferred_predecessors,
                );
                // If only some of the predecessors require a spill, but some successor
                // of this block also requires a spill, then this merge point requires a
                // spill. This ensures that no control-flow path through non-deferred
                // blocks ever has to spill twice.
                entry.set_spill_required(
                    spill_required_in_non_deferred_successor & spill_required_in_non_deferred_predecessor,
                );
            }
            i = i.wrapping_add(1);
        }
    }

    /// The second backward pass is responsible for propagating the spill
    /// requirements to the earliest block where all successors can agree a spill
    /// is required. It also emits the actual spill instructions.
    pub unsafe fn second_backward_pass(&self) {
        let code = self.data().code();
        let mut i = self.last_block.to_int();
        while i >= self.first_block.to_int() {
            let block_id = RpoNumber::from_int(i);
            let block = *code.instruction_blocks().index(i as usize);
            let entry = self.entries.offset(i as isize);
            // State that will be accumulated from successors.
            let mut spill_required_in_non_deferred_successor: usize = 0;
            let mut spill_required_in_deferred_successor: usize = 0;
            let mut spill_required_in_all_non_deferred_successors: usize = usize::MAX;
            let range = block.successors_mut();
            for successor_id in rt::values(range.begin_mut(), range.end_mut()) {
                // Ignore loop back-edges.
                if successor_id.le(block_id) {
                    continue;
                }
                let successor = code.instruction_block_at_mut(successor_id);
                let successor_entry = self.entries.add(successor_id.to_size());
                if successor.is_deferred() {
                    spill_required_in_deferred_successor |= successor_entry.spill_required();
                } else {
                    spill_required_in_non_deferred_successor |= successor_entry.spill_required();
                    spill_required_in_all_non_deferred_successors &= successor_entry.spill_required();
                }
            }
            // Starting state of the current block.
            let defs = entry.definition();
            // If all of the successors of a definition need the value to be
            // spilled, then the value should be spilled at the definition.
            let spill_at_def =
                defs & spill_required_in_non_deferred_successor & spill_required_in_all_non_deferred_successors;
            let range_2 = iterate_bits(spill_at_def);
            let begin = range_2.begin_2();
            let end = range_2.end_2();
            while !begin.eq(end) {
                let index_to_spill = begin.deref();
                let vreg_to_spill = *self.vreg_numbers.offset(index_to_spill as isize);
                let top = *self.data().live_ranges_mut().index_mut(vreg_to_spill as usize);
                top.commit_spill_moves(self.data());
                begin.inc();
            }
            if block.is_deferred() {
                rt::dcheck!(defs == 0);
                // Any deferred successor needing a spill is sufficient to make the
                // current block need a spill.
                entry.set_spill_required(spill_required_in_deferred_successor);
            }
            // Propagate data upward if there are non-deferred successors and they
            // all need a spill, regardless of whether the current block is
            // deferred.
            entry.set_spill_required(
                !defs & spill_required_in_non_deferred_successor & spill_required_in_all_non_deferred_successors,
            );
            // Iterate the successors again to find out which ones require spills at
            // their beginnings, and insert those spills.
            let range_3 = block.successors_mut();
            for successor_id in rt::values(range_3.begin_mut(), range_3.end_mut()) {
                // Ignore loop back-edges.
                if successor_id.le(block_id) {
                    continue;
                }
                let successor = code.instruction_block_at_mut(successor_id);
                let successor_entry = self.entries.add(successor_id.to_size());
                let range_4 = iterate_bits(successor_entry.spill_required() & !entry.spill_required() & !spill_at_def);
                let begin_2 = range_4.begin_2();
                let end_2 = range_4.end_2();
                while !begin_2.eq(end_2) {
                    let index_to_spill = begin_2.deref();
                    self.commit_spill(*self.vreg_numbers.offset(index_to_spill as isize), block, successor);
                    begin_2.inc();
                }
            }
            i = i.wrapping_sub(1);
        }
    }

    pub unsafe fn commit_spill(&self, vreg: i32, predecessor: Ptr<InstructionBlock>, successor: Ptr<InstructionBlock>) {
        let live_range = *self.data().live_ranges_mut().index_mut(vreg as usize);
        let pred_end = LifetimePosition::instruction_from_instruction_index(predecessor.last_instruction_index());
        let child_range = live_range.get_child_covers(pred_end);
        rt::dcheck!(!child_range.is_null());
        let pred_op = child_range.get_assigned_operand();
        rt::dcheck!(pred_op.is_any_register());
        rt::dcheck!(successor.predecessor_count() == 1);
        self.data().add_gap_move(
            successor.first_instruction_index(),
            GapPosition::START,
            pred_op.p(),
            Ptr::to(&mut live_range.get_spill_range_operand().base.base),
        );
        successor.mark_needs_frame();
    }
}

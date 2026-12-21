// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/bytecode-analysis.cc, src/compiler/bytecode-analysis.h

use crate::lib::algorithm::{LOWER_BOUND, SORT, UPPER_BOUND};
use crate::lib::functional::RangesLess;
use crate::lib::map::eq_tree_const_iterator;
use crate::lib::optional::optional_3;
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::string::string;
use crate::lib::utility::{
    integer_sequence, integer_sequence_1, integer_sequence_2, integer_sequence_3, integer_sequence_4,
    integer_sequence_5, pair,
};
use crate::src::base::logging::check_le;
use crate::src::base::vector::Vector;
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::compiler::bytecode_liveness_map::{BytecodeLiveness, BytecodeLivenessMap, BytecodeLivenessState, to_string};
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecode_array_random_iterator::BytecodeArrayRandomIterator;
use crate::src::interpreter::bytecode_operands::{OperandType, implicit_register_use};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{IntVector, ZoneMapLess, ZoneStack, ZoneVector};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeLoopAssignments {
    pub parameter_count: i32,
    pub bit_vector: Ptr<BitVector>,
}

/// Jump targets for resuming a suspended generator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResumeJumpTarget {
    /// The suspend id of the resume.
    pub suspend_id: i32,
    /// The target offset of this resume jump.
    pub target_offset: i32,
    /// The final offset of this resume, which may be across multiple jumps.
    pub final_target_offset: i32,
}

impl ResumeJumpTarget {
    #[inline]
    pub unsafe fn suspend_id(self) -> i32 { self.suspend_id }

    #[inline]
    pub unsafe fn target_offset(self) -> i32 { self.target_offset }

    #[inline]
    pub unsafe fn is_leaf(self) -> bool { self.target_offset == self.final_target_offset }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopInfo {
    /// The offset to the parent loop, or -1 if there is no parent.
    pub parent_offset: i32,
    pub loop_start: i32,
    pub loop_end: i32,
    pub jump_loop_offset: i32,
    pub resumable: bool,
    pub innermost: bool,
    pub assignments: BytecodeLoopAssignments,
    pub resume_jump_targets: ZoneVector<ResumeJumpTarget>,
}

impl LoopInfo {
    #[inline]
    pub unsafe fn construct_with_register_count(
        &self,
        parent_offset: i32,
        loop_start: i32,
        loop_end: i32,
        jump_loop_offset: i32,
        parameter_count: i32,
        register_count: i32,
        zone: Ptr<Zone>,
    ) {
        self.m().parent_offset = parent_offset;
        self.m().loop_start = loop_start;
        self.m().loop_end = loop_end;
        self.m().jump_loop_offset = jump_loop_offset;
        self.m().resumable = false;
        self.m().innermost = true;
        self.assignments.construct(parameter_count, register_count, zone);
        self.m().resume_jump_targets = ZoneVector::<ResumeJumpTarget>::new(zone);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        parent_offset: i32,
        loop_start: i32,
        loop_end: i32,
        parameter_count: i32,
        register_count: i32,
        zone: Ptr<Zone>,
    ) {
        self.construct_with_register_count(
            parent_offset,
            loop_start,
            loop_end,
            -1,
            parameter_count,
            register_count,
            zone,
        );
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().parent_offset = other.parent_offset;
        self.m().loop_start = other.loop_start;
        self.m().loop_end = other.loop_end;
        self.m().jump_loop_offset = other.jump_loop_offset;
        self.m().resumable = other.resumable;
        self.m().innermost = other.innermost;
        self.m().assignments = other.assignments;
        self.resume_jump_targets.construct_move(other.resume_jump_targets.p());
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().parent_offset = other.parent_offset;
        self.m().loop_start = other.loop_start;
        self.m().loop_end = other.loop_end;
        self.m().jump_loop_offset = other.jump_loop_offset;
        self.m().resumable = other.resumable;
        self.m().innermost = other.innermost;
        self.m().assignments = other.assignments;
        self.resume_jump_targets.assign_move(other.resume_jump_targets.p());
        self.p()
    }

    #[inline]
    pub unsafe fn parent_offset(&self) -> i32 { self.parent_offset }

    #[inline]
    pub unsafe fn loop_start(&self) -> i32 { self.loop_start }

    pub unsafe fn loop_start_plain(p0: *const Self) -> i32 { (*p0).loop_start() }

    #[inline]
    pub unsafe fn loop_end(&self) -> i32 { self.loop_end }

    #[inline]
    pub unsafe fn jump_loop_offset(&self) -> i32 { self.jump_loop_offset }

    #[inline]
    pub unsafe fn resumable(&self) -> bool { self.resumable }

    #[inline]
    pub unsafe fn mark_resumable(&self) { self.m().resumable = true; }

    #[inline]
    pub unsafe fn innermost(&self) -> bool { self.innermost }

    #[inline]
    pub unsafe fn mark_not_innermost(&self) { self.m().innermost = false; }

    #[inline]
    pub unsafe fn resume_jump_targets(&self) -> Ptr<ZoneVector<ResumeJumpTarget>> { self.resume_jump_targets.p() }

    #[inline]
    pub unsafe fn add_resume_target(&self, target: Ptr<ResumeJumpTarget>) {
        self.resume_jump_targets.push_back_copy(target);
    }

    #[inline]
    pub unsafe fn assignments_mut(&self) -> Ptr<BytecodeLoopAssignments> { self.assignments.p() }

    #[inline]
    pub unsafe fn assignments(&self) -> Ptr<BytecodeLoopAssignments> { self.assignments.p() }
}

/// Analyze the bytecodes to find the loop ranges, loop nesting, loop assignments
/// and liveness.  NOTE: The broker/serializer relies on the fact that an
/// analysis for OSR (osr_bailout_id is not None) subsumes an analysis for
/// non-OSR (osr_bailout_id is None).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysis {
    pub osr_bailout_id: BytecodeOffset,
    pub analyze_liveness: bool,
    pub resume_jump_targets: ZoneVector<ResumeJumpTarget>,
    pub end_to_header: ZoneMapLess<i32, i32>,
    /// Sorted vector of LoopInfos, in order of loop header offset.
    pub loop_infos: Vector<LoopInfo>,
    pub osr_entry_point: i32,
    pub liveness_map: optional_3<BytecodeLivenessMap>,
    pub bytecode_count: i32,
}

impl BytecodeAnalysis {
    #[inline]
    pub unsafe fn destroy(&self) { self.end_to_header.destroy(); }

    /// Whether the bytecode at {offset} is in a loop or behind one.
    #[inline]
    pub unsafe fn is_in_or_behind_loop(&self, offset: i32) -> bool {
        !self.loop_infos.empty() && offset >= self.loop_infos.index(0).loop_start()
    }

    /// Get the top-level resume jump targets.
    #[inline]
    pub unsafe fn resume_jump_targets(&self) -> Ptr<ZoneVector<ResumeJumpTarget>> { self.resume_jump_targets.p() }

    /// In the case of OSR, the analysis also computes the (bytecode offset of the)
    /// OSR entry point from the {osr_bailout_id} that was given to the
    /// constructor.
    #[inline]
    pub unsafe fn osr_entry_point(&self) -> i32 {
        check_le!(0, self.osr_entry_point, c"0 <= osr_entry_point_");
        self.osr_entry_point
    }

    /// Return the osr_bailout_id (for verification purposes).
    #[inline]
    pub unsafe fn osr_bailout_id(&self) -> BytecodeOffset { self.osr_bailout_id }

    #[inline]
    // DCHECK(analyze_liveness);
    pub unsafe fn liveness_map(&self) -> Ptr<BytecodeLivenessMap> { self.liveness_map.deref() }
}

impl rt::Destroy for BytecodeAnalysis {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeAnalysis) { BytecodeAnalysis::destroy(&*this) }
}

impl BytecodeLoopAssignments {
    pub unsafe fn construct(&self, parameter_count: i32, register_count: i32, zone: Ptr<Zone>) {
        self.m().parameter_count = parameter_count;
        self.m().bit_vector = zone.make_bit_vector(parameter_count.wrapping_add(register_count), zone);
    }

    pub unsafe fn add(&self, r: Register) {
        if r.is_parameter() {
            (*self.bit_vector).add(r.to_parameter_index());
        } else {
            (*self.bit_vector).add(self.parameter_count.wrapping_add(r.index()));
        }
    }

    pub unsafe fn add_list(&self, r: Register, count: u32) {
        rt::dcheck!(!r.is_parameter());
        (*self.bit_vector).add_with_count(self.parameter_count.wrapping_add(r.index()), count as i32);
    }

    pub unsafe fn union_(&self, other: Ptr<Self>) { self.bit_vector.union_(other.bit_vector); }

    // DCHECK_GE(index, 0);
    // DCHECK_LT(index, parameter_count());
    pub unsafe fn contains_parameter(&self, index: i32) -> bool { self.bit_vector.contains(index) }

    // DCHECK_GE(index, 0);
    // DCHECK_LT(index, local_count());
    pub unsafe fn contains_local(&self, index: i32) -> bool {
        self.bit_vector.contains(self.parameter_count.wrapping_add(index))
    }
}

impl ResumeJumpTarget {
    pub unsafe fn construct(&self, suspend_id: i32, target_offset: i32, final_target_offset: i32) {
        self.m().suspend_id = suspend_id;
        self.m().target_offset = target_offset;
        self.m().final_target_offset = final_target_offset;
    }

    /// Create a resume jump target representing an actual resume.
    pub unsafe fn leaf(suspend_id: i32, target_offset: i32) -> Self {
        rt::local!(v = Self::construct(suspend_id, target_offset, target_offset));
        *v
    }

    /// Create a resume jump target at a loop header, which will have another
    /// resume jump after the loop header is crossed.
    pub unsafe fn at_loop_header(loop_header_offset: i32, next: Ptr<Self>) -> Self {
        rt::local!(v = Self::construct(next.suspend_id(), loop_header_offset, next.target_offset()));
        *v
    }
}

pub unsafe fn update_in_liveness_for_out_operand_array_destructure(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
) {
    let r = iterator.get_register_operand(0);
    let reg_count = iterator.get_register_count_operand((0usize + 1) as i32);
    // DCHECK(!r.is_parameter());
    in_liveness.mark_registers_dead(r.index(), reg_count as i32);
}

pub unsafe fn update_in_liveness_for_out_operand<const N: i32, const M: i32>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
) {
    let r = iterator.get_register_operand(N);
    // DCHECK(!r.is_parameter());
    in_liveness.mark_registers_dead(r.index(), M);
}

pub unsafe fn update_in_liveness_for_out_operand_2<const N: i32>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
) {
    let r = iterator.get_register_operand(N);
    if !r.is_parameter() {
        in_liveness.mark_register_dead(r.index());
    }
}

rt::forward!(Ptr<BytecodeLivenessState> as UpdateInLivenessForOutOperand<{ Bytecode::ArrayDestructure as u8 }, { OperandType::RegOutList as u8 }, 0, 0>: update_in_liveness_for_out_operand(in_liveness: Self, iterator: Ptr<BytecodeArrayIterator>) = update_in_liveness_for_out_operand_array_destructure);

impl<const N: u8, const M: usize, const K: i32>
    UpdateInLivenessForOutOperand<N, { OperandType::RegOutPair as u8 }, M, K> for Ptr<BytecodeLivenessState>
{
    #[inline(always)]
    unsafe fn update_in_liveness_for_out_operand(in_liveness: Self, iterator: Ptr<BytecodeArrayIterator>) {
        update_in_liveness_for_out_operand::<K, 2>(in_liveness, iterator)
    }
}

rt::forward!(Ptr<BytecodeLivenessState> as UpdateInLivenessForOutOperand<{ Bytecode::ForInPrepare as u8 }, { OperandType::RegOutTriple as u8 }, 0, 0>: update_in_liveness_for_out_operand(in_liveness: Self, iterator: Ptr<BytecodeArrayIterator>) = update_in_liveness_for_out_operand::<0, 3>);
rt::forward!(Ptr<BytecodeLivenessState> as UpdateInLivenessForOutOperand<{ Bytecode::ForInStep as u8 }, { OperandType::RegInOut as u8 }, 0, 0>: update_in_liveness_for_out_operand(in_liveness: Self, iterator: Ptr<BytecodeArrayIterator>) = update_in_liveness_for_out_operand_2::<0>);

impl<const N: u8, const M: usize, const K: i32> UpdateInLivenessForOutOperand<N, { OperandType::RegOut as u8 }, M, K>
    for Ptr<BytecodeLivenessState>
{
    #[inline(always)]
    unsafe fn update_in_liveness_for_out_operand(in_liveness: Self, iterator: Ptr<BytecodeArrayIterator>) {
        update_in_liveness_for_out_operand_2::<K>(in_liveness, iterator)
    }
}

pub unsafe fn update_in_liveness_for_in_operand<const N: i32>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
) {
    let r = iterator.get_register_operand(N);
    if !r.is_parameter() {
        in_liveness.mark_register_live(r.index());
    }
}

pub unsafe fn update_in_liveness_for_in_operand_reg_list(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
) {
    let r = iterator.get_register_operand(1);
    let reg_count = iterator.get_register_count_operand((1usize + 1) as i32);
    if !r.is_parameter() {
        in_liveness.mark_registers_live(r.index(), reg_count as i32);
        // DCHECK_EQ(reg_count, 1);
    }
}

pub unsafe fn update_in_liveness_for_in_operand_reg_pair(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
) {
    let r = iterator.get_register_operand(2);
    // DCHECK(!r.is_parameter());
    in_liveness.mark_registers_live(r.index(), 2);
}

impl<const N: u8, const M: usize, const K: i32> UpdateInLivenessForInOperand<N, { OperandType::Reg as u8 }, M, K>
    for Ptr<BytecodeLivenessState>
{
    #[inline(always)]
    unsafe fn update_in_liveness_for_in_operand(in_liveness: Self, iterator: Ptr<BytecodeArrayIterator>) {
        update_in_liveness_for_in_operand::<K>(in_liveness, iterator)
    }
}

rt::forward!(Ptr<BytecodeLivenessState> as UpdateInLivenessForInOperand<{ Bytecode::ForInStep as u8 }, { OperandType::RegInOut as u8 }, 0, 0>: update_in_liveness_for_in_operand(in_liveness: Self, iterator: Ptr<BytecodeArrayIterator>) = update_in_liveness_for_in_operand::<0>);

impl<const N: u8> UpdateInLivenessForInOperand<N, { OperandType::RegList as u8 }, 1, 0> for Ptr<BytecodeLivenessState> {
    #[inline(always)]
    unsafe fn update_in_liveness_for_in_operand(in_liveness: Self, iterator: Ptr<BytecodeArrayIterator>) {
        update_in_liveness_for_in_operand_reg_list(in_liveness, iterator)
    }
}

rt::forward!(Ptr<BytecodeLivenessState> as UpdateInLivenessForInOperand<{ Bytecode::ForInNext as u8 }, { OperandType::RegPair as u8 }, 2, 0>: update_in_liveness_for_in_operand(in_liveness: Self, iterator: Ptr<BytecodeArrayIterator>) = update_in_liveness_for_in_operand_reg_pair);

pub trait UpdateInLivenessForOutOperand<const BYTECODE: u8, const OPERAND_TYPE: u8, const I: usize, const N: i32>:
    Sized
{
    unsafe fn update_in_liveness_for_out_operand(
        in_liveness: Ptr<BytecodeLivenessState>,
        iterator: Ptr<BytecodeArrayIterator>,
    );
}

pub trait UpdateInLivenessForInOperand<const BYTECODE: u8, const OPERAND_TYPE: u8, const I: usize, const N: i32>:
    Sized
{
    unsafe fn update_in_liveness_for_in_operand(
        in_liveness: Ptr<BytecodeLivenessState>,
        iterator: Ptr<BytecodeArrayIterator>,
    );
}

pub unsafe fn update_in_liveness_with_usize_bytecode_array_iterator_read_write_accumulator<T: Copy>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
    p3: T,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    in_liveness.mark_accumulator_dead();
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    in_liveness.mark_accumulator_live();
    update_in_liveness_for_in_operand::<0>(in_liveness, iterator);
}

pub unsafe fn update_in_liveness_with_usize_read_write_accumulator<T: Copy>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
    p3: T,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    in_liveness.mark_accumulator_dead();
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    in_liveness.mark_accumulator_live();
}

pub unsafe fn update_in_liveness_with_usize_bytecode_array_iterator<
    const BYTECODE: u8,
    const OPERAND_TYPES0: u8,
    T: Copy,
>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
    p3: T,
) where
    Ptr<BytecodeLivenessState>: UpdateInLivenessForOutOperand<BYTECODE, OPERAND_TYPES0, 0, 0>,
{
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    <Ptr<BytecodeLivenessState> as UpdateInLivenessForOutOperand<BYTECODE, OPERAND_TYPES0, 0, 0>>::update_in_liveness_for_out_operand(in_liveness, iterator);
    in_liveness.mark_accumulator_live();
}

pub unsafe fn update_in_liveness_with_usize_write_accumulator_2<
    const BYTECODE: u8,
    T: Copy,
    const N: u8,
    const M: usize,
    const K: i32,
>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
    p3: T,
) where
    Ptr<BytecodeLivenessState>: UpdateInLivenessForInOperand<BYTECODE, N, M, K>,
{
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    in_liveness.mark_accumulator_dead();
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    update_in_liveness_for_in_operand::<0>(in_liveness, iterator);
    <Ptr<BytecodeLivenessState> as UpdateInLivenessForInOperand<BYTECODE, N, M, K>>::update_in_liveness_for_in_operand(
        in_liveness,
        iterator,
    );
}

pub unsafe fn update_in_liveness_with_usize_bytecode_array_iterator_write_accumulator<
    const BYTECODE: u8,
    T: Copy,
    const N: u8,
    const M: usize,
>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
    p3: T,
) where
    Ptr<BytecodeLivenessState>: UpdateInLivenessForInOperand<BYTECODE, N, M, 0>,
{
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    in_liveness.mark_accumulator_dead();
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    <Ptr<BytecodeLivenessState> as UpdateInLivenessForInOperand<BYTECODE, N, M, 0>>::update_in_liveness_for_in_operand(
        in_liveness,
        iterator,
    );
}

pub unsafe fn update_in_liveness_with_usize_feedback_slot<const BYTECODE: u8, const OPERAND_TYPES2: u8, const N: i32>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
    p3: integer_sequence_4<usize>,
) where
    Ptr<BytecodeLivenessState>: UpdateInLivenessForInOperand<BYTECODE, OPERAND_TYPES2, 2, N>,
{
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    in_liveness.mark_accumulator_dead();
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    update_in_liveness_for_in_operand::<0>(in_liveness, iterator);
    update_in_liveness_for_in_operand::<1>(in_liveness, iterator);
    <Ptr<BytecodeLivenessState> as UpdateInLivenessForInOperand<BYTECODE, OPERAND_TYPES2, 2, N>>::update_in_liveness_for_in_operand(in_liveness, iterator);
}

pub unsafe fn update_in_liveness_with_usize_reg_call_property2(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
    p3: integer_sequence_5<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    in_liveness.mark_accumulator_dead();
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    update_in_liveness_for_in_operand::<0>(in_liveness, iterator);
    update_in_liveness_for_in_operand::<1>(in_liveness, iterator);
    update_in_liveness_for_in_operand::<2>(in_liveness, iterator);
    update_in_liveness_for_in_operand::<3>(in_liveness, iterator);
}

pub unsafe fn update_in_liveness_with_usize_bytecode_array_iterator_2<
    const BYTECODE: u8,
    T: Copy,
    const N: u8,
    const M: usize,
    const K: i32,
    const L: u8,
    const N2: usize,
>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
    p3: T,
) where
    Ptr<BytecodeLivenessState>:
        UpdateInLivenessForOutOperand<BYTECODE, N, M, K> + UpdateInLivenessForInOperand<BYTECODE, L, N2, 0>,
{
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    <Ptr<BytecodeLivenessState> as UpdateInLivenessForOutOperand<BYTECODE, N, M, K>>::update_in_liveness_for_out_operand(in_liveness, iterator);
    <Ptr<BytecodeLivenessState> as UpdateInLivenessForInOperand<BYTECODE, L, N2, 0>>::update_in_liveness_for_in_operand(
        in_liveness,
        iterator,
    );
}

pub unsafe fn update_in_liveness_with_usize_bytecode_liveness_state<
    const BYTECODE: u8,
    const OPERAND_TYPES1: u8,
    T: Copy,
    const N: i32,
    const M: usize,
    const K: i32,
>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
    p3: T,
) where
    Ptr<BytecodeLivenessState>: UpdateInLivenessForInOperand<BYTECODE, OPERAND_TYPES1, M, K>,
{
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    in_liveness.mark_accumulator_dead();
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    in_liveness.mark_accumulator_live();
    update_in_liveness_for_in_operand::<N>(in_liveness, iterator);
    <Ptr<BytecodeLivenessState> as UpdateInLivenessForInOperand<BYTECODE, OPERAND_TYPES1, M, K>>::update_in_liveness_for_in_operand(in_liveness, iterator);
}

pub unsafe fn update_in_liveness_with_usize_write_accumulator<T: Copy>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
    p3: T,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    in_liveness.mark_accumulator_dead();
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
}

pub unsafe fn update_in_liveness_with_usize_read_write_accumulator_2<
    T: Copy,
    const N: i32,
    const M: i32,
    const K: i32,
>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
    p3: T,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    in_liveness.mark_accumulator_dead();
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    in_liveness.mark_accumulator_live();
    update_in_liveness_for_in_operand::<N>(in_liveness, iterator);
    update_in_liveness_for_in_operand::<M>(in_liveness, iterator);
    update_in_liveness_for_in_operand::<K>(in_liveness, iterator);
}

pub unsafe fn update_in_liveness_with_usize_reg_debug_break4(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
    p3: integer_sequence_4<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    in_liveness.mark_accumulator_dead();
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    in_liveness.mark_accumulator_live();
    update_in_liveness_for_in_operand::<0>(in_liveness, iterator);
    update_in_liveness_for_in_operand::<1>(in_liveness, iterator);
    update_in_liveness_for_in_operand::<2>(in_liveness, iterator);
    update_in_liveness_for_in_operand::<3>(in_liveness, iterator);
}

pub unsafe fn update_in_liveness_with_usize_2<T: Copy, const N: i32>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
    p3: T,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    in_liveness.mark_accumulator_live();
    update_in_liveness_for_in_operand::<0>(in_liveness, iterator);
    update_in_liveness_for_in_operand::<N>(in_liveness, iterator);
}

pub unsafe fn update_in_liveness_with_usize_3(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
    p3: integer_sequence_3<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    in_liveness.mark_accumulator_live();
    update_in_liveness_for_in_operand::<0>(in_liveness, iterator);
}

pub unsafe fn update_in_liveness_with_usize_3_reg_out_pair(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
    p3: integer_sequence_3<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    update_in_liveness_for_out_operand::<2, 2>(in_liveness, iterator);
    update_in_liveness_for_in_operand::<0>(in_liveness, iterator);
    update_in_liveness_for_in_operand::<1>(in_liveness, iterator);
}

pub unsafe fn update_in_liveness_with_usize<T: Copy>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
    p3: T,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    in_liveness.mark_accumulator_live();
}

pub unsafe fn update_in_liveness_with_usize_3_reg(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
    p3: integer_sequence_3<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    update_in_liveness_for_in_operand::<1>(in_liveness, iterator);
    update_in_liveness_for_in_operand::<2>(in_liveness, iterator);
}

pub unsafe fn update_in_liveness_with_usize_bytecode_array_iterator_none<T: Copy>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
    p3: T,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    update_in_liveness_for_in_operand::<0>(in_liveness, iterator);
}

pub unsafe fn update_in_liveness_with_usize_3_reg_count(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
    p3: integer_sequence_3<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // The generator object has to be live.
    let generator_reg = iterator.get_register_operand(0);
    // DCHECK(!generator_reg.is_parameter());
    in_liveness.mark_register_live(generator_reg.index());
}

pub unsafe fn update_in_liveness_with_usize_read_accumulator_write_short_star<const BYTECODE: u8>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
    p3: integer_sequence<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    in_liveness.mark_register_dead(Register::from_short_star(Bytecode::from_raw(BYTECODE)).index());
    in_liveness.mark_accumulator_live();
}

pub unsafe fn update_in_liveness_with_usize_u_imm(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
    p3: integer_sequence_4<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // The generator object has to be live.
    let generator_reg = iterator.get_register_operand(0);
    // DCHECK(!generator_reg.is_parameter());
    in_liveness.mark_register_live(generator_reg.index());
    // Suspend additionally reads and returns the accumulator
    // DCHECK(Bytecodes::reads_accumulator(bytecode));
    in_liveness.mark_accumulator_live();
}

impl<const BYTECODE: u8, const OPERAND_TYPES2: u8, const N: i32>
    UpdateInLiveness<
        BYTECODE,
        { implicit_register_use::WRITE_ACCUMULATOR },
        { OperandType::Reg as u8 },
        OPERAND_TYPES2,
        { OperandType::FeedbackSlot as u8 },
        N,
    > for Ptr<BytecodeLivenessState>
where
    Self: UpdateInLivenessForInOperand<BYTECODE, OPERAND_TYPES2, 2, N>,
{
    #[inline(always)]
    unsafe fn update_in_liveness(
        in_liveness: Self,
        iterator: Ptr<BytecodeArrayIterator>,
        p3: integer_sequence_4<usize>,
    ) {
        update_in_liveness_with_usize_feedback_slot::<BYTECODE, OPERAND_TYPES2, N>(in_liveness, iterator, p3)
    }
}

rt::forward!(Ptr<BytecodeLivenessState> as UpdateInLiveness<{ Bytecode::DebugBreak4 as u8 }, { implicit_register_use::READ_WRITE_ACCUMULATOR }, { OperandType::Reg as u8 }, { OperandType::Reg as u8 }, { OperandType::Reg as u8 }, 0>: update_in_liveness(in_liveness: Self, iterator: Ptr<BytecodeArrayIterator>, p3: integer_sequence_4<usize>) = update_in_liveness_with_usize_reg_debug_break4);
rt::forward!(Ptr<BytecodeLivenessState> as UpdateInLiveness_2<{ Bytecode::FindNonDefaultConstructorOrConstruct as u8 }, { implicit_register_use::NONE }, { OperandType::Reg as u8 }, { OperandType::RegOutPair as u8 }>: update_in_liveness(in_liveness: Self, iterator: Ptr<BytecodeArrayIterator>, p3: integer_sequence_3<usize>) = update_in_liveness_with_usize_3_reg_out_pair);
rt::forward!(Ptr<BytecodeLivenessState> as UpdateInLiveness_2<{ Bytecode::ResumeGenerator as u8 }, { implicit_register_use::WRITE_ACCUMULATOR }, { OperandType::RegOutList as u8 }, { OperandType::RegCount as u8 }>: update_in_liveness(in_liveness: Self, iterator: Ptr<BytecodeArrayIterator>, p3: integer_sequence_3<usize>) = update_in_liveness_with_usize_3_reg_count);
rt::forward!(Ptr<BytecodeLivenessState> as UpdateInLiveness<{ Bytecode::SuspendGenerator as u8 }, { implicit_register_use::READ_ACCUMULATOR }, { OperandType::RegList as u8 }, { OperandType::RegCount as u8 }, { OperandType::UImm as u8 }, 0>: update_in_liveness(in_liveness: Self, iterator: Ptr<BytecodeArrayIterator>, p3: integer_sequence_4<usize>) = update_in_liveness_with_usize_u_imm);

pub trait UpdateInLiveness<
    const BYTECODE: u8,
    const IMPLICIT_REGISTER_USE: u8,
    const OPERAND_TYPES1: u8,
    const OPERAND_TYPES2: u8,
    const OPERAND_TYPES3: u8,
    const N: i32,
>: Sized
{
    unsafe fn update_in_liveness(
        in_liveness: Ptr<BytecodeLivenessState>,
        iterator: Ptr<BytecodeArrayIterator>,
        p3: integer_sequence_4<usize>,
    );
}

pub trait UpdateInLiveness_2<
    const BYTECODE: u8,
    const IMPLICIT_REGISTER_USE: u8,
    const OPERAND_TYPES1: u8,
    const OPERAND_TYPES2: u8,
>: Sized
{
    unsafe fn update_in_liveness(
        in_liveness: Ptr<BytecodeLivenessState>,
        iterator: Ptr<BytecodeArrayIterator>,
        p3: integer_sequence_3<usize>,
    );
}

pub unsafe fn update_in_liveness_read_write_accumulator_bytecode_liveness_state<T: Copy>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
) {
    update_in_liveness_with_usize_bytecode_array_iterator_read_write_accumulator::<T>(
        in_liveness,
        iterator,
        rt::zeroed::<T>(),
    );
}

pub unsafe fn update_in_liveness_read_write_accumulator_bytecode_array_iterator<T: Copy>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
) {
    update_in_liveness_with_usize_read_write_accumulator::<T>(in_liveness, iterator, rt::zeroed::<T>());
}

pub unsafe fn update_in_liveness_2<const BYTECODE: u8, const OPERAND_TYPES0: u8, T: Copy>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
) where
    Ptr<BytecodeLivenessState>: UpdateInLivenessForOutOperand<BYTECODE, OPERAND_TYPES0, 0, 0>,
{
    update_in_liveness_with_usize_bytecode_array_iterator::<BYTECODE, OPERAND_TYPES0, T>(
        in_liveness,
        iterator,
        rt::zeroed::<T>(),
    );
}

pub unsafe fn update_in_liveness_write_accumulator<
    const BYTECODE: u8,
    T: Copy,
    const N: u8,
    const M: usize,
    const K: i32,
>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
) where
    Ptr<BytecodeLivenessState>: UpdateInLivenessForInOperand<BYTECODE, N, M, K>,
{
    update_in_liveness_with_usize_write_accumulator_2::<BYTECODE, T, N, M, K>(in_liveness, iterator, rt::zeroed::<T>());
}

pub unsafe fn update_in_liveness_write_accumulator_bytecode_liveness_state<
    const BYTECODE: u8,
    T: Copy,
    const N: u8,
    const M: usize,
>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
) where
    Ptr<BytecodeLivenessState>: UpdateInLivenessForInOperand<BYTECODE, N, M, 0>,
{
    update_in_liveness_with_usize_bytecode_array_iterator_write_accumulator::<BYTECODE, T, N, M>(
        in_liveness,
        iterator,
        rt::zeroed::<T>(),
    );
}

pub unsafe fn update_in_liveness_reg<
    const BYTECODE: u8,
    const IMPLICIT_REGISTER_USE: u8,
    const OPERAND_TYPES1: u8,
    const OPERAND_TYPES2: u8,
    const OPERAND_TYPES3: u8,
    const N: i32,
>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
) where
    Ptr<BytecodeLivenessState>:
        UpdateInLiveness<BYTECODE, IMPLICIT_REGISTER_USE, OPERAND_TYPES1, OPERAND_TYPES2, OPERAND_TYPES3, N>,
{
    <Ptr<BytecodeLivenessState> as UpdateInLiveness<
        BYTECODE,
        IMPLICIT_REGISTER_USE,
        OPERAND_TYPES1,
        OPERAND_TYPES2,
        OPERAND_TYPES3,
        N,
    >>::update_in_liveness(in_liveness, iterator, rt::zeroed!(integer_sequence_4<usize>));
}

pub unsafe fn update_in_liveness_write_accumulator_reg(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
) {
    update_in_liveness_with_usize_reg_call_property2(in_liveness, iterator, rt::zeroed!(integer_sequence_5<usize>));
}

pub unsafe fn update_in_liveness_3<
    const BYTECODE: u8,
    T: Copy,
    const N: u8,
    const M: usize,
    const K: i32,
    const L: u8,
    const N2: usize,
>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
) where
    Ptr<BytecodeLivenessState>:
        UpdateInLivenessForOutOperand<BYTECODE, N, M, K> + UpdateInLivenessForInOperand<BYTECODE, L, N2, 0>,
{
    update_in_liveness_with_usize_bytecode_array_iterator_2::<BYTECODE, T, N, M, K, L, N2>(
        in_liveness,
        iterator,
        rt::zeroed::<T>(),
    );
}

pub unsafe fn update_in_liveness_read_write_accumulator<
    const BYTECODE: u8,
    const OPERAND_TYPES1: u8,
    T: Copy,
    const N: i32,
    const M: usize,
    const K: i32,
>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
) where
    Ptr<BytecodeLivenessState>: UpdateInLivenessForInOperand<BYTECODE, OPERAND_TYPES1, M, K>,
{
    update_in_liveness_with_usize_bytecode_liveness_state::<BYTECODE, OPERAND_TYPES1, T, N, M, K>(
        in_liveness,
        iterator,
        rt::zeroed::<T>(),
    );
}

pub unsafe fn update_in_liveness_write_accumulator_bytecode_array_iterator<T: Copy>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
) {
    update_in_liveness_with_usize_write_accumulator::<T>(in_liveness, iterator, rt::zeroed::<T>());
}

pub unsafe fn update_in_liveness_read_write_accumulator_reg<T: Copy, const N: i32, const M: i32, const K: i32>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
) {
    update_in_liveness_with_usize_read_write_accumulator_2::<T, N, M, K>(in_liveness, iterator, rt::zeroed::<T>());
}

pub unsafe fn update_in_liveness_reg_bytecode_liveness_state<T: Copy, const N: i32>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
) {
    update_in_liveness_with_usize_2::<T, N>(in_liveness, iterator, rt::zeroed::<T>());
}

pub unsafe fn update_in_liveness_reg_bytecode_liveness_state_2(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
) {
    update_in_liveness_with_usize_3(in_liveness, iterator, rt::zeroed!(integer_sequence_3<usize>));
}

pub unsafe fn update_in_liveness_reg_bytecode_liveness_state_3<
    const BYTECODE: u8,
    const IMPLICIT_REGISTER_USE: u8,
    const OPERAND_TYPES1: u8,
    const OPERAND_TYPES2: u8,
>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
) where
    Ptr<BytecodeLivenessState>: UpdateInLiveness_2<BYTECODE, IMPLICIT_REGISTER_USE, OPERAND_TYPES1, OPERAND_TYPES2>,
{
    <Ptr<BytecodeLivenessState> as UpdateInLiveness_2<
        BYTECODE,
        IMPLICIT_REGISTER_USE,
        OPERAND_TYPES1,
        OPERAND_TYPES2,
    >>::update_in_liveness(in_liveness, iterator, rt::zeroed!(integer_sequence_3<usize>));
}

pub unsafe fn update_in_liveness<T: Copy>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
) {
    update_in_liveness_with_usize::<T>(in_liveness, iterator, rt::zeroed::<T>());
}

pub unsafe fn update_in_liveness_none(in_liveness: Ptr<BytecodeLivenessState>, iterator: Ptr<BytecodeArrayIterator>) {
    update_in_liveness_with_usize_3_reg(in_liveness, iterator, rt::zeroed!(integer_sequence_3<usize>));
}

pub unsafe fn update_in_liveness_none_reg<T: Copy>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
) {
    update_in_liveness_with_usize_bytecode_array_iterator_none::<T>(in_liveness, iterator, rt::zeroed::<T>());
}

pub unsafe fn update_in_liveness_read_accumulator_write_short_star<const BYTECODE: u8>(
    in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
) {
    update_in_liveness_with_usize_read_accumulator_write_short_star::<BYTECODE>(
        in_liveness,
        iterator,
        rt::zeroed!(integer_sequence<usize>),
    );
}

pub unsafe fn ensure_out_liveness_is_not_alias_no_is_first_update(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<BytecodeLivenessState>,
    zone: Ptr<Zone>,
) {
    // We should have copied the next bytecode's in liveness already in the
    // first pass, so on subsequent passes this should already not be an alias.
    // DCHECK_NE(liveness.out, next_bytecode_in_liveness);
}

pub unsafe fn ensure_out_liveness_is_not_alias_is_first_update(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<BytecodeLivenessState>,
    zone: Ptr<Zone>,
) {
    if liveness.out == next_bytecode_in_liveness {
        // If the out-liveness is aliasing the next bytecode's in-liveness,
        // reallocate it and copy the data to the newly allocated state.
        liveness.m().out = zone.make_bytecode_liveness_state_bytecode_liveness_state(next_bytecode_in_liveness, zone);
    }
}

pub unsafe fn update_out_liveness<const BYTECODE: u8>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) {
    // On subsequent updates, only update out-liveness manually if it isn't
    // already aliasing the next bytecode's in-liveness.
    if liveness.out == next_bytecode_in_liveness {
        return;
    }
    // Special case Suspend and Resume to just pass through liveness.
    if BYTECODE == Bytecode::SuspendGenerator as u8 || BYTECODE == Bytecode::ResumeGenerator as u8 {
        // DCHECK_NOT_NULL(next_bytecode_in_liveness);
        liveness.out.union_(next_bytecode_in_liveness);
        return;
    }
    // Special case switch_on_generator_state to ignore resume liveness, since that's
    // a pass through. Instead, just consider the fallthrough live, plus the
    // generator register itself for the resumes.
    if BYTECODE == Bytecode::SwitchOnGeneratorState as u8 {
        // DCHECK_NOT_NULL(next_bytecode_in_liveness);
        liveness.out.union_(next_bytecode_in_liveness);
        return;
    }
    // Update from next bytecode (unless there isn't one or this is an
    // unconditional jump).
    if !next_bytecode_in_liveness.is_null()
        && !Bytecodes::is_unconditional_jump(Bytecode::from_raw(BYTECODE))
        && !Bytecodes::returns(Bytecode::from_raw(BYTECODE))
        && !Bytecodes::unconditionally_throws(Bytecode::from_raw(BYTECODE))
    {
        liveness.out.union_(next_bytecode_in_liveness);
    }
    // DCHECK_NOT_NULL(liveness.out);
    // Update from jump target (if any). Skip loops, we update these manually in
    // the liveness iterations.
    if Bytecodes::is_forward_jump(Bytecode::from_raw(BYTECODE)) {
        let target_offset = iterator.get_jump_target_offset();
        ensure_out_liveness_is_not_alias_no_is_first_update(liveness, next_bytecode_in_liveness, zone);
        liveness.out.union_(liveness_map.get_in_liveness(target_offset));
    } else if Bytecodes::is_switch(Bytecode::from_raw(BYTECODE)) {
        ensure_out_liveness_is_not_alias_no_is_first_update(liveness, next_bytecode_in_liveness, zone);
        let range = iterator.get_jump_table_target_offsets();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end.p()) {
            let entry = begin.deref();
            liveness.out.union_(liveness_map.get_in_liveness(entry.target_offset));
            begin.inc();
        }
    }
    // Update from exception handler (if any).
    if !Bytecodes::is_without_external_side_effects(Bytecode::from_raw(BYTECODE)) {
        // TODO(leszeks): We should look up this range only once per entry.
        rt::local!(table = HandlerTable::construct_from_bytecode_array(bytecode_array.deref()));
        let handler_index = table.lookup_handler_index_for_range(iterator.current_offset());
        if handler_index != HandlerTable::NO_HANDLER_FOUND {
            let index = handler_index as u32;
            ensure_out_liveness_is_not_alias_no_is_first_update(liveness, next_bytecode_in_liveness, zone);
            let was_accumulator_live = liveness.out.accumulator_is_live();
            liveness.out.union_({
                let a = table.get_range_handler(index);
                liveness_map.get_in_liveness(a)
            });
            liveness.out.mark_register_live(table.get_range_data(index));
            if !was_accumulator_live {
                // The accumulator is reset to the exception on entry into a handler,
                // and so shouldn't be considered live coming out of this bytecode just
                // because it's live coming into the handler. So, kill the accumulator
                // if the handler is the only thing that made it live.
                liveness.out.mark_accumulator_dead();
                // TODO(leszeks): Ideally the accumulator wouldn't be considered live at
                // the start of the handler, but looking up if the current bytecode is
                // the start of a handler is not free, so we should only do it if we
                // decide it's necessary.
            }
        }
    }
}

pub unsafe fn update_out_liveness_is_first_update<const BYTECODE: u8>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) {
    // On subsequent updates, only update out-liveness manually if it isn't
    // already aliasing the next bytecode's in-liveness.
    // Special case Suspend and Resume to just pass through liveness.
    if BYTECODE == Bytecode::SuspendGenerator as u8 || BYTECODE == Bytecode::ResumeGenerator as u8 {
        // DCHECK_NOT_NULL(next_bytecode_in_liveness);
        liveness.m().out = next_bytecode_in_liveness;
        return;
    }
    // Special case switch_on_generator_state to ignore resume liveness, since that's
    // a pass through. Instead, just consider the fallthrough live, plus the
    // generator register itself for the resumes.
    if BYTECODE == Bytecode::SwitchOnGeneratorState as u8 {
        // DCHECK_NOT_NULL(next_bytecode_in_liveness);
        // The generator register won't be live in the fallthrough, so copy the
        // liveness and make it live here.
        let generator_reg = iterator.get_register_operand(0);
        // DCHECK(!generator_reg.is_parameter());
        // DCHECK(!next_bytecode_in_liveness->register_is_live(generator_reg.index()));
        liveness.m().out = zone.make_bytecode_liveness_state_bytecode_liveness_state(next_bytecode_in_liveness, zone);
        liveness.out.mark_register_live(generator_reg.index());
        return;
    }
    // Update from next bytecode (unless there isn't one or this is an
    // unconditional jump).
    if !next_bytecode_in_liveness.is_null()
        && !Bytecodes::is_unconditional_jump(Bytecode::from_raw(BYTECODE))
        && !Bytecodes::returns(Bytecode::from_raw(BYTECODE))
        && !Bytecodes::unconditionally_throws(Bytecode::from_raw(BYTECODE))
    {
        // On first update, we can assume that this out-liveness is the same as
        // the next liveness, and can directly alias it -- we'll allocate a new
        // one using ensure_out_liveness_is_not_alias if it needs to be mutated.
        // DCHECK_NULL(liveness.out);
        liveness.m().out = next_bytecode_in_liveness;
    } else {
        // Otherwise, on the first allocation we need to make sure that there is an
        // allocated out liveness.
        // DCHECK_NULL(liveness.out);
        liveness.m().out = zone.make_bytecode_liveness_state_i32(bytecode_array.register_count(), zone);
    }
    // DCHECK_NOT_NULL(liveness.out);
    // Update from jump target (if any). Skip loops, we update these manually in
    // the liveness iterations.
    if Bytecodes::is_forward_jump(Bytecode::from_raw(BYTECODE)) {
        let target_offset = iterator.get_jump_target_offset();
        ensure_out_liveness_is_not_alias_is_first_update(liveness, next_bytecode_in_liveness, zone);
        liveness.out.union_(liveness_map.get_in_liveness(target_offset));
    } else if Bytecodes::is_switch(Bytecode::from_raw(BYTECODE)) {
        ensure_out_liveness_is_not_alias_is_first_update(liveness, next_bytecode_in_liveness, zone);
        let range = iterator.get_jump_table_target_offsets();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end.p()) {
            let entry = begin.deref();
            liveness.out.union_(liveness_map.get_in_liveness(entry.target_offset));
            begin.inc();
        }
    }
    // Update from exception handler (if any).
    if !Bytecodes::is_without_external_side_effects(Bytecode::from_raw(BYTECODE)) {
        // TODO(leszeks): We should look up this range only once per entry.
        rt::local!(table = HandlerTable::construct_from_bytecode_array(bytecode_array.deref()));
        let handler_index = table.lookup_handler_index_for_range(iterator.current_offset());
        if handler_index != HandlerTable::NO_HANDLER_FOUND {
            let index = handler_index as u32;
            ensure_out_liveness_is_not_alias_is_first_update(liveness, next_bytecode_in_liveness, zone);
            let was_accumulator_live = liveness.out.accumulator_is_live();
            liveness.out.union_({
                let a = table.get_range_handler(index);
                liveness_map.get_in_liveness(a)
            });
            liveness.out.mark_register_live(table.get_range_data(index));
            if !was_accumulator_live {
                // The accumulator is reset to the exception on entry into a handler,
                // and so shouldn't be considered live coming out of this bytecode just
                // because it's live coming into the handler. So, kill the accumulator
                // if the handler is the only thing that made it live.
                liveness.out.mark_accumulator_dead();
                // TODO(leszeks): Ideally the accumulator wouldn't be considered live at
                // the start of the handler, but looking up if the current bytecode is
                // the start of a handler is not free, so we should only do it if we
                // decide it's necessary.
            }
        }
    }
}

pub unsafe fn update_out_liveness_bytecode(
    bytecode: Bytecode,
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<BytecodeLivenessState>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) {
    match bytecode {
        Bytecode::Wide => {
            update_out_liveness::<{ Bytecode::Wide as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ExtraWide => {
            update_out_liveness::<{ Bytecode::ExtraWide as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::DebugBreakWide => {
            update_out_liveness::<{ Bytecode::DebugBreakWide as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::DebugBreakExtraWide => {
            update_out_liveness::<{ Bytecode::DebugBreakExtraWide as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::DebugBreak0 => {
            update_out_liveness::<{ Bytecode::DebugBreak0 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::DebugBreak1 => {
            update_out_liveness::<{ Bytecode::DebugBreak1 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::DebugBreak2 => {
            update_out_liveness::<{ Bytecode::DebugBreak2 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::DebugBreak3 => {
            update_out_liveness::<{ Bytecode::DebugBreak3 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::DebugBreak4 => {
            update_out_liveness::<{ Bytecode::DebugBreak4 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::DebugBreak5 => {
            update_out_liveness::<{ Bytecode::DebugBreak5 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::DebugBreak6 => {
            update_out_liveness::<{ Bytecode::DebugBreak6 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Ldar => {
            update_out_liveness::<{ Bytecode::Ldar as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaZero => {
            update_out_liveness::<{ Bytecode::LdaZero as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaSmi => {
            update_out_liveness::<{ Bytecode::LdaSmi as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaUndefined => {
            update_out_liveness::<{ Bytecode::LdaUndefined as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaNull => {
            update_out_liveness::<{ Bytecode::LdaNull as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaTheHole => {
            update_out_liveness::<{ Bytecode::LdaTheHole as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaTdzHole => {
            update_out_liveness::<{ Bytecode::LdaTdzHole as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaTrue => {
            update_out_liveness::<{ Bytecode::LdaTrue as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaFalse => {
            update_out_liveness::<{ Bytecode::LdaFalse as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaConstant => {
            update_out_liveness::<{ Bytecode::LdaConstant as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaContextSlotNoCell => {
            update_out_liveness::<{ Bytecode::LdaContextSlotNoCell as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaContextSlot => {
            update_out_liveness::<{ Bytecode::LdaContextSlot as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaImmutableContextSlot => {
            update_out_liveness::<{ Bytecode::LdaImmutableContextSlot as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaCurrentContextSlotNoCell => {
            update_out_liveness::<{ Bytecode::LdaCurrentContextSlotNoCell as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaCurrentContextSlot => {
            update_out_liveness::<{ Bytecode::LdaCurrentContextSlot as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaImmutableCurrentContextSlot => {
            update_out_liveness::<{ Bytecode::LdaImmutableCurrentContextSlot as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Star => {
            update_out_liveness::<{ Bytecode::Star as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Mov => {
            update_out_liveness::<{ Bytecode::Mov as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::PushContext => {
            update_out_liveness::<{ Bytecode::PushContext as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::PopContext => {
            update_out_liveness::<{ Bytecode::PopContext as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::TestReferenceEqual => {
            update_out_liveness::<{ Bytecode::TestReferenceEqual as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::TestUndetectable => {
            update_out_liveness::<{ Bytecode::TestUndetectable as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::TestNull => {
            update_out_liveness::<{ Bytecode::TestNull as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::TestUndefined => {
            update_out_liveness::<{ Bytecode::TestUndefined as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::TestTypeOf => {
            update_out_liveness::<{ Bytecode::TestTypeOf as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaGlobal => {
            update_out_liveness::<{ Bytecode::LdaGlobal as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaGlobalInsideTypeof => {
            update_out_liveness::<{ Bytecode::LdaGlobalInsideTypeof as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::StaGlobal => {
            update_out_liveness::<{ Bytecode::StaGlobal as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::StaContextSlotNoCell => {
            update_out_liveness::<{ Bytecode::StaContextSlotNoCell as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::StaCurrentContextSlotNoCell => {
            update_out_liveness::<{ Bytecode::StaCurrentContextSlotNoCell as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::StaContextSlot => {
            update_out_liveness::<{ Bytecode::StaContextSlot as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::StaCurrentContextSlot => {
            update_out_liveness::<{ Bytecode::StaCurrentContextSlot as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaLookupSlot => {
            update_out_liveness::<{ Bytecode::LdaLookupSlot as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaLookupContextSlotNoCell => {
            update_out_liveness::<{ Bytecode::LdaLookupContextSlotNoCell as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaLookupContextSlot => {
            update_out_liveness::<{ Bytecode::LdaLookupContextSlot as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaLookupGlobalSlot => {
            update_out_liveness::<{ Bytecode::LdaLookupGlobalSlot as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaLookupSlotInsideTypeof => {
            update_out_liveness::<{ Bytecode::LdaLookupSlotInsideTypeof as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaLookupContextSlotNoCellInsideTypeof => {
            update_out_liveness::<{ Bytecode::LdaLookupContextSlotNoCellInsideTypeof as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaLookupContextSlotInsideTypeof => {
            update_out_liveness::<{ Bytecode::LdaLookupContextSlotInsideTypeof as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaLookupGlobalSlotInsideTypeof => {
            update_out_liveness::<{ Bytecode::LdaLookupGlobalSlotInsideTypeof as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::StaLookupSlot => {
            update_out_liveness::<{ Bytecode::StaLookupSlot as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::GetNamedProperty => {
            update_out_liveness::<{ Bytecode::GetNamedProperty as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::GetNamedPropertyFromSuper => {
            update_out_liveness::<{ Bytecode::GetNamedPropertyFromSuper as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::GetKeyedProperty => {
            update_out_liveness::<{ Bytecode::GetKeyedProperty as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::GetEnumeratedKeyedProperty => {
            update_out_liveness::<{ Bytecode::GetEnumeratedKeyedProperty as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::GetPrivateField => {
            update_out_liveness::<{ Bytecode::GetPrivateField as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaModuleVariable => {
            update_out_liveness::<{ Bytecode::LdaModuleVariable as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::StaModuleVariable => {
            update_out_liveness::<{ Bytecode::StaModuleVariable as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::SetNamedProperty => {
            update_out_liveness::<{ Bytecode::SetNamedProperty as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::DefineNamedOwnProperty => {
            update_out_liveness::<{ Bytecode::DefineNamedOwnProperty as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::DefineNamedOwnPropertyInLiteral => {
            update_out_liveness::<{ Bytecode::DefineNamedOwnPropertyInLiteral as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::SetKeyedProperty => {
            update_out_liveness::<{ Bytecode::SetKeyedProperty as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::DefineKeyedOwnProperty => {
            update_out_liveness::<{ Bytecode::DefineKeyedOwnProperty as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::StaInArrayLiteral => {
            update_out_liveness::<{ Bytecode::StaInArrayLiteral as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::DefineKeyedOwnPropertyInLiteral => {
            update_out_liveness::<{ Bytecode::DefineKeyedOwnPropertyInLiteral as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::SetPrototypeProperties => {
            update_out_liveness::<{ Bytecode::SetPrototypeProperties as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::SetPrivateField => {
            update_out_liveness::<{ Bytecode::SetPrivateField as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Add => {
            update_out_liveness::<{ Bytecode::Add as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Sub => {
            update_out_liveness::<{ Bytecode::Sub as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Mul => {
            update_out_liveness::<{ Bytecode::Mul as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Div => {
            update_out_liveness::<{ Bytecode::Div as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Mod => {
            update_out_liveness::<{ Bytecode::Mod as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Exp => {
            update_out_liveness::<{ Bytecode::Exp as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::BitwiseOr => {
            update_out_liveness::<{ Bytecode::BitwiseOr as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::BitwiseXor => {
            update_out_liveness::<{ Bytecode::BitwiseXor as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::BitwiseAnd => {
            update_out_liveness::<{ Bytecode::BitwiseAnd as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ShiftLeft => {
            update_out_liveness::<{ Bytecode::ShiftLeft as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ShiftRight => {
            update_out_liveness::<{ Bytecode::ShiftRight as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ShiftRightLogical => {
            update_out_liveness::<{ Bytecode::ShiftRightLogical as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Add_StringConstant_Internalize => {
            update_out_liveness::<{ Bytecode::Add_StringConstant_Internalize as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::AddSmi => {
            update_out_liveness::<{ Bytecode::AddSmi as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::SubSmi => {
            update_out_liveness::<{ Bytecode::SubSmi as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::MulSmi => {
            update_out_liveness::<{ Bytecode::MulSmi as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::DivSmi => {
            update_out_liveness::<{ Bytecode::DivSmi as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ModSmi => {
            update_out_liveness::<{ Bytecode::ModSmi as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ExpSmi => {
            update_out_liveness::<{ Bytecode::ExpSmi as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::BitwiseOrSmi => {
            update_out_liveness::<{ Bytecode::BitwiseOrSmi as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::BitwiseXorSmi => {
            update_out_liveness::<{ Bytecode::BitwiseXorSmi as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::BitwiseAndSmi => {
            update_out_liveness::<{ Bytecode::BitwiseAndSmi as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ShiftLeftSmi => {
            update_out_liveness::<{ Bytecode::ShiftLeftSmi as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ShiftRightSmi => {
            update_out_liveness::<{ Bytecode::ShiftRightSmi as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ShiftRightLogicalSmi => {
            update_out_liveness::<{ Bytecode::ShiftRightLogicalSmi as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Inc => {
            update_out_liveness::<{ Bytecode::Inc as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Dec => {
            update_out_liveness::<{ Bytecode::Dec as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Negate => {
            update_out_liveness::<{ Bytecode::Negate as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::BitwiseNot => {
            update_out_liveness::<{ Bytecode::BitwiseNot as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ToBooleanLogicalNot => {
            update_out_liveness::<{ Bytecode::ToBooleanLogicalNot as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LogicalNot => {
            update_out_liveness::<{ Bytecode::LogicalNot as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::TypeOf => {
            update_out_liveness::<{ Bytecode::TypeOf as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::DeletePropertyStrict => {
            update_out_liveness::<{ Bytecode::DeletePropertyStrict as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::DeletePropertySloppy => {
            update_out_liveness::<{ Bytecode::DeletePropertySloppy as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::GetSuperConstructor => {
            update_out_liveness::<{ Bytecode::GetSuperConstructor as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::FindNonDefaultConstructorOrConstruct => {
            update_out_liveness::<{ Bytecode::FindNonDefaultConstructorOrConstruct as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CallAnyReceiver => {
            update_out_liveness::<{ Bytecode::CallAnyReceiver as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CallProperty => {
            update_out_liveness::<{ Bytecode::CallProperty as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CallProperty0 => {
            update_out_liveness::<{ Bytecode::CallProperty0 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CallProperty1 => {
            update_out_liveness::<{ Bytecode::CallProperty1 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CallProperty2 => {
            update_out_liveness::<{ Bytecode::CallProperty2 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CallUndefinedReceiver => {
            update_out_liveness::<{ Bytecode::CallUndefinedReceiver as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CallUndefinedReceiver0 => {
            update_out_liveness::<{ Bytecode::CallUndefinedReceiver0 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CallUndefinedReceiver1 => {
            update_out_liveness::<{ Bytecode::CallUndefinedReceiver1 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CallUndefinedReceiver2 => {
            update_out_liveness::<{ Bytecode::CallUndefinedReceiver2 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CallWithSpread => {
            update_out_liveness::<{ Bytecode::CallWithSpread as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CallRuntime => {
            update_out_liveness::<{ Bytecode::CallRuntime as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CallRuntimeForPair => {
            update_out_liveness::<{ Bytecode::CallRuntimeForPair as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CallJSRuntime => {
            update_out_liveness::<{ Bytecode::CallJSRuntime as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::InvokeIntrinsic => {
            update_out_liveness::<{ Bytecode::InvokeIntrinsic as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Construct => {
            update_out_liveness::<{ Bytecode::Construct as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ConstructWithSpread => {
            update_out_liveness::<{ Bytecode::ConstructWithSpread as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ConstructForwardAllArgs => {
            update_out_liveness::<{ Bytecode::ConstructForwardAllArgs as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::TestEqual => {
            update_out_liveness::<{ Bytecode::TestEqual as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::TestEqualStrict => {
            update_out_liveness::<{ Bytecode::TestEqualStrict as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::TestLessThan => {
            update_out_liveness::<{ Bytecode::TestLessThan as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::TestGreaterThan => {
            update_out_liveness::<{ Bytecode::TestGreaterThan as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::TestLessThanOrEqual => {
            update_out_liveness::<{ Bytecode::TestLessThanOrEqual as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::TestGreaterThanOrEqual => {
            update_out_liveness::<{ Bytecode::TestGreaterThanOrEqual as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::TestInstanceOf => {
            update_out_liveness::<{ Bytecode::TestInstanceOf as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::TestIn => {
            update_out_liveness::<{ Bytecode::TestIn as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ToName => {
            update_out_liveness::<{ Bytecode::ToName as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ToNumber => {
            update_out_liveness::<{ Bytecode::ToNumber as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ToNumeric => {
            update_out_liveness::<{ Bytecode::ToNumeric as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ToObject => {
            update_out_liveness::<{ Bytecode::ToObject as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ToString => {
            update_out_liveness::<{ Bytecode::ToString as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ToBoolean => {
            update_out_liveness::<{ Bytecode::ToBoolean as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateRegExpLiteral => {
            update_out_liveness::<{ Bytecode::CreateRegExpLiteral as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateArrayLiteral => {
            update_out_liveness::<{ Bytecode::CreateArrayLiteral as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateArrayFromIterable => {
            update_out_liveness::<{ Bytecode::CreateArrayFromIterable as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateEmptyArrayLiteral => {
            update_out_liveness::<{ Bytecode::CreateEmptyArrayLiteral as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateObjectLiteral => {
            update_out_liveness::<{ Bytecode::CreateObjectLiteral as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateEmptyObjectLiteral => {
            update_out_liveness::<{ Bytecode::CreateEmptyObjectLiteral as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CloneObject => {
            update_out_liveness::<{ Bytecode::CloneObject as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::GetTemplateObject => {
            update_out_liveness::<{ Bytecode::GetTemplateObject as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateClosure => {
            update_out_liveness::<{ Bytecode::CreateClosure as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateBlockContext => {
            update_out_liveness::<{ Bytecode::CreateBlockContext as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateCatchContext => {
            update_out_liveness::<{ Bytecode::CreateCatchContext as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateFunctionContext => {
            update_out_liveness::<{ Bytecode::CreateFunctionContext as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateFunctionContextWithCells => {
            update_out_liveness::<{ Bytecode::CreateFunctionContextWithCells as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateEvalContext => {
            update_out_liveness::<{ Bytecode::CreateEvalContext as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateWithContext => {
            update_out_liveness::<{ Bytecode::CreateWithContext as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateMappedArguments => {
            update_out_liveness::<{ Bytecode::CreateMappedArguments as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateUnmappedArguments => {
            update_out_liveness::<{ Bytecode::CreateUnmappedArguments as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateRestParameter => {
            update_out_liveness::<{ Bytecode::CreateRestParameter as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpLoop => {
            update_out_liveness::<{ Bytecode::JumpLoop as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Jump => {
            update_out_liveness::<{ Bytecode::Jump as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpConstant => {
            update_out_liveness::<{ Bytecode::JumpConstant as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfNullConstant => {
            update_out_liveness::<{ Bytecode::JumpIfNullConstant as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfNotNullConstant => {
            update_out_liveness::<{ Bytecode::JumpIfNotNullConstant as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfUndefinedConstant => {
            update_out_liveness::<{ Bytecode::JumpIfUndefinedConstant as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfNotUndefinedConstant => {
            update_out_liveness::<{ Bytecode::JumpIfNotUndefinedConstant as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfUndefinedOrNullConstant => {
            update_out_liveness::<{ Bytecode::JumpIfUndefinedOrNullConstant as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfTrueConstant => {
            update_out_liveness::<{ Bytecode::JumpIfTrueConstant as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfFalseConstant => {
            update_out_liveness::<{ Bytecode::JumpIfFalseConstant as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfJSReceiverConstant => {
            update_out_liveness::<{ Bytecode::JumpIfJSReceiverConstant as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfForInDoneConstant => {
            update_out_liveness::<{ Bytecode::JumpIfForInDoneConstant as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfToBooleanTrueConstant => {
            update_out_liveness::<{ Bytecode::JumpIfToBooleanTrueConstant as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfToBooleanFalseConstant => {
            update_out_liveness::<{ Bytecode::JumpIfToBooleanFalseConstant as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfToBooleanTrue => {
            update_out_liveness::<{ Bytecode::JumpIfToBooleanTrue as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfToBooleanFalse => {
            update_out_liveness::<{ Bytecode::JumpIfToBooleanFalse as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfTrue => {
            update_out_liveness::<{ Bytecode::JumpIfTrue as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfFalse => {
            update_out_liveness::<{ Bytecode::JumpIfFalse as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfNull => {
            update_out_liveness::<{ Bytecode::JumpIfNull as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfNotNull => {
            update_out_liveness::<{ Bytecode::JumpIfNotNull as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfUndefined => {
            update_out_liveness::<{ Bytecode::JumpIfUndefined as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfNotUndefined => {
            update_out_liveness::<{ Bytecode::JumpIfNotUndefined as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfUndefinedOrNull => {
            update_out_liveness::<{ Bytecode::JumpIfUndefinedOrNull as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfJSReceiver => {
            update_out_liveness::<{ Bytecode::JumpIfJSReceiver as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfForInDone => {
            update_out_liveness::<{ Bytecode::JumpIfForInDone as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::SwitchOnSmiNoFeedback => {
            update_out_liveness::<{ Bytecode::SwitchOnSmiNoFeedback as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ForInEnumerate => {
            update_out_liveness::<{ Bytecode::ForInEnumerate as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ForInPrepare => {
            update_out_liveness::<{ Bytecode::ForInPrepare as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ForInNext => {
            update_out_liveness::<{ Bytecode::ForInNext as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ForInStep => {
            update_out_liveness::<{ Bytecode::ForInStep as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ForOfNext => {
            update_out_liveness::<{ Bytecode::ForOfNext as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::SetPendingMessage => {
            update_out_liveness::<{ Bytecode::SetPendingMessage as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Throw => {
            update_out_liveness::<{ Bytecode::Throw as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ReThrow => {
            update_out_liveness::<{ Bytecode::ReThrow as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Return => {
            update_out_liveness::<{ Bytecode::Return as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ThrowReferenceErrorIfTdzHole => {
            update_out_liveness::<{ Bytecode::ThrowReferenceErrorIfTdzHole as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ThrowSuperNotCalledIfTdzHole => {
            update_out_liveness::<{ Bytecode::ThrowSuperNotCalledIfTdzHole as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ThrowSuperAlreadyCalledIfNotTdzHole => {
            update_out_liveness::<{ Bytecode::ThrowSuperAlreadyCalledIfNotTdzHole as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ThrowIfNotSuperConstructor => {
            update_out_liveness::<{ Bytecode::ThrowIfNotSuperConstructor as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::SwitchOnGeneratorState => {
            update_out_liveness::<{ Bytecode::SwitchOnGeneratorState as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::SuspendGenerator => {
            update_out_liveness::<{ Bytecode::SuspendGenerator as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ResumeGenerator => {
            update_out_liveness::<{ Bytecode::ResumeGenerator as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::GetIterator => {
            update_out_liveness::<{ Bytecode::GetIterator as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ArrayDestructure => {
            update_out_liveness::<{ Bytecode::ArrayDestructure as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Debugger => {
            update_out_liveness::<{ Bytecode::Debugger as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::IncBlockCounter => {
            update_out_liveness::<{ Bytecode::IncBlockCounter as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Abort => {
            update_out_liveness::<{ Bytecode::Abort as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Star15 => {
            update_out_liveness::<{ Bytecode::Star15 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Star14 => {
            update_out_liveness::<{ Bytecode::Star14 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Star13 => {
            update_out_liveness::<{ Bytecode::Star13 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Star12 => {
            update_out_liveness::<{ Bytecode::Star12 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Star11 => {
            update_out_liveness::<{ Bytecode::Star11 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Star10 => {
            update_out_liveness::<{ Bytecode::Star10 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Star9 => {
            update_out_liveness::<{ Bytecode::Star9 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Star8 => {
            update_out_liveness::<{ Bytecode::Star8 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Star7 => {
            update_out_liveness::<{ Bytecode::Star7 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Star6 => {
            update_out_liveness::<{ Bytecode::Star6 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Star5 => {
            update_out_liveness::<{ Bytecode::Star5 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Star4 => {
            update_out_liveness::<{ Bytecode::Star4 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Star3 => {
            update_out_liveness::<{ Bytecode::Star3 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Star2 => {
            update_out_liveness::<{ Bytecode::Star2 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Star1 => {
            update_out_liveness::<{ Bytecode::Star1 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Star0 => {
            update_out_liveness::<{ Bytecode::Star0 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Illegal => {
            update_out_liveness::<{ Bytecode::Illegal as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
    }
}

pub unsafe fn update_liveness_bytecode_array_no_is_first_update_2<const BYTECODE: u8>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) {
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    liveness.in_.copy_from(liveness.out);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update<
    const BYTECODE: u8,
    T: Copy,
>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) {
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    liveness.in_.copy_from(liveness.out);
    update_in_liveness_read_write_accumulator_bytecode_liveness_state::<T>(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_array_read_write_accumulator_no_is_first_update<const BYTECODE: u8, T: Copy>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) {
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    liveness.in_.copy_from(liveness.out);
    update_in_liveness_read_write_accumulator_bytecode_array_iterator::<T>(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_array_iterator_no_is_first_update<
    const BYTECODE: u8,
    const OPERAND_TYPES0: u8,
    T: Copy,
>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) where
    Ptr<BytecodeLivenessState>: UpdateInLivenessForOutOperand<BYTECODE, OPERAND_TYPES0, 0, 0>,
{
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    liveness.in_.copy_from(liveness.out);
    update_in_liveness_2::<BYTECODE, OPERAND_TYPES0, T>(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_liveness_write_accumulator_no_is_first_update<
    const BYTECODE: u8,
    T: Copy,
    const N: u8,
    const M: usize,
    const K: i32,
>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) where
    Ptr<BytecodeLivenessState>: UpdateInLivenessForInOperand<BYTECODE, N, M, K>,
{
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    liveness.in_.copy_from(liveness.out);
    update_in_liveness_write_accumulator::<BYTECODE, T, N, M, K>(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_array_iterator_write_accumulator_no_is_first_update<
    const BYTECODE: u8,
    T: Copy,
    const N: u8,
    const M: usize,
>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) where
    Ptr<BytecodeLivenessState>: UpdateInLivenessForInOperand<BYTECODE, N, M, 0>,
{
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    liveness.in_.copy_from(liveness.out);
    update_in_liveness_write_accumulator_bytecode_liveness_state::<BYTECODE, T, N, M>(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_no_is_first_update<
    const BYTECODE: u8,
    const IMPLICIT_REGISTER_USE: u8,
    const OPERAND_TYPES1: u8,
    const OPERAND_TYPES2: u8,
    const OPERAND_TYPES3: u8,
    const N: i32,
>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) where
    Ptr<BytecodeLivenessState>:
        UpdateInLiveness<BYTECODE, IMPLICIT_REGISTER_USE, OPERAND_TYPES1, OPERAND_TYPES2, OPERAND_TYPES3, N>,
{
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    liveness.in_.copy_from(liveness.out);
    update_in_liveness_reg::<BYTECODE, IMPLICIT_REGISTER_USE, OPERAND_TYPES1, OPERAND_TYPES2, OPERAND_TYPES3, N>(
        liveness.in_,
        iterator,
    );
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_reg_no_is_first_update(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) {
    update_out_liveness::<{ Bytecode::CallProperty2 as u8 }>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    liveness.in_.copy_from(liveness.out);
    update_in_liveness_write_accumulator_reg(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_array_iterator_no_is_first_update_2<
    const BYTECODE: u8,
    T: Copy,
    const N: u8,
    const M: usize,
    const K: i32,
    const L: u8,
    const N2: usize,
>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) where
    Ptr<BytecodeLivenessState>:
        UpdateInLivenessForOutOperand<BYTECODE, N, M, K> + UpdateInLivenessForInOperand<BYTECODE, L, N2, 0>,
{
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    liveness.in_.copy_from(liveness.out);
    update_in_liveness_3::<BYTECODE, T, N, M, K, L, N2>(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_liveness_state_no_is_first_update<
    const BYTECODE: u8,
    const OPERAND_TYPES1: u8,
    T: Copy,
    const N: i32,
    const M: usize,
    const K: i32,
>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) where
    Ptr<BytecodeLivenessState>: UpdateInLivenessForInOperand<BYTECODE, OPERAND_TYPES1, M, K>,
{
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    liveness.in_.copy_from(liveness.out);
    update_in_liveness_read_write_accumulator::<BYTECODE, OPERAND_TYPES1, T, N, M, K>(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness<const BYTECODE: u8, T: Copy>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) {
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    liveness.in_.copy_from(liveness.out);
    update_in_liveness_write_accumulator_bytecode_array_iterator::<T>(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_liveness_read_write_accumulator_no_is_first_update<
    const BYTECODE: u8,
    T: Copy,
    const N: i32,
    const M: i32,
    const K: i32,
>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) {
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    liveness.in_.copy_from(liveness.out);
    update_in_liveness_read_write_accumulator_reg::<T, N, M, K>(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_liveness_no_is_first_update<const BYTECODE: u8, T: Copy, const N: i32>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) {
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    liveness.in_.copy_from(liveness.out);
    update_in_liveness_reg_bytecode_liveness_state::<T, N>(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_liveness_no_is_first_update_2<const BYTECODE: u8>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) {
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    liveness.in_.copy_from(liveness.out);
    update_in_liveness_reg_bytecode_liveness_state_2(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_liveness_no_is_first_update_3<
    const BYTECODE: u8,
    const IMPLICIT_REGISTER_USE: u8,
    const OPERAND_TYPES1: u8,
    const OPERAND_TYPES2: u8,
>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) where
    Ptr<BytecodeLivenessState>: UpdateInLiveness_2<BYTECODE, IMPLICIT_REGISTER_USE, OPERAND_TYPES1, OPERAND_TYPES2>,
{
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    liveness.in_.copy_from(liveness.out);
    update_in_liveness_reg_bytecode_liveness_state_3::<BYTECODE, IMPLICIT_REGISTER_USE, OPERAND_TYPES1, OPERAND_TYPES2>(
        liveness.in_,
        iterator,
    );
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_array_no_is_first_update<const BYTECODE: u8, T: Copy>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) {
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    liveness.in_.copy_from(liveness.out);
    update_in_liveness::<T>(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_liveness_none_no_is_first_update<const BYTECODE: u8>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) {
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    liveness.in_.copy_from(liveness.out);
    update_in_liveness_none(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_array_iterator_none_no_is_first_update<const BYTECODE: u8, T: Copy>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) {
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    liveness.in_.copy_from(liveness.out);
    update_in_liveness_none_reg::<T>(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_array_read_accumulator_write_short_star_no_is_first_update<
    const BYTECODE: u8,
>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) {
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    liveness.in_.copy_from(liveness.out);
    update_in_liveness_read_accumulator_write_short_star::<BYTECODE>(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_array_is_first_update_2<const BYTECODE: u8>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) {
    update_out_liveness_is_first_update::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    // DCHECK_NULL(liveness.in);
    liveness.m().in_ = zone.make_bytecode_liveness_state_bytecode_liveness_state(liveness.out, zone);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update<
    const BYTECODE: u8,
    T: Copy,
>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) {
    update_out_liveness_is_first_update::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    // DCHECK_NULL(liveness.in);
    liveness.m().in_ = zone.make_bytecode_liveness_state_bytecode_liveness_state(liveness.out, zone);
    update_in_liveness_read_write_accumulator_bytecode_liveness_state::<T>(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_array_read_write_accumulator_is_first_update<const BYTECODE: u8, T: Copy>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) {
    update_out_liveness_is_first_update::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    // DCHECK_NULL(liveness.in);
    liveness.m().in_ = zone.make_bytecode_liveness_state_bytecode_liveness_state(liveness.out, zone);
    update_in_liveness_read_write_accumulator_bytecode_array_iterator::<T>(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_array_iterator_is_first_update<
    const BYTECODE: u8,
    const OPERAND_TYPES0: u8,
    T: Copy,
>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) where
    Ptr<BytecodeLivenessState>: UpdateInLivenessForOutOperand<BYTECODE, OPERAND_TYPES0, 0, 0>,
{
    update_out_liveness_is_first_update::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    // DCHECK_NULL(liveness.in);
    liveness.m().in_ = zone.make_bytecode_liveness_state_bytecode_liveness_state(liveness.out, zone);
    update_in_liveness_2::<BYTECODE, OPERAND_TYPES0, T>(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_liveness_write_accumulator_is_first_update<
    const BYTECODE: u8,
    T: Copy,
    const N: u8,
    const M: usize,
    const K: i32,
>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) where
    Ptr<BytecodeLivenessState>: UpdateInLivenessForInOperand<BYTECODE, N, M, K>,
{
    update_out_liveness_is_first_update::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    // DCHECK_NULL(liveness.in);
    liveness.m().in_ = zone.make_bytecode_liveness_state_bytecode_liveness_state(liveness.out, zone);
    update_in_liveness_write_accumulator::<BYTECODE, T, N, M, K>(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_array_iterator_write_accumulator_is_first_update<
    const BYTECODE: u8,
    T: Copy,
    const N: u8,
    const M: usize,
>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) where
    Ptr<BytecodeLivenessState>: UpdateInLivenessForInOperand<BYTECODE, N, M, 0>,
{
    update_out_liveness_is_first_update::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    // DCHECK_NULL(liveness.in);
    liveness.m().in_ = zone.make_bytecode_liveness_state_bytecode_liveness_state(liveness.out, zone);
    update_in_liveness_write_accumulator_bytecode_liveness_state::<BYTECODE, T, N, M>(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_is_first_update<
    const BYTECODE: u8,
    const IMPLICIT_REGISTER_USE: u8,
    const OPERAND_TYPES1: u8,
    const OPERAND_TYPES2: u8,
    const OPERAND_TYPES3: u8,
    const N: i32,
>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) where
    Ptr<BytecodeLivenessState>:
        UpdateInLiveness<BYTECODE, IMPLICIT_REGISTER_USE, OPERAND_TYPES1, OPERAND_TYPES2, OPERAND_TYPES3, N>,
{
    update_out_liveness_is_first_update::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    // DCHECK_NULL(liveness.in);
    liveness.m().in_ = zone.make_bytecode_liveness_state_bytecode_liveness_state(liveness.out, zone);
    update_in_liveness_reg::<BYTECODE, IMPLICIT_REGISTER_USE, OPERAND_TYPES1, OPERAND_TYPES2, OPERAND_TYPES3, N>(
        liveness.in_,
        iterator,
    );
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_reg_is_first_update(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) {
    update_out_liveness_is_first_update::<{ Bytecode::CallProperty2 as u8 }>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    // DCHECK_NULL(liveness.in);
    liveness.m().in_ = zone.make_bytecode_liveness_state_bytecode_liveness_state(liveness.out, zone);
    update_in_liveness_write_accumulator_reg(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_array_iterator_is_first_update_2<
    const BYTECODE: u8,
    T: Copy,
    const N: u8,
    const M: usize,
    const K: i32,
    const L: u8,
    const N2: usize,
>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) where
    Ptr<BytecodeLivenessState>:
        UpdateInLivenessForOutOperand<BYTECODE, N, M, K> + UpdateInLivenessForInOperand<BYTECODE, L, N2, 0>,
{
    update_out_liveness_is_first_update::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    // DCHECK_NULL(liveness.in);
    liveness.m().in_ = zone.make_bytecode_liveness_state_bytecode_liveness_state(liveness.out, zone);
    update_in_liveness_3::<BYTECODE, T, N, M, K, L, N2>(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_liveness_state_is_first_update<
    const BYTECODE: u8,
    const OPERAND_TYPES1: u8,
    T: Copy,
    const N: i32,
    const M: usize,
    const K: i32,
>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) where
    Ptr<BytecodeLivenessState>: UpdateInLivenessForInOperand<BYTECODE, OPERAND_TYPES1, M, K>,
{
    update_out_liveness_is_first_update::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    // DCHECK_NULL(liveness.in);
    liveness.m().in_ = zone.make_bytecode_liveness_state_bytecode_liveness_state(liveness.out, zone);
    update_in_liveness_read_write_accumulator::<BYTECODE, OPERAND_TYPES1, T, N, M, K>(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_array_write_accumulator<const BYTECODE: u8, T: Copy>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) {
    update_out_liveness_is_first_update::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    // DCHECK_NULL(liveness.in);
    liveness.m().in_ = zone.make_bytecode_liveness_state_bytecode_liveness_state(liveness.out, zone);
    update_in_liveness_write_accumulator_bytecode_array_iterator::<T>(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_liveness_read_write_accumulator_is_first_update<
    const BYTECODE: u8,
    T: Copy,
    const N: i32,
    const M: i32,
    const K: i32,
>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) {
    update_out_liveness_is_first_update::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    // DCHECK_NULL(liveness.in);
    liveness.m().in_ = zone.make_bytecode_liveness_state_bytecode_liveness_state(liveness.out, zone);
    update_in_liveness_read_write_accumulator_reg::<T, N, M, K>(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_liveness_is_first_update<const BYTECODE: u8, T: Copy, const N: i32>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) {
    update_out_liveness_is_first_update::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    // DCHECK_NULL(liveness.in);
    liveness.m().in_ = zone.make_bytecode_liveness_state_bytecode_liveness_state(liveness.out, zone);
    update_in_liveness_reg_bytecode_liveness_state::<T, N>(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_liveness_is_first_update_2<const BYTECODE: u8>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) {
    update_out_liveness_is_first_update::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    // DCHECK_NULL(liveness.in);
    liveness.m().in_ = zone.make_bytecode_liveness_state_bytecode_liveness_state(liveness.out, zone);
    update_in_liveness_reg_bytecode_liveness_state_2(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_liveness_is_first_update_3<
    const BYTECODE: u8,
    const IMPLICIT_REGISTER_USE: u8,
    const OPERAND_TYPES1: u8,
    const OPERAND_TYPES2: u8,
>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) where
    Ptr<BytecodeLivenessState>: UpdateInLiveness_2<BYTECODE, IMPLICIT_REGISTER_USE, OPERAND_TYPES1, OPERAND_TYPES2>,
{
    update_out_liveness_is_first_update::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    // DCHECK_NULL(liveness.in);
    liveness.m().in_ = zone.make_bytecode_liveness_state_bytecode_liveness_state(liveness.out, zone);
    update_in_liveness_reg_bytecode_liveness_state_3::<BYTECODE, IMPLICIT_REGISTER_USE, OPERAND_TYPES1, OPERAND_TYPES2>(
        liveness.in_,
        iterator,
    );
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_array_is_first_update<const BYTECODE: u8, T: Copy>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) {
    update_out_liveness_is_first_update::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    // DCHECK_NULL(liveness.in);
    liveness.m().in_ = zone.make_bytecode_liveness_state_bytecode_liveness_state(liveness.out, zone);
    update_in_liveness::<T>(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_liveness_none_is_first_update<const BYTECODE: u8>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) {
    update_out_liveness_is_first_update::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    // DCHECK_NULL(liveness.in);
    liveness.m().in_ = zone.make_bytecode_liveness_state_bytecode_liveness_state(liveness.out, zone);
    update_in_liveness_none(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_array_iterator_none_is_first_update<const BYTECODE: u8, T: Copy>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) {
    update_out_liveness_is_first_update::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    // DCHECK_NULL(liveness.in);
    liveness.m().in_ = zone.make_bytecode_liveness_state_bytecode_liveness_state(liveness.out, zone);
    update_in_liveness_none_reg::<T>(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_array_read_accumulator_write_short_star_is_first_update<const BYTECODE: u8>(
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) {
    update_out_liveness_is_first_update::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    // DCHECK_NULL(liveness.in);
    liveness.m().in_ = zone.make_bytecode_liveness_state_bytecode_liveness_state(liveness.out, zone);
    update_in_liveness_read_accumulator_write_short_star::<BYTECODE>(liveness.in_, iterator);
    *next_bytecode_in_liveness.m() = liveness.in_;
}

pub unsafe fn update_liveness_bytecode_no_is_first_update(
    bytecode: Bytecode,
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) {
    match bytecode {
        Bytecode::Wide => {
            update_liveness_bytecode_array_no_is_first_update_2::<{ Bytecode::Wide as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ExtraWide => {
            update_liveness_bytecode_array_no_is_first_update_2::<{ Bytecode::ExtraWide as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::DebugBreakWide => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::DebugBreakWide as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::DebugBreakExtraWide => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::DebugBreakExtraWide as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::DebugBreak0 => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::DebugBreak0 as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::DebugBreak1 => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update::<
                { Bytecode::DebugBreak1 as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::DebugBreak2 => {
            update_liveness_bytecode_liveness_state_no_is_first_update::<
                { Bytecode::DebugBreak2 as u8 },
                { OperandType::Reg as u8 },
                integer_sequence_2<usize>,
                0,
                1,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::DebugBreak3 => {
            update_liveness_bytecode_liveness_read_write_accumulator_no_is_first_update::<
                { Bytecode::DebugBreak3 as u8 },
                integer_sequence_3<usize>,
                0,
                1,
                2,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::DebugBreak4 => {
            update_liveness_no_is_first_update::<
                { Bytecode::DebugBreak4 as u8 },
                { implicit_register_use::READ_WRITE_ACCUMULATOR },
                { OperandType::Reg as u8 },
                { OperandType::Reg as u8 },
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::DebugBreak5 => {
            update_liveness_bytecode_liveness_state_no_is_first_update::<
                { Bytecode::DebugBreak5 as u8 },
                { OperandType::Reg as u8 },
                integer_sequence_3<usize>,
                1,
                2,
                2,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::DebugBreak6 => {
            update_liveness_bytecode_liveness_read_write_accumulator_no_is_first_update::<
                { Bytecode::DebugBreak6 as u8 },
                integer_sequence_4<usize>,
                1,
                2,
                3,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Ldar => {
            update_liveness_bytecode_array_iterator_write_accumulator_no_is_first_update::<
                { Bytecode::Ldar as u8 },
                integer_sequence_1,
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaZero => {
            update_liveness::<{ Bytecode::LdaZero as u8 }, integer_sequence<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaSmi => {
            update_liveness::<{ Bytecode::LdaSmi as u8 }, integer_sequence_1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaUndefined => {
            update_liveness::<{ Bytecode::LdaUndefined as u8 }, integer_sequence<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaNull => {
            update_liveness::<{ Bytecode::LdaNull as u8 }, integer_sequence<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaTheHole => {
            update_liveness::<{ Bytecode::LdaTheHole as u8 }, integer_sequence<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaTdzHole => {
            update_liveness::<{ Bytecode::LdaTdzHole as u8 }, integer_sequence<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaTrue => {
            update_liveness::<{ Bytecode::LdaTrue as u8 }, integer_sequence<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaFalse => {
            update_liveness::<{ Bytecode::LdaFalse as u8 }, integer_sequence<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaConstant => {
            update_liveness::<{ Bytecode::LdaConstant as u8 }, integer_sequence_1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaContextSlotNoCell => {
            update_liveness_bytecode_array_iterator_write_accumulator_no_is_first_update::<
                { Bytecode::LdaContextSlotNoCell as u8 },
                integer_sequence_3<usize>,
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaContextSlot => {
            update_liveness_bytecode_array_iterator_write_accumulator_no_is_first_update::<
                { Bytecode::LdaContextSlot as u8 },
                integer_sequence_3<usize>,
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaImmutableContextSlot => {
            update_liveness_bytecode_array_iterator_write_accumulator_no_is_first_update::<
                { Bytecode::LdaImmutableContextSlot as u8 },
                integer_sequence_3<usize>,
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaCurrentContextSlotNoCell => {
            update_liveness::<{ Bytecode::LdaCurrentContextSlotNoCell as u8 }, integer_sequence_1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaCurrentContextSlot => {
            update_liveness::<{ Bytecode::LdaCurrentContextSlot as u8 }, integer_sequence_1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaImmutableCurrentContextSlot => {
            update_liveness::<{ Bytecode::LdaImmutableCurrentContextSlot as u8 }, integer_sequence_1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Star => {
            update_liveness_bytecode_array_iterator_no_is_first_update::<
                { Bytecode::Star as u8 },
                { OperandType::RegOut as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Mov => {
            update_liveness_bytecode_array_iterator_no_is_first_update_2::<
                { Bytecode::Mov as u8 },
                integer_sequence_2<usize>,
                { OperandType::RegOut as u8 },
                1,
                1,
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::PushContext => {
            update_liveness_bytecode_array_iterator_no_is_first_update::<
                { Bytecode::PushContext as u8 },
                { OperandType::RegOut as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::PopContext => {
            update_liveness_bytecode_array_iterator_none_no_is_first_update::<
                { Bytecode::PopContext as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TestReferenceEqual => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update::<
                { Bytecode::TestReferenceEqual as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TestUndetectable => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::TestUndetectable as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TestNull => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::TestNull as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TestUndefined => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::TestUndefined as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TestTypeOf => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::TestTypeOf as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaGlobal => {
            update_liveness::<{ Bytecode::LdaGlobal as u8 }, integer_sequence_2<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaGlobalInsideTypeof => {
            update_liveness::<{ Bytecode::LdaGlobalInsideTypeof as u8 }, integer_sequence_2<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::StaGlobal => {
            update_liveness_bytecode_array_no_is_first_update::<{ Bytecode::StaGlobal as u8 }, integer_sequence_2<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::StaContextSlotNoCell => {
            update_liveness_bytecode_liveness_no_is_first_update_2::<{ Bytecode::StaContextSlotNoCell as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::StaCurrentContextSlotNoCell => {
            update_liveness_bytecode_array_no_is_first_update::<
                { Bytecode::StaCurrentContextSlotNoCell as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::StaContextSlot => {
            update_liveness_bytecode_liveness_no_is_first_update_2::<{ Bytecode::StaContextSlot as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::StaCurrentContextSlot => {
            update_liveness_bytecode_array_no_is_first_update::<
                { Bytecode::StaCurrentContextSlot as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaLookupSlot => {
            update_liveness::<{ Bytecode::LdaLookupSlot as u8 }, integer_sequence_1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaLookupContextSlotNoCell => {
            update_liveness::<{ Bytecode::LdaLookupContextSlotNoCell as u8 }, integer_sequence_3<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaLookupContextSlot => {
            update_liveness::<{ Bytecode::LdaLookupContextSlot as u8 }, integer_sequence_3<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaLookupGlobalSlot => {
            update_liveness::<{ Bytecode::LdaLookupGlobalSlot as u8 }, integer_sequence_3<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaLookupSlotInsideTypeof => {
            update_liveness::<{ Bytecode::LdaLookupSlotInsideTypeof as u8 }, integer_sequence_1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaLookupContextSlotNoCellInsideTypeof => {
            update_liveness::<{ Bytecode::LdaLookupContextSlotNoCellInsideTypeof as u8 }, integer_sequence_3<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaLookupContextSlotInsideTypeof => {
            update_liveness::<{ Bytecode::LdaLookupContextSlotInsideTypeof as u8 }, integer_sequence_3<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaLookupGlobalSlotInsideTypeof => {
            update_liveness::<{ Bytecode::LdaLookupGlobalSlotInsideTypeof as u8 }, integer_sequence_3<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::StaLookupSlot => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::StaLookupSlot as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::GetNamedProperty => {
            update_liveness_bytecode_array_iterator_write_accumulator_no_is_first_update::<
                { Bytecode::GetNamedProperty as u8 },
                integer_sequence_3<usize>,
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::GetNamedPropertyFromSuper => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update::<
                { Bytecode::GetNamedPropertyFromSuper as u8 },
                integer_sequence_3<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::GetKeyedProperty => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update::<
                { Bytecode::GetKeyedProperty as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::GetEnumeratedKeyedProperty => {
            update_liveness_bytecode_liveness_read_write_accumulator_no_is_first_update::<
                { Bytecode::GetEnumeratedKeyedProperty as u8 },
                integer_sequence_4<usize>,
                0,
                1,
                2,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::GetPrivateField => {
            update_liveness_bytecode_liveness_write_accumulator_no_is_first_update::<
                { Bytecode::GetPrivateField as u8 },
                integer_sequence_5<usize>,
                { OperandType::Reg as u8 },
                3,
                3,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaModuleVariable => {
            update_liveness::<{ Bytecode::LdaModuleVariable as u8 }, integer_sequence_2<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::StaModuleVariable => {
            update_liveness_bytecode_array_no_is_first_update::<
                { Bytecode::StaModuleVariable as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::SetNamedProperty => {
            update_liveness_bytecode_liveness_no_is_first_update_2::<{ Bytecode::SetNamedProperty as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::DefineNamedOwnProperty => {
            update_liveness_bytecode_liveness_no_is_first_update_2::<{ Bytecode::DefineNamedOwnProperty as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::DefineNamedOwnPropertyInLiteral => {
            update_liveness_bytecode_liveness_no_is_first_update_2::<{ Bytecode::DefineNamedOwnPropertyInLiteral as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::SetKeyedProperty => {
            update_liveness_bytecode_liveness_no_is_first_update::<
                { Bytecode::SetKeyedProperty as u8 },
                integer_sequence_3<usize>,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::DefineKeyedOwnProperty => {
            update_liveness_bytecode_liveness_no_is_first_update::<
                { Bytecode::DefineKeyedOwnProperty as u8 },
                integer_sequence_4<usize>,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::StaInArrayLiteral => {
            update_liveness_bytecode_liveness_no_is_first_update::<
                { Bytecode::StaInArrayLiteral as u8 },
                integer_sequence_3<usize>,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::DefineKeyedOwnPropertyInLiteral => {
            update_liveness_bytecode_liveness_no_is_first_update::<
                { Bytecode::DefineKeyedOwnPropertyInLiteral as u8 },
                integer_sequence_4<usize>,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::SetPrototypeProperties => {
            update_liveness_bytecode_array_no_is_first_update::<
                { Bytecode::SetPrototypeProperties as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::SetPrivateField => {
            update_liveness_bytecode_liveness_no_is_first_update::<
                { Bytecode::SetPrivateField as u8 },
                integer_sequence_5<usize>,
                3,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Add => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update::<
                { Bytecode::Add as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Sub => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update::<
                { Bytecode::Sub as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Mul => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update::<
                { Bytecode::Mul as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Div => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update::<
                { Bytecode::Div as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Mod => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update::<
                { Bytecode::Mod as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Exp => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update::<
                { Bytecode::Exp as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::BitwiseOr => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update::<
                { Bytecode::BitwiseOr as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::BitwiseXor => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update::<
                { Bytecode::BitwiseXor as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::BitwiseAnd => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update::<
                { Bytecode::BitwiseAnd as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ShiftLeft => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update::<
                { Bytecode::ShiftLeft as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ShiftRight => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update::<
                { Bytecode::ShiftRight as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ShiftRightLogical => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update::<
                { Bytecode::ShiftRightLogical as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Add_StringConstant_Internalize => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update::<
                { Bytecode::Add_StringConstant_Internalize as u8 },
                integer_sequence_3<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::AddSmi => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::AddSmi as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::SubSmi => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::SubSmi as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::MulSmi => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::MulSmi as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::DivSmi => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::DivSmi as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ModSmi => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::ModSmi as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ExpSmi => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::ExpSmi as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::BitwiseOrSmi => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::BitwiseOrSmi as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::BitwiseXorSmi => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::BitwiseXorSmi as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::BitwiseAndSmi => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::BitwiseAndSmi as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ShiftLeftSmi => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::ShiftLeftSmi as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ShiftRightSmi => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::ShiftRightSmi as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ShiftRightLogicalSmi => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::ShiftRightLogicalSmi as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Inc => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::Inc as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Dec => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::Dec as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Negate => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::Negate as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::BitwiseNot => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::BitwiseNot as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ToBooleanLogicalNot => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::ToBooleanLogicalNot as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LogicalNot => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::LogicalNot as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TypeOf => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::TypeOf as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::DeletePropertyStrict => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update::<
                { Bytecode::DeletePropertyStrict as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::DeletePropertySloppy => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update::<
                { Bytecode::DeletePropertySloppy as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::GetSuperConstructor => {
            update_liveness_bytecode_array_iterator_no_is_first_update::<
                { Bytecode::GetSuperConstructor as u8 },
                { OperandType::RegOut as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::FindNonDefaultConstructorOrConstruct => {
            update_liveness_bytecode_liveness_no_is_first_update_3::<
                { Bytecode::FindNonDefaultConstructorOrConstruct as u8 },
                { implicit_register_use::NONE },
                { OperandType::Reg as u8 },
                { OperandType::RegOutPair as u8 },
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CallAnyReceiver => {
            update_liveness_bytecode_liveness_write_accumulator_no_is_first_update::<
                { Bytecode::CallAnyReceiver as u8 },
                integer_sequence_4<usize>,
                { OperandType::RegList as u8 },
                1,
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CallProperty => {
            update_liveness_bytecode_liveness_write_accumulator_no_is_first_update::<
                { Bytecode::CallProperty as u8 },
                integer_sequence_4<usize>,
                { OperandType::RegList as u8 },
                1,
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CallProperty0 => {
            update_liveness_bytecode_liveness_write_accumulator_no_is_first_update::<
                { Bytecode::CallProperty0 as u8 },
                integer_sequence_3<usize>,
                { OperandType::Reg as u8 },
                1,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CallProperty1 => {
            update_liveness_no_is_first_update::<
                { Bytecode::CallProperty1 as u8 },
                { implicit_register_use::WRITE_ACCUMULATOR },
                { OperandType::Reg as u8 },
                { OperandType::Reg as u8 },
                { OperandType::FeedbackSlot as u8 },
                2,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CallProperty2 => {
            update_liveness_reg_no_is_first_update(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CallUndefinedReceiver => {
            update_liveness_bytecode_liveness_write_accumulator_no_is_first_update::<
                { Bytecode::CallUndefinedReceiver as u8 },
                integer_sequence_4<usize>,
                { OperandType::RegList as u8 },
                1,
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CallUndefinedReceiver0 => {
            update_liveness_bytecode_array_iterator_write_accumulator_no_is_first_update::<
                { Bytecode::CallUndefinedReceiver0 as u8 },
                integer_sequence_2<usize>,
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CallUndefinedReceiver1 => {
            update_liveness_bytecode_liveness_write_accumulator_no_is_first_update::<
                { Bytecode::CallUndefinedReceiver1 as u8 },
                integer_sequence_3<usize>,
                { OperandType::Reg as u8 },
                1,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CallUndefinedReceiver2 => {
            update_liveness_no_is_first_update::<
                { Bytecode::CallUndefinedReceiver2 as u8 },
                { implicit_register_use::WRITE_ACCUMULATOR },
                { OperandType::Reg as u8 },
                { OperandType::Reg as u8 },
                { OperandType::FeedbackSlot as u8 },
                2,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CallWithSpread => {
            update_liveness_bytecode_liveness_write_accumulator_no_is_first_update::<
                { Bytecode::CallWithSpread as u8 },
                integer_sequence_4<usize>,
                { OperandType::RegList as u8 },
                1,
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CallRuntime => {
            update_liveness_bytecode_array_iterator_write_accumulator_no_is_first_update::<
                { Bytecode::CallRuntime as u8 },
                integer_sequence_3<usize>,
                { OperandType::RegList as u8 },
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CallRuntimeForPair => {
            update_liveness_bytecode_array_iterator_no_is_first_update_2::<
                { Bytecode::CallRuntimeForPair as u8 },
                integer_sequence_4<usize>,
                { OperandType::RegOutPair as u8 },
                3,
                3,
                { OperandType::RegList as u8 },
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CallJSRuntime => {
            update_liveness_bytecode_array_iterator_write_accumulator_no_is_first_update::<
                { Bytecode::CallJSRuntime as u8 },
                integer_sequence_3<usize>,
                { OperandType::RegList as u8 },
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::InvokeIntrinsic => {
            update_liveness_bytecode_array_iterator_write_accumulator_no_is_first_update::<
                { Bytecode::InvokeIntrinsic as u8 },
                integer_sequence_3<usize>,
                { OperandType::RegList as u8 },
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Construct => {
            update_liveness_bytecode_liveness_state_no_is_first_update::<
                { Bytecode::Construct as u8 },
                { OperandType::RegList as u8 },
                integer_sequence_4<usize>,
                0,
                1,
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ConstructWithSpread => {
            update_liveness_bytecode_liveness_state_no_is_first_update::<
                { Bytecode::ConstructWithSpread as u8 },
                { OperandType::RegList as u8 },
                integer_sequence_4<usize>,
                0,
                1,
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ConstructForwardAllArgs => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update::<
                { Bytecode::ConstructForwardAllArgs as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TestEqual => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update::<
                { Bytecode::TestEqual as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TestEqualStrict => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update::<
                { Bytecode::TestEqualStrict as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TestLessThan => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update::<
                { Bytecode::TestLessThan as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TestGreaterThan => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update::<
                { Bytecode::TestGreaterThan as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TestLessThanOrEqual => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update::<
                { Bytecode::TestLessThanOrEqual as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TestGreaterThanOrEqual => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update::<
                { Bytecode::TestGreaterThanOrEqual as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TestInstanceOf => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update::<
                { Bytecode::TestInstanceOf as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TestIn => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update::<
                { Bytecode::TestIn as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ToName => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::ToName as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ToNumber => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::ToNumber as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ToNumeric => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::ToNumeric as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ToObject => {
            update_liveness_bytecode_array_iterator_no_is_first_update::<
                { Bytecode::ToObject as u8 },
                { OperandType::RegOut as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ToString => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::ToString as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ToBoolean => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::ToBoolean as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CreateRegExpLiteral => {
            update_liveness::<{ Bytecode::CreateRegExpLiteral as u8 }, integer_sequence_3<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateArrayLiteral => {
            update_liveness::<{ Bytecode::CreateArrayLiteral as u8 }, integer_sequence_3<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateArrayFromIterable => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::CreateArrayFromIterable as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CreateEmptyArrayLiteral => {
            update_liveness::<{ Bytecode::CreateEmptyArrayLiteral as u8 }, integer_sequence_1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateObjectLiteral => {
            update_liveness::<{ Bytecode::CreateObjectLiteral as u8 }, integer_sequence_3<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateEmptyObjectLiteral => {
            update_liveness::<{ Bytecode::CreateEmptyObjectLiteral as u8 }, integer_sequence<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CloneObject => {
            update_liveness_bytecode_array_iterator_write_accumulator_no_is_first_update::<
                { Bytecode::CloneObject as u8 },
                integer_sequence_3<usize>,
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::GetTemplateObject => {
            update_liveness::<{ Bytecode::GetTemplateObject as u8 }, integer_sequence_2<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateClosure => {
            update_liveness::<{ Bytecode::CreateClosure as u8 }, integer_sequence_3<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateBlockContext => {
            update_liveness::<{ Bytecode::CreateBlockContext as u8 }, integer_sequence_1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateCatchContext => {
            update_liveness_bytecode_array_iterator_write_accumulator_no_is_first_update::<
                { Bytecode::CreateCatchContext as u8 },
                integer_sequence_2<usize>,
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CreateFunctionContext => {
            update_liveness::<{ Bytecode::CreateFunctionContext as u8 }, integer_sequence_2<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateFunctionContextWithCells => {
            update_liveness::<{ Bytecode::CreateFunctionContextWithCells as u8 }, integer_sequence_2<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateEvalContext => {
            update_liveness::<{ Bytecode::CreateEvalContext as u8 }, integer_sequence_2<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateWithContext => {
            update_liveness_bytecode_array_iterator_write_accumulator_no_is_first_update::<
                { Bytecode::CreateWithContext as u8 },
                integer_sequence_2<usize>,
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CreateMappedArguments => {
            update_liveness::<{ Bytecode::CreateMappedArguments as u8 }, integer_sequence<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateUnmappedArguments => {
            update_liveness::<{ Bytecode::CreateUnmappedArguments as u8 }, integer_sequence<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateRestParameter => {
            update_liveness::<{ Bytecode::CreateRestParameter as u8 }, integer_sequence<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpLoop => {
            update_liveness_bytecode_array_no_is_first_update_2::<{ Bytecode::JumpLoop as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Jump => {
            update_liveness_bytecode_array_no_is_first_update_2::<{ Bytecode::Jump as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpConstant => {
            update_liveness_bytecode_array_no_is_first_update_2::<{ Bytecode::JumpConstant as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfNullConstant => {
            update_liveness_bytecode_array_no_is_first_update::<
                { Bytecode::JumpIfNullConstant as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::JumpIfNotNullConstant => {
            update_liveness_bytecode_array_no_is_first_update::<
                { Bytecode::JumpIfNotNullConstant as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::JumpIfUndefinedConstant => {
            update_liveness_bytecode_array_no_is_first_update::<
                { Bytecode::JumpIfUndefinedConstant as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::JumpIfNotUndefinedConstant => {
            update_liveness_bytecode_array_no_is_first_update::<
                { Bytecode::JumpIfNotUndefinedConstant as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::JumpIfUndefinedOrNullConstant => {
            update_liveness_bytecode_array_no_is_first_update::<
                { Bytecode::JumpIfUndefinedOrNullConstant as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::JumpIfTrueConstant => {
            update_liveness_bytecode_array_no_is_first_update::<
                { Bytecode::JumpIfTrueConstant as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::JumpIfFalseConstant => {
            update_liveness_bytecode_array_no_is_first_update::<
                { Bytecode::JumpIfFalseConstant as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::JumpIfJSReceiverConstant => {
            update_liveness_bytecode_array_no_is_first_update::<
                { Bytecode::JumpIfJSReceiverConstant as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::JumpIfForInDoneConstant => {
            update_liveness_bytecode_liveness_none_no_is_first_update::<{ Bytecode::JumpIfForInDoneConstant as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfToBooleanTrueConstant => {
            update_liveness_bytecode_array_no_is_first_update::<
                { Bytecode::JumpIfToBooleanTrueConstant as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::JumpIfToBooleanFalseConstant => {
            update_liveness_bytecode_array_no_is_first_update::<
                { Bytecode::JumpIfToBooleanFalseConstant as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::JumpIfToBooleanTrue => {
            update_liveness_bytecode_array_no_is_first_update::<
                { Bytecode::JumpIfToBooleanTrue as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::JumpIfToBooleanFalse => {
            update_liveness_bytecode_array_no_is_first_update::<
                { Bytecode::JumpIfToBooleanFalse as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::JumpIfTrue => {
            update_liveness_bytecode_array_no_is_first_update::<{ Bytecode::JumpIfTrue as u8 }, integer_sequence_1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfFalse => {
            update_liveness_bytecode_array_no_is_first_update::<{ Bytecode::JumpIfFalse as u8 }, integer_sequence_1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfNull => {
            update_liveness_bytecode_array_no_is_first_update::<{ Bytecode::JumpIfNull as u8 }, integer_sequence_1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfNotNull => {
            update_liveness_bytecode_array_no_is_first_update::<{ Bytecode::JumpIfNotNull as u8 }, integer_sequence_1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfUndefined => {
            update_liveness_bytecode_array_no_is_first_update::<{ Bytecode::JumpIfUndefined as u8 }, integer_sequence_1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfNotUndefined => {
            update_liveness_bytecode_array_no_is_first_update::<
                { Bytecode::JumpIfNotUndefined as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::JumpIfUndefinedOrNull => {
            update_liveness_bytecode_array_no_is_first_update::<
                { Bytecode::JumpIfUndefinedOrNull as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::JumpIfJSReceiver => {
            update_liveness_bytecode_array_no_is_first_update::<{ Bytecode::JumpIfJSReceiver as u8 }, integer_sequence_1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfForInDone => {
            update_liveness_bytecode_liveness_none_no_is_first_update::<{ Bytecode::JumpIfForInDone as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::SwitchOnSmiNoFeedback => {
            update_liveness_bytecode_array_no_is_first_update::<
                { Bytecode::SwitchOnSmiNoFeedback as u8 },
                integer_sequence_3<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ForInEnumerate => {
            update_liveness_bytecode_array_iterator_write_accumulator_no_is_first_update::<
                { Bytecode::ForInEnumerate as u8 },
                integer_sequence_1,
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ForInPrepare => {
            update_liveness_bytecode_array_iterator_no_is_first_update::<
                { Bytecode::ForInPrepare as u8 },
                { OperandType::RegOutTriple as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ForInNext => {
            update_liveness_no_is_first_update::<
                { Bytecode::ForInNext as u8 },
                { implicit_register_use::WRITE_ACCUMULATOR },
                { OperandType::Reg as u8 },
                { OperandType::RegPair as u8 },
                { OperandType::FeedbackSlot as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ForInStep => {
            update_liveness_bytecode_array_iterator_no_is_first_update_2::<
                { Bytecode::ForInStep as u8 },
                integer_sequence_1,
                { OperandType::RegInOut as u8 },
                0,
                0,
                { OperandType::RegInOut as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ForOfNext => {
            update_liveness_bytecode_liveness_write_accumulator_no_is_first_update::<
                { Bytecode::ForOfNext as u8 },
                integer_sequence_3<usize>,
                { OperandType::Reg as u8 },
                1,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::SetPendingMessage => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::SetPendingMessage as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Throw => {
            update_liveness_bytecode_array_no_is_first_update::<{ Bytecode::Throw as u8 }, integer_sequence<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ReThrow => {
            update_liveness_bytecode_array_no_is_first_update::<{ Bytecode::ReThrow as u8 }, integer_sequence<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Return => {
            update_liveness_bytecode_array_no_is_first_update::<{ Bytecode::Return as u8 }, integer_sequence<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ThrowReferenceErrorIfTdzHole => {
            update_liveness_bytecode_array_no_is_first_update::<
                { Bytecode::ThrowReferenceErrorIfTdzHole as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ThrowSuperNotCalledIfTdzHole => {
            update_liveness_bytecode_array_no_is_first_update::<
                { Bytecode::ThrowSuperNotCalledIfTdzHole as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ThrowSuperAlreadyCalledIfNotTdzHole => {
            update_liveness_bytecode_array_no_is_first_update::<
                { Bytecode::ThrowSuperAlreadyCalledIfNotTdzHole as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ThrowIfNotSuperConstructor => {
            update_liveness_bytecode_array_iterator_none_no_is_first_update::<
                { Bytecode::ThrowIfNotSuperConstructor as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::SwitchOnGeneratorState => {
            update_liveness_bytecode_array_iterator_none_no_is_first_update::<
                { Bytecode::SwitchOnGeneratorState as u8 },
                integer_sequence_3<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::SuspendGenerator => {
            update_liveness_no_is_first_update::<
                { Bytecode::SuspendGenerator as u8 },
                { implicit_register_use::READ_ACCUMULATOR },
                { OperandType::RegList as u8 },
                { OperandType::RegCount as u8 },
                { OperandType::UImm as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ResumeGenerator => {
            update_liveness_bytecode_liveness_no_is_first_update_3::<
                { Bytecode::ResumeGenerator as u8 },
                { implicit_register_use::WRITE_ACCUMULATOR },
                { OperandType::RegOutList as u8 },
                { OperandType::RegCount as u8 },
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::GetIterator => {
            update_liveness_bytecode_array_iterator_write_accumulator_no_is_first_update::<
                { Bytecode::GetIterator as u8 },
                integer_sequence_3<usize>,
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ArrayDestructure => {
            update_liveness_bytecode_array_iterator_no_is_first_update::<
                { Bytecode::ArrayDestructure as u8 },
                { OperandType::RegOutList as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Debugger => {
            update_liveness_bytecode_array_no_is_first_update_2::<{ Bytecode::Debugger as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::IncBlockCounter => {
            update_liveness_bytecode_array_no_is_first_update_2::<{ Bytecode::IncBlockCounter as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Abort => {
            update_liveness_bytecode_array_no_is_first_update_2::<{ Bytecode::Abort as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Star15 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_no_is_first_update::<
                { Bytecode::Star15 as u8 },
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Star14 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_no_is_first_update::<
                { Bytecode::Star14 as u8 },
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Star13 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_no_is_first_update::<
                { Bytecode::Star13 as u8 },
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Star12 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_no_is_first_update::<
                { Bytecode::Star12 as u8 },
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Star11 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_no_is_first_update::<
                { Bytecode::Star11 as u8 },
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Star10 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_no_is_first_update::<
                { Bytecode::Star10 as u8 },
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Star9 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_no_is_first_update::<
                { Bytecode::Star9 as u8 },
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Star8 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_no_is_first_update::<
                { Bytecode::Star8 as u8 },
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Star7 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_no_is_first_update::<
                { Bytecode::Star7 as u8 },
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Star6 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_no_is_first_update::<
                { Bytecode::Star6 as u8 },
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Star5 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_no_is_first_update::<
                { Bytecode::Star5 as u8 },
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Star4 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_no_is_first_update::<
                { Bytecode::Star4 as u8 },
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Star3 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_no_is_first_update::<
                { Bytecode::Star3 as u8 },
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Star2 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_no_is_first_update::<
                { Bytecode::Star2 as u8 },
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Star1 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_no_is_first_update::<
                { Bytecode::Star1 as u8 },
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Star0 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_no_is_first_update::<
                { Bytecode::Star0 as u8 },
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Illegal => {
            update_liveness_bytecode_array_no_is_first_update_2::<{ Bytecode::Illegal as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
    }
}

pub unsafe fn update_liveness_bytecode_is_first_update(
    bytecode: Bytecode,
    liveness: Ptr<BytecodeLiveness>,
    next_bytecode_in_liveness: Ptr<Ptr<BytecodeLivenessState>>,
    iterator: Ptr<BytecodeArrayIterator>,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: Ptr<BytecodeLivenessMap>,
    zone: Ptr<Zone>,
) {
    match bytecode {
        Bytecode::Wide => {
            update_liveness_bytecode_array_is_first_update_2::<{ Bytecode::Wide as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ExtraWide => {
            update_liveness_bytecode_array_is_first_update_2::<{ Bytecode::ExtraWide as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::DebugBreakWide => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::DebugBreakWide as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::DebugBreakExtraWide => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::DebugBreakExtraWide as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::DebugBreak0 => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::DebugBreak0 as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::DebugBreak1 => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update::<
                { Bytecode::DebugBreak1 as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::DebugBreak2 => {
            update_liveness_bytecode_liveness_state_is_first_update::<
                { Bytecode::DebugBreak2 as u8 },
                { OperandType::Reg as u8 },
                integer_sequence_2<usize>,
                0,
                1,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::DebugBreak3 => {
            update_liveness_bytecode_liveness_read_write_accumulator_is_first_update::<
                { Bytecode::DebugBreak3 as u8 },
                integer_sequence_3<usize>,
                0,
                1,
                2,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::DebugBreak4 => {
            update_liveness_is_first_update::<
                { Bytecode::DebugBreak4 as u8 },
                { implicit_register_use::READ_WRITE_ACCUMULATOR },
                { OperandType::Reg as u8 },
                { OperandType::Reg as u8 },
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::DebugBreak5 => {
            update_liveness_bytecode_liveness_state_is_first_update::<
                { Bytecode::DebugBreak5 as u8 },
                { OperandType::Reg as u8 },
                integer_sequence_3<usize>,
                1,
                2,
                2,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::DebugBreak6 => {
            update_liveness_bytecode_liveness_read_write_accumulator_is_first_update::<
                { Bytecode::DebugBreak6 as u8 },
                integer_sequence_4<usize>,
                1,
                2,
                3,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Ldar => {
            update_liveness_bytecode_array_iterator_write_accumulator_is_first_update::<
                { Bytecode::Ldar as u8 },
                integer_sequence_1,
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaZero => {
            update_liveness_bytecode_array_write_accumulator::<{ Bytecode::LdaZero as u8 }, integer_sequence<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaSmi => {
            update_liveness_bytecode_array_write_accumulator::<{ Bytecode::LdaSmi as u8 }, integer_sequence_1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaUndefined => {
            update_liveness_bytecode_array_write_accumulator::<{ Bytecode::LdaUndefined as u8 }, integer_sequence<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaNull => {
            update_liveness_bytecode_array_write_accumulator::<{ Bytecode::LdaNull as u8 }, integer_sequence<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaTheHole => {
            update_liveness_bytecode_array_write_accumulator::<{ Bytecode::LdaTheHole as u8 }, integer_sequence<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaTdzHole => {
            update_liveness_bytecode_array_write_accumulator::<{ Bytecode::LdaTdzHole as u8 }, integer_sequence<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaTrue => {
            update_liveness_bytecode_array_write_accumulator::<{ Bytecode::LdaTrue as u8 }, integer_sequence<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaFalse => {
            update_liveness_bytecode_array_write_accumulator::<{ Bytecode::LdaFalse as u8 }, integer_sequence<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaConstant => {
            update_liveness_bytecode_array_write_accumulator::<{ Bytecode::LdaConstant as u8 }, integer_sequence_1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaContextSlotNoCell => {
            update_liveness_bytecode_array_iterator_write_accumulator_is_first_update::<
                { Bytecode::LdaContextSlotNoCell as u8 },
                integer_sequence_3<usize>,
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaContextSlot => {
            update_liveness_bytecode_array_iterator_write_accumulator_is_first_update::<
                { Bytecode::LdaContextSlot as u8 },
                integer_sequence_3<usize>,
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaImmutableContextSlot => {
            update_liveness_bytecode_array_iterator_write_accumulator_is_first_update::<
                { Bytecode::LdaImmutableContextSlot as u8 },
                integer_sequence_3<usize>,
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaCurrentContextSlotNoCell => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::LdaCurrentContextSlotNoCell as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaCurrentContextSlot => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::LdaCurrentContextSlot as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaImmutableCurrentContextSlot => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::LdaImmutableCurrentContextSlot as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Star => {
            update_liveness_bytecode_array_iterator_is_first_update::<
                { Bytecode::Star as u8 },
                { OperandType::RegOut as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Mov => {
            update_liveness_bytecode_array_iterator_is_first_update_2::<
                { Bytecode::Mov as u8 },
                integer_sequence_2<usize>,
                { OperandType::RegOut as u8 },
                1,
                1,
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::PushContext => {
            update_liveness_bytecode_array_iterator_is_first_update::<
                { Bytecode::PushContext as u8 },
                { OperandType::RegOut as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::PopContext => {
            update_liveness_bytecode_array_iterator_none_is_first_update::<
                { Bytecode::PopContext as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TestReferenceEqual => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update::<
                { Bytecode::TestReferenceEqual as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TestUndetectable => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::TestUndetectable as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TestNull => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::TestNull as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TestUndefined => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::TestUndefined as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TestTypeOf => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::TestTypeOf as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaGlobal => {
            update_liveness_bytecode_array_write_accumulator::<{ Bytecode::LdaGlobal as u8 }, integer_sequence_2<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaGlobalInsideTypeof => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::LdaGlobalInsideTypeof as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::StaGlobal => {
            update_liveness_bytecode_array_is_first_update::<{ Bytecode::StaGlobal as u8 }, integer_sequence_2<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::StaContextSlotNoCell => {
            update_liveness_bytecode_liveness_is_first_update_2::<{ Bytecode::StaContextSlotNoCell as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::StaCurrentContextSlotNoCell => {
            update_liveness_bytecode_array_is_first_update::<
                { Bytecode::StaCurrentContextSlotNoCell as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::StaContextSlot => {
            update_liveness_bytecode_liveness_is_first_update_2::<{ Bytecode::StaContextSlot as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::StaCurrentContextSlot => {
            update_liveness_bytecode_array_is_first_update::<
                { Bytecode::StaCurrentContextSlot as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaLookupSlot => {
            update_liveness_bytecode_array_write_accumulator::<{ Bytecode::LdaLookupSlot as u8 }, integer_sequence_1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaLookupContextSlotNoCell => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::LdaLookupContextSlotNoCell as u8 },
                integer_sequence_3<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaLookupContextSlot => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::LdaLookupContextSlot as u8 },
                integer_sequence_3<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaLookupGlobalSlot => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::LdaLookupGlobalSlot as u8 },
                integer_sequence_3<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaLookupSlotInsideTypeof => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::LdaLookupSlotInsideTypeof as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaLookupContextSlotNoCellInsideTypeof => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::LdaLookupContextSlotNoCellInsideTypeof as u8 },
                integer_sequence_3<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaLookupContextSlotInsideTypeof => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::LdaLookupContextSlotInsideTypeof as u8 },
                integer_sequence_3<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaLookupGlobalSlotInsideTypeof => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::LdaLookupGlobalSlotInsideTypeof as u8 },
                integer_sequence_3<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::StaLookupSlot => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::StaLookupSlot as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::GetNamedProperty => {
            update_liveness_bytecode_array_iterator_write_accumulator_is_first_update::<
                { Bytecode::GetNamedProperty as u8 },
                integer_sequence_3<usize>,
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::GetNamedPropertyFromSuper => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update::<
                { Bytecode::GetNamedPropertyFromSuper as u8 },
                integer_sequence_3<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::GetKeyedProperty => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update::<
                { Bytecode::GetKeyedProperty as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::GetEnumeratedKeyedProperty => {
            update_liveness_bytecode_liveness_read_write_accumulator_is_first_update::<
                { Bytecode::GetEnumeratedKeyedProperty as u8 },
                integer_sequence_4<usize>,
                0,
                1,
                2,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::GetPrivateField => {
            update_liveness_bytecode_liveness_write_accumulator_is_first_update::<
                { Bytecode::GetPrivateField as u8 },
                integer_sequence_5<usize>,
                { OperandType::Reg as u8 },
                3,
                3,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaModuleVariable => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::LdaModuleVariable as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::StaModuleVariable => {
            update_liveness_bytecode_array_is_first_update::<
                { Bytecode::StaModuleVariable as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::SetNamedProperty => {
            update_liveness_bytecode_liveness_is_first_update_2::<{ Bytecode::SetNamedProperty as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::DefineNamedOwnProperty => {
            update_liveness_bytecode_liveness_is_first_update_2::<{ Bytecode::DefineNamedOwnProperty as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::DefineNamedOwnPropertyInLiteral => {
            update_liveness_bytecode_liveness_is_first_update_2::<{ Bytecode::DefineNamedOwnPropertyInLiteral as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::SetKeyedProperty => {
            update_liveness_bytecode_liveness_is_first_update::<
                { Bytecode::SetKeyedProperty as u8 },
                integer_sequence_3<usize>,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::DefineKeyedOwnProperty => {
            update_liveness_bytecode_liveness_is_first_update::<
                { Bytecode::DefineKeyedOwnProperty as u8 },
                integer_sequence_4<usize>,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::StaInArrayLiteral => {
            update_liveness_bytecode_liveness_is_first_update::<
                { Bytecode::StaInArrayLiteral as u8 },
                integer_sequence_3<usize>,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::DefineKeyedOwnPropertyInLiteral => {
            update_liveness_bytecode_liveness_is_first_update::<
                { Bytecode::DefineKeyedOwnPropertyInLiteral as u8 },
                integer_sequence_4<usize>,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::SetPrototypeProperties => {
            update_liveness_bytecode_array_is_first_update::<
                { Bytecode::SetPrototypeProperties as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::SetPrivateField => {
            update_liveness_bytecode_liveness_is_first_update::<
                { Bytecode::SetPrivateField as u8 },
                integer_sequence_5<usize>,
                3,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Add => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update::<
                { Bytecode::Add as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Sub => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update::<
                { Bytecode::Sub as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Mul => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update::<
                { Bytecode::Mul as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Div => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update::<
                { Bytecode::Div as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Mod => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update::<
                { Bytecode::Mod as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Exp => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update::<
                { Bytecode::Exp as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::BitwiseOr => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update::<
                { Bytecode::BitwiseOr as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::BitwiseXor => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update::<
                { Bytecode::BitwiseXor as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::BitwiseAnd => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update::<
                { Bytecode::BitwiseAnd as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ShiftLeft => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update::<
                { Bytecode::ShiftLeft as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ShiftRight => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update::<
                { Bytecode::ShiftRight as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ShiftRightLogical => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update::<
                { Bytecode::ShiftRightLogical as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Add_StringConstant_Internalize => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update::<
                { Bytecode::Add_StringConstant_Internalize as u8 },
                integer_sequence_3<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::AddSmi => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::AddSmi as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::SubSmi => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::SubSmi as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::MulSmi => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::MulSmi as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::DivSmi => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::DivSmi as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ModSmi => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::ModSmi as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ExpSmi => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::ExpSmi as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::BitwiseOrSmi => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::BitwiseOrSmi as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::BitwiseXorSmi => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::BitwiseXorSmi as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::BitwiseAndSmi => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::BitwiseAndSmi as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ShiftLeftSmi => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::ShiftLeftSmi as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ShiftRightSmi => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::ShiftRightSmi as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ShiftRightLogicalSmi => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::ShiftRightLogicalSmi as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Inc => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::Inc as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Dec => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::Dec as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Negate => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::Negate as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::BitwiseNot => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::BitwiseNot as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ToBooleanLogicalNot => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::ToBooleanLogicalNot as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LogicalNot => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::LogicalNot as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TypeOf => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::TypeOf as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::DeletePropertyStrict => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update::<
                { Bytecode::DeletePropertyStrict as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::DeletePropertySloppy => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update::<
                { Bytecode::DeletePropertySloppy as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::GetSuperConstructor => {
            update_liveness_bytecode_array_iterator_is_first_update::<
                { Bytecode::GetSuperConstructor as u8 },
                { OperandType::RegOut as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::FindNonDefaultConstructorOrConstruct => {
            update_liveness_bytecode_liveness_is_first_update_3::<
                { Bytecode::FindNonDefaultConstructorOrConstruct as u8 },
                { implicit_register_use::NONE },
                { OperandType::Reg as u8 },
                { OperandType::RegOutPair as u8 },
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CallAnyReceiver => {
            update_liveness_bytecode_liveness_write_accumulator_is_first_update::<
                { Bytecode::CallAnyReceiver as u8 },
                integer_sequence_4<usize>,
                { OperandType::RegList as u8 },
                1,
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CallProperty => {
            update_liveness_bytecode_liveness_write_accumulator_is_first_update::<
                { Bytecode::CallProperty as u8 },
                integer_sequence_4<usize>,
                { OperandType::RegList as u8 },
                1,
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CallProperty0 => {
            update_liveness_bytecode_liveness_write_accumulator_is_first_update::<
                { Bytecode::CallProperty0 as u8 },
                integer_sequence_3<usize>,
                { OperandType::Reg as u8 },
                1,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CallProperty1 => {
            update_liveness_is_first_update::<
                { Bytecode::CallProperty1 as u8 },
                { implicit_register_use::WRITE_ACCUMULATOR },
                { OperandType::Reg as u8 },
                { OperandType::Reg as u8 },
                { OperandType::FeedbackSlot as u8 },
                2,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CallProperty2 => {
            update_liveness_reg_is_first_update(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CallUndefinedReceiver => {
            update_liveness_bytecode_liveness_write_accumulator_is_first_update::<
                { Bytecode::CallUndefinedReceiver as u8 },
                integer_sequence_4<usize>,
                { OperandType::RegList as u8 },
                1,
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CallUndefinedReceiver0 => {
            update_liveness_bytecode_array_iterator_write_accumulator_is_first_update::<
                { Bytecode::CallUndefinedReceiver0 as u8 },
                integer_sequence_2<usize>,
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CallUndefinedReceiver1 => {
            update_liveness_bytecode_liveness_write_accumulator_is_first_update::<
                { Bytecode::CallUndefinedReceiver1 as u8 },
                integer_sequence_3<usize>,
                { OperandType::Reg as u8 },
                1,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CallUndefinedReceiver2 => {
            update_liveness_is_first_update::<
                { Bytecode::CallUndefinedReceiver2 as u8 },
                { implicit_register_use::WRITE_ACCUMULATOR },
                { OperandType::Reg as u8 },
                { OperandType::Reg as u8 },
                { OperandType::FeedbackSlot as u8 },
                2,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CallWithSpread => {
            update_liveness_bytecode_liveness_write_accumulator_is_first_update::<
                { Bytecode::CallWithSpread as u8 },
                integer_sequence_4<usize>,
                { OperandType::RegList as u8 },
                1,
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CallRuntime => {
            update_liveness_bytecode_array_iterator_write_accumulator_is_first_update::<
                { Bytecode::CallRuntime as u8 },
                integer_sequence_3<usize>,
                { OperandType::RegList as u8 },
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CallRuntimeForPair => {
            update_liveness_bytecode_array_iterator_is_first_update_2::<
                { Bytecode::CallRuntimeForPair as u8 },
                integer_sequence_4<usize>,
                { OperandType::RegOutPair as u8 },
                3,
                3,
                { OperandType::RegList as u8 },
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CallJSRuntime => {
            update_liveness_bytecode_array_iterator_write_accumulator_is_first_update::<
                { Bytecode::CallJSRuntime as u8 },
                integer_sequence_3<usize>,
                { OperandType::RegList as u8 },
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::InvokeIntrinsic => {
            update_liveness_bytecode_array_iterator_write_accumulator_is_first_update::<
                { Bytecode::InvokeIntrinsic as u8 },
                integer_sequence_3<usize>,
                { OperandType::RegList as u8 },
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Construct => {
            update_liveness_bytecode_liveness_state_is_first_update::<
                { Bytecode::Construct as u8 },
                { OperandType::RegList as u8 },
                integer_sequence_4<usize>,
                0,
                1,
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ConstructWithSpread => {
            update_liveness_bytecode_liveness_state_is_first_update::<
                { Bytecode::ConstructWithSpread as u8 },
                { OperandType::RegList as u8 },
                integer_sequence_4<usize>,
                0,
                1,
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ConstructForwardAllArgs => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update::<
                { Bytecode::ConstructForwardAllArgs as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TestEqual => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update::<
                { Bytecode::TestEqual as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TestEqualStrict => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update::<
                { Bytecode::TestEqualStrict as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TestLessThan => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update::<
                { Bytecode::TestLessThan as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TestGreaterThan => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update::<
                { Bytecode::TestGreaterThan as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TestLessThanOrEqual => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update::<
                { Bytecode::TestLessThanOrEqual as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TestGreaterThanOrEqual => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update::<
                { Bytecode::TestGreaterThanOrEqual as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TestInstanceOf => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update::<
                { Bytecode::TestInstanceOf as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TestIn => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update::<
                { Bytecode::TestIn as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ToName => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::ToName as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ToNumber => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::ToNumber as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ToNumeric => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::ToNumeric as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ToObject => {
            update_liveness_bytecode_array_iterator_is_first_update::<
                { Bytecode::ToObject as u8 },
                { OperandType::RegOut as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ToString => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::ToString as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ToBoolean => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::ToBoolean as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CreateRegExpLiteral => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::CreateRegExpLiteral as u8 },
                integer_sequence_3<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CreateArrayLiteral => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::CreateArrayLiteral as u8 },
                integer_sequence_3<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CreateArrayFromIterable => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::CreateArrayFromIterable as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CreateEmptyArrayLiteral => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::CreateEmptyArrayLiteral as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CreateObjectLiteral => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::CreateObjectLiteral as u8 },
                integer_sequence_3<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CreateEmptyObjectLiteral => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::CreateEmptyObjectLiteral as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CloneObject => {
            update_liveness_bytecode_array_iterator_write_accumulator_is_first_update::<
                { Bytecode::CloneObject as u8 },
                integer_sequence_3<usize>,
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::GetTemplateObject => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::GetTemplateObject as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CreateClosure => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::CreateClosure as u8 },
                integer_sequence_3<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CreateBlockContext => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::CreateBlockContext as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CreateCatchContext => {
            update_liveness_bytecode_array_iterator_write_accumulator_is_first_update::<
                { Bytecode::CreateCatchContext as u8 },
                integer_sequence_2<usize>,
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CreateFunctionContext => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::CreateFunctionContext as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CreateFunctionContextWithCells => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::CreateFunctionContextWithCells as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CreateEvalContext => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::CreateEvalContext as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CreateWithContext => {
            update_liveness_bytecode_array_iterator_write_accumulator_is_first_update::<
                { Bytecode::CreateWithContext as u8 },
                integer_sequence_2<usize>,
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CreateMappedArguments => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::CreateMappedArguments as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CreateUnmappedArguments => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::CreateUnmappedArguments as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CreateRestParameter => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::CreateRestParameter as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::JumpLoop => {
            update_liveness_bytecode_array_is_first_update_2::<{ Bytecode::JumpLoop as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Jump => {
            update_liveness_bytecode_array_is_first_update_2::<{ Bytecode::Jump as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpConstant => {
            update_liveness_bytecode_array_is_first_update_2::<{ Bytecode::JumpConstant as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfNullConstant => {
            update_liveness_bytecode_array_is_first_update::<{ Bytecode::JumpIfNullConstant as u8 }, integer_sequence_1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfNotNullConstant => {
            update_liveness_bytecode_array_is_first_update::<
                { Bytecode::JumpIfNotNullConstant as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::JumpIfUndefinedConstant => {
            update_liveness_bytecode_array_is_first_update::<
                { Bytecode::JumpIfUndefinedConstant as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::JumpIfNotUndefinedConstant => {
            update_liveness_bytecode_array_is_first_update::<
                { Bytecode::JumpIfNotUndefinedConstant as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::JumpIfUndefinedOrNullConstant => {
            update_liveness_bytecode_array_is_first_update::<
                { Bytecode::JumpIfUndefinedOrNullConstant as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::JumpIfTrueConstant => {
            update_liveness_bytecode_array_is_first_update::<{ Bytecode::JumpIfTrueConstant as u8 }, integer_sequence_1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfFalseConstant => {
            update_liveness_bytecode_array_is_first_update::<{ Bytecode::JumpIfFalseConstant as u8 }, integer_sequence_1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfJSReceiverConstant => {
            update_liveness_bytecode_array_is_first_update::<
                { Bytecode::JumpIfJSReceiverConstant as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::JumpIfForInDoneConstant => {
            update_liveness_bytecode_liveness_none_is_first_update::<{ Bytecode::JumpIfForInDoneConstant as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfToBooleanTrueConstant => {
            update_liveness_bytecode_array_is_first_update::<
                { Bytecode::JumpIfToBooleanTrueConstant as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::JumpIfToBooleanFalseConstant => {
            update_liveness_bytecode_array_is_first_update::<
                { Bytecode::JumpIfToBooleanFalseConstant as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::JumpIfToBooleanTrue => {
            update_liveness_bytecode_array_is_first_update::<{ Bytecode::JumpIfToBooleanTrue as u8 }, integer_sequence_1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfToBooleanFalse => {
            update_liveness_bytecode_array_is_first_update::<
                { Bytecode::JumpIfToBooleanFalse as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::JumpIfTrue => {
            update_liveness_bytecode_array_is_first_update::<{ Bytecode::JumpIfTrue as u8 }, integer_sequence_1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfFalse => {
            update_liveness_bytecode_array_is_first_update::<{ Bytecode::JumpIfFalse as u8 }, integer_sequence_1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfNull => {
            update_liveness_bytecode_array_is_first_update::<{ Bytecode::JumpIfNull as u8 }, integer_sequence_1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfNotNull => {
            update_liveness_bytecode_array_is_first_update::<{ Bytecode::JumpIfNotNull as u8 }, integer_sequence_1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfUndefined => {
            update_liveness_bytecode_array_is_first_update::<{ Bytecode::JumpIfUndefined as u8 }, integer_sequence_1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfNotUndefined => {
            update_liveness_bytecode_array_is_first_update::<{ Bytecode::JumpIfNotUndefined as u8 }, integer_sequence_1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfUndefinedOrNull => {
            update_liveness_bytecode_array_is_first_update::<
                { Bytecode::JumpIfUndefinedOrNull as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::JumpIfJSReceiver => {
            update_liveness_bytecode_array_is_first_update::<{ Bytecode::JumpIfJSReceiver as u8 }, integer_sequence_1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::JumpIfForInDone => {
            update_liveness_bytecode_liveness_none_is_first_update::<{ Bytecode::JumpIfForInDone as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::SwitchOnSmiNoFeedback => {
            update_liveness_bytecode_array_is_first_update::<
                { Bytecode::SwitchOnSmiNoFeedback as u8 },
                integer_sequence_3<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ForInEnumerate => {
            update_liveness_bytecode_array_iterator_write_accumulator_is_first_update::<
                { Bytecode::ForInEnumerate as u8 },
                integer_sequence_1,
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ForInPrepare => {
            update_liveness_bytecode_array_iterator_is_first_update::<
                { Bytecode::ForInPrepare as u8 },
                { OperandType::RegOutTriple as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ForInNext => {
            update_liveness_is_first_update::<
                { Bytecode::ForInNext as u8 },
                { implicit_register_use::WRITE_ACCUMULATOR },
                { OperandType::Reg as u8 },
                { OperandType::RegPair as u8 },
                { OperandType::FeedbackSlot as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ForInStep => {
            update_liveness_bytecode_array_iterator_is_first_update_2::<
                { Bytecode::ForInStep as u8 },
                integer_sequence_1,
                { OperandType::RegInOut as u8 },
                0,
                0,
                { OperandType::RegInOut as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ForOfNext => {
            update_liveness_bytecode_liveness_write_accumulator_is_first_update::<
                { Bytecode::ForOfNext as u8 },
                integer_sequence_3<usize>,
                { OperandType::Reg as u8 },
                1,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::SetPendingMessage => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::SetPendingMessage as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Throw => {
            update_liveness_bytecode_array_is_first_update::<{ Bytecode::Throw as u8 }, integer_sequence<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ReThrow => {
            update_liveness_bytecode_array_is_first_update::<{ Bytecode::ReThrow as u8 }, integer_sequence<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Return => {
            update_liveness_bytecode_array_is_first_update::<{ Bytecode::Return as u8 }, integer_sequence<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ThrowReferenceErrorIfTdzHole => {
            update_liveness_bytecode_array_is_first_update::<
                { Bytecode::ThrowReferenceErrorIfTdzHole as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ThrowSuperNotCalledIfTdzHole => {
            update_liveness_bytecode_array_is_first_update::<
                { Bytecode::ThrowSuperNotCalledIfTdzHole as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ThrowSuperAlreadyCalledIfNotTdzHole => {
            update_liveness_bytecode_array_is_first_update::<
                { Bytecode::ThrowSuperAlreadyCalledIfNotTdzHole as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ThrowIfNotSuperConstructor => {
            update_liveness_bytecode_array_iterator_none_is_first_update::<
                { Bytecode::ThrowIfNotSuperConstructor as u8 },
                integer_sequence_1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::SwitchOnGeneratorState => {
            update_liveness_bytecode_array_iterator_none_is_first_update::<
                { Bytecode::SwitchOnGeneratorState as u8 },
                integer_sequence_3<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::SuspendGenerator => {
            update_liveness_is_first_update::<
                { Bytecode::SuspendGenerator as u8 },
                { implicit_register_use::READ_ACCUMULATOR },
                { OperandType::RegList as u8 },
                { OperandType::RegCount as u8 },
                { OperandType::UImm as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ResumeGenerator => {
            update_liveness_bytecode_liveness_is_first_update_3::<
                { Bytecode::ResumeGenerator as u8 },
                { implicit_register_use::WRITE_ACCUMULATOR },
                { OperandType::RegOutList as u8 },
                { OperandType::RegCount as u8 },
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::GetIterator => {
            update_liveness_bytecode_array_iterator_write_accumulator_is_first_update::<
                { Bytecode::GetIterator as u8 },
                integer_sequence_3<usize>,
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ArrayDestructure => {
            update_liveness_bytecode_array_iterator_is_first_update::<
                { Bytecode::ArrayDestructure as u8 },
                { OperandType::RegOutList as u8 },
                integer_sequence_2<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Debugger => {
            update_liveness_bytecode_array_is_first_update_2::<{ Bytecode::Debugger as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::IncBlockCounter => {
            update_liveness_bytecode_array_is_first_update_2::<{ Bytecode::IncBlockCounter as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Abort => {
            update_liveness_bytecode_array_is_first_update_2::<{ Bytecode::Abort as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Star15 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_is_first_update::<
                { Bytecode::Star15 as u8 },
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Star14 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_is_first_update::<
                { Bytecode::Star14 as u8 },
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Star13 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_is_first_update::<
                { Bytecode::Star13 as u8 },
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Star12 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_is_first_update::<
                { Bytecode::Star12 as u8 },
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Star11 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_is_first_update::<
                { Bytecode::Star11 as u8 },
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Star10 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_is_first_update::<
                { Bytecode::Star10 as u8 },
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Star9 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_is_first_update::<{ Bytecode::Star9 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Star8 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_is_first_update::<{ Bytecode::Star8 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Star7 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_is_first_update::<{ Bytecode::Star7 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Star6 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_is_first_update::<{ Bytecode::Star6 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Star5 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_is_first_update::<{ Bytecode::Star5 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Star4 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_is_first_update::<{ Bytecode::Star4 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Star3 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_is_first_update::<{ Bytecode::Star3 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Star2 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_is_first_update::<{ Bytecode::Star2 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Star1 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_is_first_update::<{ Bytecode::Star1 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Star0 => {
            update_liveness_bytecode_array_read_accumulator_write_short_star_is_first_update::<{ Bytecode::Star0 as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Illegal => {
            update_liveness_bytecode_array_is_first_update_2::<{ Bytecode::Illegal as u8 }>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
    }
}

pub unsafe fn update_assignments(
    bytecode: Bytecode,
    assignments: Ptr<BytecodeLoopAssignments>,
    iterator: Ptr<BytecodeArrayIterator>,
) {
    let num_operands = Bytecodes::number_of_operands(bytecode);
    let operand_types = Bytecodes::get_operand_types(bytecode);
    let mut i: i32 = 0;
    while i < num_operands {
        match *operand_types.offset(i as isize) {
            OperandType::RegInOut | OperandType::RegOut => {
                (*assignments).add(iterator.get_register_operand(i));
            }
            OperandType::RegOutList => {
                let r = iterator.get_register_operand(i);
                i += 1;
                let reg_count = iterator.get_register_count_operand(i);
                assignments.add_list(r, reg_count);
            }
            OperandType::RegOutPair => {
                assignments.add_list(iterator.get_register_operand(i), 2);
            }
            OperandType::RegOutTriple => {
                assignments.add_list(iterator.get_register_operand(i), 3);
            }
            // DCHECK(!Bytecodes::is_register_output_operand_type(operand_types[i]));
            _ => {}
        }
        i = i.wrapping_add(1);
    }
    if Bytecodes::writes_implicit_register(bytecode) {
        (*assignments).add(Register::from_short_star(bytecode));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisImpl {
    pub res: Ptr<BytecodeAnalysis>,
    pub zone: Ptr<Zone>,
    pub bytecode_array: Handle_2<BytecodeArray>,
    /// LoopInfos stored in visit order (reverse order of loop ends). Will be
    /// re-sorted after analysis and passed to the BytecodeAnalysis in loop start
    /// order.
    pub loop_infos: ZoneVector<LoopInfo>,
    pub loop_stack: ZoneStack<LoopStackEntry>,
    pub loop_end_index_queue: IntVector,
    pub iterator: BytecodeArrayRandomIterator,
}

impl BytecodeAnalysisImpl {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.iterator.destroy();
        self.loop_stack.destroy::<64, 64>();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopStackEntry {
    pub header_offset: i32,
    pub loop_info_index: i32,
}

impl BytecodeAnalysisImpl {
    #[inline]
    pub unsafe fn construct(
        &self,
        res: Ptr<BytecodeAnalysis>,
        bytecode_array: Handle_2<BytecodeArray>,
        zone: Ptr<Zone>,
    ) {
        self.m().res = res;
        self.m().zone = zone;
        self.m().bytecode_array = bytecode_array;
        self.m().loop_infos = ZoneVector::<LoopInfo>::new(zone);
        self.m().loop_stack = ZoneStack::<LoopStackEntry>::new(zone);
        self.m().loop_end_index_queue = IntVector::new(zone);
        self.iterator.construct(bytecode_array, zone);
    }

    #[inline]
    pub unsafe fn push_loop(&self, mut loop_header: i32, mut loop_end: i32, mut jump_loop_offset: i32) {
        rt::dcheck!(loop_header < loop_end);
        // DCHECK_LT(loop_stack.top().header_offset, loop_header);
        // DCHECK_EQ(res.end_to_header.find(loop_end), res.end_to_header.end());
        // DCHECK_EQ(std::ranges::find(loop_infos, loop_header, &LoopInfo::loop_start), loop_infos.end());
        let mut parent_offset = self.loop_stack.top_mut().header_offset;
        self.res.end_to_header.insert_pair_2(Ptr::to(&mut pair::with_u1(loop_end, loop_header)));
        self.loop_infos.emplace_back_i32_ref(
            parent_offset.p(),
            loop_header.p(),
            loop_end.p(),
            jump_loop_offset.p(),
            Ptr::to(&mut self.bytecode_array().parameter_count()),
            Ptr::to(&mut self.bytecode_array().register_count()),
            Ptr::to(&mut self.zone()),
        );
        if self.loop_stack.top_mut().header_offset >= 0 {
            self.loop_infos.index_mut(self.loop_stack.top_mut().loop_info_index as usize).mark_not_innermost();
        }
        self.loop_stack.push(Ptr::to(&mut LoopStackEntry {
            header_offset: loop_header,
            loop_info_index: self.loop_infos.size().wrapping_sub(1) as i32,
        }));
    }

    #[inline]
    pub unsafe fn analyze_liveness(&self) -> bool { self.res.analyze_liveness }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }

    #[inline]
    pub unsafe fn bytecode_array(&self) -> DirectHandle<BytecodeArray> {
        DirectHandle::from_handle(self.bytecode_array)
    }

    #[inline]
    pub unsafe fn liveness_map(&self) -> Ptr<BytecodeLivenessMap> { self.res.liveness_map.deref_mut_2() }
}

impl rt::Destroy for BytecodeAnalysisImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeAnalysisImpl) { BytecodeAnalysisImpl::destroy(&*this) }
}

impl BytecodeAnalysisImpl {
    #[inline]
    pub unsafe fn analyze_bc_in_loop(&self, current_offset: i32, current_loop_info: Ptr<LoopInfo>) {
        let suspend_id = self.iterator.get_unsigned_immediate_operand(3) as i32;
        let resume_offset = current_offset.wrapping_add(self.iterator.current_bytecode_size());
        current_loop_info.add_resume_target(Ptr::to(&mut ResumeJumpTarget::leaf(suspend_id, resume_offset)));
    }

    #[inline]
    pub unsafe fn analyze_bc_in_loop_resume_generator(&self, current_offset: i32, current_loop_info: Ptr<LoopInfo>) {
        current_loop_info.mark_resumable();
    }

    pub unsafe fn analyze(&self) {
        rt::dcheck!(self.res.bytecode_count == -1);
        self.res.m().bytecode_count = self.iterator.size();
        self.loop_stack.push(Ptr::to(&mut LoopStackEntry { header_offset: -1, loop_info_index: -1 }));
        let mut next_bytecode_in_liveness: Ptr<BytecodeLivenessState> = Ptr::null();
        let osr_loop_end_offset_ = self.res.osr_bailout_id.to_int();
        rt::dcheck!((osr_loop_end_offset_ < 0) == self.res.osr_bailout_id.is_none());
        if self.analyze_liveness() {
            self.res.liveness_map.emplace_4(Ptr::to(&mut self.bytecode_array().length()), Ptr::to(&mut self.zone()));
        }
        self.iterator.go_to_end();
        while self.iterator.is_valid() {
            let bytecode = self.iterator.current_bytecode();
            let current_offset = self.iterator.current_offset();
            if matches!(bytecode, Bytecode::JumpLoop) {
                // Every byte up to and including the last byte within the backwards jump
                // instruction is considered part of the loop, set loop end accordingly.
                let loop_end = current_offset.wrapping_add(self.iterator.current_bytecode_size());
                let loop_header = self.iterator.get_jump_target_offset();
                self.push_loop(loop_header, loop_end, current_offset);
                if current_offset == osr_loop_end_offset_ {
                    self.res.m().osr_entry_point = loop_header;
                } else if current_offset < osr_loop_end_offset_ {
                    // Assert that we've found the osr_entry_point if we've gone past the
                    // osr_loop_end_offset. Note, we are iterating the bytecode in reverse,
                    // so the less-than in the above condition is correct.
                    rt::dcheck!(0 <= self.res.osr_entry_point);
                }
                // Save the index so that we can do another pass later.
                if self.analyze_liveness() {
                    self.loop_end_index_queue.push_back(Ptr::to(&mut self.iterator.current_index()));
                }
            }
            // We have to pop from loop_stack if:
            // 1) We entered the body of the loop
            // 2) If we have a JumpLoop that jumps to itself (i.e an empty loop)
            let in_loop = self.loop_stack.size() > 1
                && (!matches!(bytecode, Bytecode::JumpLoop)
                    || self.iterator.get_jump_target_offset() == current_offset);
            if in_loop {
                let current_loop = self.loop_stack.top_mut();
                let current_loop_info = self.loop_infos.index_mut(current_loop.loop_info_index as usize);
                // TODO(leszeks): Ideally, we'd only set values that were assigned in
                // the loop *and* are live when the loop exits. However, this requires
                // tracking the out-liveness of *all* loop exits, which is not
                // information we currently have.
                update_assignments(bytecode, current_loop_info.assignments_mut(), self.iterator.base.p());
                match bytecode {
                    Bytecode::Wide => {}
                    Bytecode::ExtraWide => {}
                    Bytecode::DebugBreakWide => {}
                    Bytecode::DebugBreakExtraWide => {}
                    Bytecode::DebugBreak0 => {}
                    Bytecode::DebugBreak1 => {}
                    Bytecode::DebugBreak2 => {}
                    Bytecode::DebugBreak3 => {}
                    Bytecode::DebugBreak4 => {}
                    Bytecode::DebugBreak5 => {}
                    Bytecode::DebugBreak6 => {}
                    Bytecode::Ldar => {}
                    Bytecode::LdaZero => {}
                    Bytecode::LdaSmi => {}
                    Bytecode::LdaUndefined => {}
                    Bytecode::LdaNull => {}
                    Bytecode::LdaTheHole => {}
                    Bytecode::LdaTdzHole => {}
                    Bytecode::LdaTrue => {}
                    Bytecode::LdaFalse => {}
                    Bytecode::LdaConstant => {}
                    Bytecode::LdaContextSlotNoCell => {}
                    Bytecode::LdaContextSlot => {}
                    Bytecode::LdaImmutableContextSlot => {}
                    Bytecode::LdaCurrentContextSlotNoCell => {}
                    Bytecode::LdaCurrentContextSlot => {}
                    Bytecode::LdaImmutableCurrentContextSlot => {}
                    Bytecode::Star => {}
                    Bytecode::Mov => {}
                    Bytecode::PushContext => {}
                    Bytecode::PopContext => {}
                    Bytecode::TestReferenceEqual => {}
                    Bytecode::TestUndetectable => {}
                    Bytecode::TestNull => {}
                    Bytecode::TestUndefined => {}
                    Bytecode::TestTypeOf => {}
                    Bytecode::LdaGlobal => {}
                    Bytecode::LdaGlobalInsideTypeof => {}
                    Bytecode::StaGlobal => {}
                    Bytecode::StaContextSlotNoCell => {}
                    Bytecode::StaCurrentContextSlotNoCell => {}
                    Bytecode::StaContextSlot => {}
                    Bytecode::StaCurrentContextSlot => {}
                    Bytecode::LdaLookupSlot => {}
                    Bytecode::LdaLookupContextSlotNoCell => {}
                    Bytecode::LdaLookupContextSlot => {}
                    Bytecode::LdaLookupGlobalSlot => {}
                    Bytecode::LdaLookupSlotInsideTypeof => {}
                    Bytecode::LdaLookupContextSlotNoCellInsideTypeof => {}
                    Bytecode::LdaLookupContextSlotInsideTypeof => {}
                    Bytecode::LdaLookupGlobalSlotInsideTypeof => {}
                    Bytecode::StaLookupSlot => {}
                    Bytecode::GetNamedProperty => {}
                    Bytecode::GetNamedPropertyFromSuper => {}
                    Bytecode::GetKeyedProperty => {}
                    Bytecode::GetEnumeratedKeyedProperty => {}
                    Bytecode::GetPrivateField => {}
                    Bytecode::LdaModuleVariable => {}
                    Bytecode::StaModuleVariable => {}
                    Bytecode::SetNamedProperty => {}
                    Bytecode::DefineNamedOwnProperty => {}
                    Bytecode::DefineNamedOwnPropertyInLiteral => {}
                    Bytecode::SetKeyedProperty => {}
                    Bytecode::DefineKeyedOwnProperty => {}
                    Bytecode::StaInArrayLiteral => {}
                    Bytecode::DefineKeyedOwnPropertyInLiteral => {}
                    Bytecode::SetPrototypeProperties => {}
                    Bytecode::SetPrivateField => {}
                    Bytecode::Add => {}
                    Bytecode::Sub => {}
                    Bytecode::Mul => {}
                    Bytecode::Div => {}
                    Bytecode::Mod => {}
                    Bytecode::Exp => {}
                    Bytecode::BitwiseOr => {}
                    Bytecode::BitwiseXor => {}
                    Bytecode::BitwiseAnd => {}
                    Bytecode::ShiftLeft => {}
                    Bytecode::ShiftRight => {}
                    Bytecode::ShiftRightLogical => {}
                    Bytecode::Add_StringConstant_Internalize => {}
                    Bytecode::AddSmi => {}
                    Bytecode::SubSmi => {}
                    Bytecode::MulSmi => {}
                    Bytecode::DivSmi => {}
                    Bytecode::ModSmi => {}
                    Bytecode::ExpSmi => {}
                    Bytecode::BitwiseOrSmi => {}
                    Bytecode::BitwiseXorSmi => {}
                    Bytecode::BitwiseAndSmi => {}
                    Bytecode::ShiftLeftSmi => {}
                    Bytecode::ShiftRightSmi => {}
                    Bytecode::ShiftRightLogicalSmi => {}
                    Bytecode::Inc => {}
                    Bytecode::Dec => {}
                    Bytecode::Negate => {}
                    Bytecode::BitwiseNot => {}
                    Bytecode::ToBooleanLogicalNot => {}
                    Bytecode::LogicalNot => {}
                    Bytecode::TypeOf => {}
                    Bytecode::DeletePropertyStrict => {}
                    Bytecode::DeletePropertySloppy => {}
                    Bytecode::GetSuperConstructor => {}
                    Bytecode::FindNonDefaultConstructorOrConstruct => {}
                    Bytecode::CallAnyReceiver => {}
                    Bytecode::CallProperty => {}
                    Bytecode::CallProperty0 => {}
                    Bytecode::CallProperty1 => {}
                    Bytecode::CallProperty2 => {}
                    Bytecode::CallUndefinedReceiver => {}
                    Bytecode::CallUndefinedReceiver0 => {}
                    Bytecode::CallUndefinedReceiver1 => {}
                    Bytecode::CallUndefinedReceiver2 => {}
                    Bytecode::CallWithSpread => {}
                    Bytecode::CallRuntime => {}
                    Bytecode::CallRuntimeForPair => {}
                    Bytecode::CallJSRuntime => {}
                    Bytecode::InvokeIntrinsic => {}
                    Bytecode::Construct => {}
                    Bytecode::ConstructWithSpread => {}
                    Bytecode::ConstructForwardAllArgs => {}
                    Bytecode::TestEqual => {}
                    Bytecode::TestEqualStrict => {}
                    Bytecode::TestLessThan => {}
                    Bytecode::TestGreaterThan => {}
                    Bytecode::TestLessThanOrEqual => {}
                    Bytecode::TestGreaterThanOrEqual => {}
                    Bytecode::TestInstanceOf => {}
                    Bytecode::TestIn => {}
                    Bytecode::ToName => {}
                    Bytecode::ToNumber => {}
                    Bytecode::ToNumeric => {}
                    Bytecode::ToObject => {}
                    Bytecode::ToString => {}
                    Bytecode::ToBoolean => {}
                    Bytecode::CreateRegExpLiteral => {}
                    Bytecode::CreateArrayLiteral => {}
                    Bytecode::CreateArrayFromIterable => {}
                    Bytecode::CreateEmptyArrayLiteral => {}
                    Bytecode::CreateObjectLiteral => {}
                    Bytecode::CreateEmptyObjectLiteral => {}
                    Bytecode::CloneObject => {}
                    Bytecode::GetTemplateObject => {}
                    Bytecode::CreateClosure => {}
                    Bytecode::CreateBlockContext => {}
                    Bytecode::CreateCatchContext => {}
                    Bytecode::CreateFunctionContext => {}
                    Bytecode::CreateFunctionContextWithCells => {}
                    Bytecode::CreateEvalContext => {}
                    Bytecode::CreateWithContext => {}
                    Bytecode::CreateMappedArguments => {}
                    Bytecode::CreateUnmappedArguments => {}
                    Bytecode::CreateRestParameter => {}
                    Bytecode::JumpLoop => {}
                    Bytecode::Jump => {}
                    Bytecode::JumpConstant => {}
                    Bytecode::JumpIfNullConstant => {}
                    Bytecode::JumpIfNotNullConstant => {}
                    Bytecode::JumpIfUndefinedConstant => {}
                    Bytecode::JumpIfNotUndefinedConstant => {}
                    Bytecode::JumpIfUndefinedOrNullConstant => {}
                    Bytecode::JumpIfTrueConstant => {}
                    Bytecode::JumpIfFalseConstant => {}
                    Bytecode::JumpIfJSReceiverConstant => {}
                    Bytecode::JumpIfForInDoneConstant => {}
                    Bytecode::JumpIfToBooleanTrueConstant => {}
                    Bytecode::JumpIfToBooleanFalseConstant => {}
                    Bytecode::JumpIfToBooleanTrue => {}
                    Bytecode::JumpIfToBooleanFalse => {}
                    Bytecode::JumpIfTrue => {}
                    Bytecode::JumpIfFalse => {}
                    Bytecode::JumpIfNull => {}
                    Bytecode::JumpIfNotNull => {}
                    Bytecode::JumpIfUndefined => {}
                    Bytecode::JumpIfNotUndefined => {}
                    Bytecode::JumpIfUndefinedOrNull => {}
                    Bytecode::JumpIfJSReceiver => {}
                    Bytecode::JumpIfForInDone => {}
                    Bytecode::SwitchOnSmiNoFeedback => {}
                    Bytecode::ForInEnumerate => {}
                    Bytecode::ForInPrepare => {}
                    Bytecode::ForInNext => {}
                    Bytecode::ForInStep => {}
                    Bytecode::ForOfNext => {}
                    Bytecode::SetPendingMessage => {}
                    Bytecode::Throw => {}
                    Bytecode::ReThrow => {}
                    Bytecode::Return => {}
                    Bytecode::ThrowReferenceErrorIfTdzHole => {}
                    Bytecode::ThrowSuperNotCalledIfTdzHole => {}
                    Bytecode::ThrowSuperAlreadyCalledIfNotTdzHole => {}
                    Bytecode::ThrowIfNotSuperConstructor => {}
                    Bytecode::SwitchOnGeneratorState => {}
                    Bytecode::SuspendGenerator => {
                        self.analyze_bc_in_loop(current_offset, current_loop_info);
                    }
                    Bytecode::ResumeGenerator => {
                        self.analyze_bc_in_loop_resume_generator(current_offset, current_loop_info);
                    }
                    Bytecode::GetIterator => {}
                    Bytecode::ArrayDestructure => {}
                    Bytecode::Debugger => {}
                    Bytecode::IncBlockCounter => {}
                    Bytecode::Abort => {}
                    Bytecode::Star15 => {}
                    Bytecode::Star14 => {}
                    Bytecode::Star13 => {}
                    Bytecode::Star12 => {}
                    Bytecode::Star11 => {}
                    Bytecode::Star10 => {}
                    Bytecode::Star9 => {}
                    Bytecode::Star8 => {}
                    Bytecode::Star7 => {}
                    Bytecode::Star6 => {}
                    Bytecode::Star5 => {}
                    Bytecode::Star4 => {}
                    Bytecode::Star3 => {}
                    Bytecode::Star2 => {}
                    Bytecode::Star1 => {}
                    Bytecode::Star0 => {}
                    Bytecode::Illegal => {}
                }
                // If we've reached the header of the loop, pop it off the stack.
                if current_offset == current_loop.header_offset {
                    self.loop_stack.pop::<64>();
                    if self.loop_stack.size() > 1 {
                        // If there is still an outer loop, propagate inner loop assignments.
                        let parent_loop_info =
                            self.loop_infos.index_mut(self.loop_stack.top_mut().loop_info_index as usize);
                        if current_loop_info.resumable() {
                            parent_loop_info.mark_resumable();
                        }
                        parent_loop_info.assignments_mut().union_(current_loop_info.assignments_mut());
                        // Also, propagate resume targets. Instead of jumping to the target
                        // itself, the outer loop will jump to this loop header for any
                        // targets that are inside the current loop, so that this loop stays
                        // reducible. Hence, a nested loop of the form:
                        //
                        //                switch (#1 -> suspend1, #2 -> suspend2)
                        //                loop {
                        //     suspend1:    suspend #1
                        //                  loop {
                        //     suspend2:      suspend #2
                        //                  }
                        //                }
                        //
                        // becomes:
                        //
                        //                switch (#1 -> loop1, #2 -> loop1)
                        //     loop1:     loop {
                        //                  switch (#1 -> suspend1, #2 -> loop2)
                        //     suspend1:    suspend #1
                        //     loop2:       loop {
                        //                    switch (#2 -> suspend2)
                        //     suspend2:      suspend #2
                        //                  }
                        //                }
                        let range = current_loop_info.resume_jump_targets();
                        for target in rt::each(range.begin(), range.end()) {
                            parent_loop_info.add_resume_target(Ptr::to(&mut ResumeJumpTarget::at_loop_header(
                                current_offset,
                                target,
                            )));
                        }
                    } else {
                        // Otherwise, just propagate inner loop suspends to top-level.
                        let range = current_loop_info.resume_jump_targets();
                        for target in rt::each(range.begin(), range.end()) {
                            self.res
                                .resume_jump_targets
                                .push_back(Ptr::to(&mut ResumeJumpTarget::at_loop_header(current_offset, target)));
                        }
                    }
                }
            } else if matches!(bytecode, Bytecode::SuspendGenerator) {
                // If we're not in a loop, we still need to look for suspends.
                // TODO(leszeks): It would be nice to de-duplicate this with the in-loop
                // case
                let suspend_id = self.iterator.get_unsigned_immediate_operand(3) as i32;
                let resume_offset = current_offset.wrapping_add(self.iterator.current_bytecode_size());
                self.res.resume_jump_targets.push_back(Ptr::to(&mut ResumeJumpTarget::leaf(suspend_id, resume_offset)));
            }
            if self.analyze_liveness() {
                let liveness = self.liveness_map().insert_new_liveness(current_offset);
                update_liveness_bytecode_is_first_update(
                    bytecode,
                    liveness,
                    next_bytecode_in_liveness.p(),
                    self.iterator.base.p(),
                    self.bytecode_array(),
                    self.liveness_map(),
                    self.zone(),
                );
            }
            self.iterator.dec();
        }
        // Now that we've collected all the loops, re-sort them by loop start and pass
        // along to the analysis result.
        SORT.call::<_, rt::MemberFn, _, _, _>(
            self.loop_infos.p(),
            RangesLess { _empty: 0 },
            rt::MemberFn::new(LoopInfo::loop_start_plain as unsafe fn(*const LoopInfo) -> i32),
        );
        self.res.m().loop_infos = self.loop_infos.release().to_vector();
        // DCHECK_EQ(loop_stack.size(), 1u);
        // DCHECK_EQ(loop_stack.top().header_offset, -1);
        // DCHECK(ResumeJumpTargetsAreValid());
        if !self.analyze_liveness() {
            return;
        }
        // At this point, every bytecode has a valid in and out liveness, except for
        // propagating liveness across back edges (i.e. JumpLoop). Subsequent liveness
        // analysis iterations can only add additional liveness bits that are pulled
        // across these back edges.
        //
        // Furthermore, a loop header's in-liveness can only change based on any
        // bytecodes *after* the loop end --  it cannot change as a result of the
        // JumpLoop liveness being updated, as the only liveness bits than can be
        // added to the loop body are those of the loop header.
        //
        // So, if we know that the liveness of bytecodes after a loop header won't
        // change (e.g. because there are no loops in them, or we have already ensured
        // those loops are valid), we can safely update the loop end and pass over the
        // loop body, and then never have to pass over that loop end again, because we
        // have shown that its target, the loop header, can't change from the entries
        // after the loop, and can't change from any loop body pass.
        //
        // This means that in a pass, we can iterate backwards over the bytecode
        // array, process any loops that we encounter, and on subsequent passes we can
        // skip processing those loops (though we still have to process inner loops).
        //
        // Equivalently, we can queue up loop ends from back to front, and pass over
        // the loops in that order, as this preserves both the bottom-to-top and
        // outer-to-inner requirements.

        for loop_end_index in rt::values(self.loop_end_index_queue.begin_mut(), self.loop_end_index_queue.end_mut()) {
            self.iterator.go_to_index(loop_end_index);
            rt::dcheck!(matches!(BytecodeArrayIterator::current_bytecode(&self.iterator), Bytecode::JumpLoop));
            let header_offset = self.iterator.get_jump_target_offset();
            let end_offset = self.iterator.current_offset();
            let header_liveness = self.liveness_map().get_liveness_mut(header_offset);
            let end_liveness = self.liveness_map().get_liveness_mut(end_offset);
            if !end_liveness.out.union_is_changed(header_liveness.in_) {
                // Only update the loop body if the loop end liveness changed.
                continue;
            }
            end_liveness.in_.copy_from(end_liveness.out);
            next_bytecode_in_liveness = end_liveness.in_;
            // Advance into the loop body.
            self.iterator.dec();
            while self.iterator.current_offset() > header_offset {
                let bytecode = self.iterator.current_bytecode();
                let current_offset = self.iterator.current_offset();
                let liveness = self.liveness_map().get_liveness_mut(current_offset);
                update_liveness_bytecode_no_is_first_update(
                    bytecode,
                    liveness,
                    next_bytecode_in_liveness.p(),
                    self.iterator.base.p(),
                    self.bytecode_array(),
                    self.liveness_map(),
                    self.zone(),
                );
                self.iterator.dec();
            }
            // Now we are at the loop header. Since the in-liveness of the header can't
            // change, we need only to update the out-liveness.
            update_out_liveness_bytecode(
                self.iterator.current_bytecode(),
                header_liveness,
                next_bytecode_in_liveness,
                self.iterator.base.p(),
                self.bytecode_array(),
                self.liveness_map(),
                self.zone(),
            );
        }
        rt::dcheck!(self.analyze_liveness());
        if V8_FLAGS.trace_environment_liveness.to_value() {
            rt::object!(of = StdoutStream::construct());
            self.print_liveness_to(of.cast());
        }
        // DCHECK(LivenessIsValid());
    }
}

impl BytecodeAnalysis {
    /// Return true if the given offset is a loop header
    pub unsafe fn is_loop_header(&self, offset: i32) -> bool {
        let it = LOWER_BOUND.call_loop_info(
            self.loop_infos,
            offset.p(),
            RangesLess { _empty: 0 },
            rt::MemberFn::new(LoopInfo::loop_start_plain as unsafe fn(*const LoopInfo) -> i32),
        );
        it != self.loop_infos.end() && it.loop_start() == offset
    }

    /// Get the loop header offset of the containing loop for arbitrary
    /// {offset}, or -1 if the {offset} is not inside any loop.
    pub unsafe fn get_loop_offset_for(&self, offset: i32) -> i32 {
        let loop_end_to_header = self.end_to_header.upper_bound(offset.p());
        // If there is no next end => offset is not in a loop.
        if eq_tree_const_iterator(loop_end_to_header, self.end_to_header.end()) {
            return -1;
        }
        // If the header precedes the offset, this is the loop
        //
        //   .> header  <--loop_end_to_header
        //   |
        //   |  <--offset
        //   |
        //   `- end
        if loop_end_to_header.arrow().second <= offset {
            return loop_end_to_header.arrow().second;
        }
        // Otherwise there is a (potentially nested) loop after this offset.
        //
        //    <--offset
        //
        //   .> header
        //   |
        //   | .> header  <--loop_end_to_header
        //   | |
        //   | `- end
        //   |
        //   `- end
        // We just return the parent of the next loop (might be -1).
        let it = UPPER_BOUND.call(
            self.loop_infos,
            offset.p(),
            RangesLess { _empty: 0 },
            rt::MemberFn::new(LoopInfo::loop_start_plain as unsafe fn(*const LoopInfo) -> i32),
        );
        // DCHECK_NE(it, loop_infos.end());
        it.parent_offset()
    }

    /// Get the loop end offset given the header offset of an innermost loop
    pub unsafe fn get_loop_end_offset_for_innermost(&self, header_offset: i32) -> i32 {
        rt::dcheck!(self.get_loop_info_for(header_offset).innermost());
        let loop_end_to_header = self.end_to_header.upper_bound(Ptr::to(&mut header_offset.wrapping_add(1)));
        // DCHECK_EQ(loop_end_to_header->second, header_offset);
        loop_end_to_header.arrow().first
    }

    /// Get the loop info of the loop header at {header_offset}.
    pub unsafe fn get_loop_info_for(&self, header_offset: i32) -> Ptr<LoopInfo> {
        rt::dcheck!(self.is_loop_header(header_offset));
        let it = LOWER_BOUND.call_loop_info(
            self.loop_infos,
            header_offset.p(),
            RangesLess { _empty: 0 },
            rt::MemberFn::new(LoopInfo::loop_start_plain as unsafe fn(*const LoopInfo) -> i32),
        );
        rt::dcheck!(it.loop_start() == header_offset);
        it
    }

    /// Try to get the loop info of the loop header at {header_offset}, returning
    /// null if there isn't any.
    pub unsafe fn try_get_loop_info_for(&self, header_offset: i32) -> Ptr<LoopInfo> {
        let it = LOWER_BOUND.call_loop_info(
            self.loop_infos,
            header_offset.p(),
            RangesLess { _empty: 0 },
            rt::MemberFn::new(LoopInfo::loop_start_plain as unsafe fn(*const LoopInfo) -> i32),
        );
        if it == self.loop_infos.end() || it.loop_start() != header_offset {
            return Ptr::null();
        }
        it
    }

    /// Gets the in-/out-liveness for the bytecode at {offset}.
    pub unsafe fn get_in_liveness_for(&self, offset: i32) -> Ptr<BytecodeLivenessState> {
        if !self.analyze_liveness {
            return Ptr::null();
        }
        self.liveness_map().get_in_liveness(offset)
    }

    pub unsafe fn get_out_liveness_for(&self, offset: i32) -> Ptr<BytecodeLivenessState> {
        if !self.analyze_liveness {
            return Ptr::null();
        }
        self.liveness_map().get_out_liveness(offset)
    }
}

impl BytecodeAnalysisImpl {
    pub unsafe fn print_liveness_to(&self, os: Ptr<ostream>) -> Ptr<ostream> {
        rt::object!(iterator = BytecodeArrayIterator::construct(self.bytecode_array, 0));
        while !iterator.done() {
            let current_offset = iterator.current_offset();
            let in_liveness = self.res.get_in_liveness_for(current_offset);
            let out_liveness = self.res.get_out_liveness_for(current_offset);
            {
                rt::object!(string, t = to_string(in_liveness));
                let a = print_str(print_string(os, t), c" -> ".p());
                rt::object!(string, t_2 = to_string(out_liveness));
                print_str(print_str(print_string(a, t_2), c" | ".p()).shl_i32(current_offset), c": ".p());
            }
            iterator.print_current_bytecode_to(os).shl(Some(endl_plain));
            iterator.advance();
        }
        os
    }
}

impl BytecodeAnalysis {
    pub unsafe fn construct(
        &self,
        bytecode_array: Handle_2<BytecodeArray>,
        zone: Ptr<Zone>,
        osr_bailout_id: BytecodeOffset,
        analyze_liveness: bool,
    ) {
        self.m().osr_bailout_id = osr_bailout_id;
        self.m().analyze_liveness = analyze_liveness;
        self.m().resume_jump_targets = ZoneVector::<ResumeJumpTarget>::new(zone);
        self.end_to_header.construct(zone);
        self.m().loop_infos = Vector::<LoopInfo>::new();
        self.m().osr_entry_point = -1;
        self.m().liveness_map = optional_3::<BytecodeLivenessMap>::new();
        self.m().bytecode_count = -1;
        rt::object!(analysis = BytecodeAnalysisImpl::construct(self.p(), bytecode_array, zone));
        analysis.analyze();
        // DCHECK_IMPLIES(analyze_liveness, liveness_map.has_value());
        rt::dcheck!(self.bytecode_count != -1);
    }
}

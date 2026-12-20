// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/bytecode-analysis.cc, src/compiler/bytecode-analysis.h

use std::ptr;
use crate::lib::algorithm::{LOWER_BOUND, SORT, UPPER_BOUND};
use crate::lib::functional::RangesLess;
use crate::lib::map::{MapConstIteratorI32I32, MapI32I32ZoneAllocator, eq_tree_const_iterator};
use crate::lib::optional::optional;
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::stack::stack;
use crate::lib::string::string;
use crate::lib::utility::{
    integer_sequence, integer_sequence_0, integer_sequence_1, integer_sequence_2, integer_sequence_4,
    integer_sequence_5, pair,
};
use crate::src::base::logging::check_le_2;
use crate::src::base::vector::ConstVector;
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::compiler::bytecode_liveness_map::{BytecodeLiveness, BytecodeLivenessMap, BytecodeLivenessState, to_string};
use crate::src::copies::lib::ostream::endl;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::memory_pool::Ctor;
use crate::src::interpreter::bytecode_array_iterator::{
    BytecodeArrayIterator, JumpTableTargetOffsets, JumpTableTargetOffsetsIterator,
};
use crate::src::interpreter::bytecode_array_random_iterator::BytecodeArrayRandomIterator;
use crate::src::interpreter::bytecode_operands::{OperandType, implicit_register_use};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{IntVector, ZoneDeque, ZoneMapLess, ZoneStack, ZoneVector};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeLoopAssignments {
    pub parameter_count: i32,
    pub bit_vector: *mut BitVector,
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
        this: *mut Self,
        parent_offset: i32,
        loop_start: i32,
        loop_end: i32,
        jump_loop_offset: i32,
        parameter_count: i32,
        register_count: i32,
        zone: *mut Zone,
    ) {
        (*this).parent_offset = parent_offset;
        (*this).loop_start = loop_start;
        (*this).loop_end = loop_end;
        (*this).jump_loop_offset = jump_loop_offset;
        (*this).resumable = false;
        (*this).innermost = true;
        BytecodeLoopAssignments::construct(&raw mut (*this).assignments, parameter_count, register_count, zone);
        (*this).resume_jump_targets = ZoneVector::new(zone);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        parent_offset: i32,
        loop_start: i32,
        loop_end: i32,
        parameter_count: i32,
        register_count: i32,
        zone: *mut Zone,
    ) {
        Self::construct_with_register_count(
            this,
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
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).parent_offset = (*other).parent_offset;
        (*this).loop_start = (*other).loop_start;
        (*this).loop_end = (*other).loop_end;
        (*this).jump_loop_offset = (*other).jump_loop_offset;
        (*this).resumable = (*other).resumable;
        (*this).innermost = (*other).innermost;
        (*this).assignments = (*other).assignments;
        ZoneVector::construct_move(&raw mut (*this).resume_jump_targets, &raw mut (*other).resume_jump_targets);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).parent_offset = (*other).parent_offset;
        (*this).loop_start = (*other).loop_start;
        (*this).loop_end = (*other).loop_end;
        (*this).jump_loop_offset = (*other).jump_loop_offset;
        (*this).resumable = (*other).resumable;
        (*this).innermost = (*other).innermost;
        (*this).assignments = (*other).assignments;
        ZoneVector::assign_move(&raw mut (*this).resume_jump_targets, &raw mut (*other).resume_jump_targets);
        this
    }

    #[inline]
    pub unsafe fn parent_offset(this: *const Self) -> i32 { (*this).parent_offset }

    #[inline]
    pub unsafe fn loop_start(this: *const Self) -> i32 { (*this).loop_start }

    #[inline]
    pub unsafe fn loop_end(this: *const Self) -> i32 { (*this).loop_end }

    #[inline]
    pub unsafe fn jump_loop_offset(this: *const Self) -> i32 { (*this).jump_loop_offset }

    #[inline]
    pub unsafe fn resumable(this: *const Self) -> bool { (*this).resumable }

    #[inline]
    pub unsafe fn mark_resumable(this: *mut Self) { (*this).resumable = true; }

    #[inline]
    pub unsafe fn innermost(this: *const Self) -> bool { (*this).innermost }

    #[inline]
    pub unsafe fn mark_not_innermost(this: *mut Self) { (*this).innermost = false; }

    #[inline]
    pub unsafe fn resume_jump_targets(this: *const Self) -> *const ZoneVector<ResumeJumpTarget> {
        &raw const (*this).resume_jump_targets
    }

    #[inline]
    pub unsafe fn add_resume_target(this: *mut Self, target: *const ResumeJumpTarget) {
        ZoneVector::push_back_copy(&raw mut (*this).resume_jump_targets, target);
    }

    #[inline]
    pub unsafe fn assignments_mut(this: *mut Self) -> *mut BytecodeLoopAssignments { &raw mut (*this).assignments }

    #[inline]
    pub unsafe fn assignments(this: *const Self) -> *const BytecodeLoopAssignments { &raw const (*this).assignments }
}

rt::forward!(LoopInfo as Ctor<*mut LoopInfo, 0, (), (), (), (), (), (), (), (), (), ()>: ctor(this: *mut Self, other: *mut Self) = Self::construct_move);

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
    pub loop_infos: ConstVector<LoopInfo>,
    pub osr_entry_point: i32,
    pub liveness_map: optional<BytecodeLivenessMap>,
    pub bytecode_count: i32,
}

impl BytecodeAnalysis {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneMapLess::destroy(&raw mut (*this).end_to_header); }

    /// Get the top-level resume jump targets.
    #[inline]
    pub unsafe fn resume_jump_targets(this: *const Self) -> *const ZoneVector<ResumeJumpTarget> {
        &raw const (*this).resume_jump_targets
    }

    /// In the case of OSR, the analysis also computes the (bytecode offset of the)
    /// OSR entry point from the {osr_bailout_id} that was given to the
    /// constructor.
    #[inline]
    pub unsafe fn osr_entry_point(this: *const Self) -> i32 {
        check_le_2!(0, (*this).osr_entry_point, c"0 <= osr_entry_point_");
        (*this).osr_entry_point
    }

    /// Return the osr_bailout_id (for verification purposes).
    #[inline]
    pub unsafe fn osr_bailout_id(this: *const Self) -> BytecodeOffset { (*this).osr_bailout_id }

    #[inline]
    // DCHECK(analyze_liveness);
    pub unsafe fn liveness_map(this: *const Self) -> *const BytecodeLivenessMap {
        optional::deref(&raw const (*this).liveness_map)
    }
}

impl rt::Destroy for BytecodeAnalysis {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeAnalysis) { BytecodeAnalysis::destroy(this) }
}

impl BytecodeLoopAssignments {
    pub unsafe fn construct(this: *mut Self, parameter_count: i32, register_count: i32, zone: *mut Zone) {
        (*this).parameter_count = parameter_count;
        (*this).bit_vector = Zone::make_bit_vector(zone, parameter_count.wrapping_add(register_count), zone);
    }

    pub unsafe fn add(this: *mut Self, r: Register) {
        if r.is_parameter() {
            BitVector::add((*this).bit_vector, r.to_parameter_index());
        } else {
            BitVector::add((*this).bit_vector, (*this).parameter_count.wrapping_add(r.index()));
        }
    }

    pub unsafe fn add_list(this: *mut Self, r: Register, count: u32) {
        rt::dcheck!(!r.is_parameter());
        BitVector::add_with_count((*this).bit_vector, (*this).parameter_count.wrapping_add(r.index()), count as i32);
    }

    pub unsafe fn union_(this: *mut Self, other: *const Self) {
        BitVector::union_((*this).bit_vector, (*other).bit_vector);
    }

    // DCHECK_GE(index, 0);
    // DCHECK_LT(index, parameter_count());
    pub unsafe fn contains_parameter(this: *const Self, index: i32) -> bool {
        BitVector::contains((*this).bit_vector, index)
    }

    // DCHECK_GE(index, 0);
    // DCHECK_LT(index, local_count());
    pub unsafe fn contains_local(this: *const Self, index: i32) -> bool {
        BitVector::contains((*this).bit_vector, (*this).parameter_count.wrapping_add(index))
    }
}

impl ResumeJumpTarget {
    pub unsafe fn construct(this: *mut Self, suspend_id: i32, target_offset: i32, final_target_offset: i32) {
        (*this).suspend_id = suspend_id;
        (*this).target_offset = target_offset;
        (*this).final_target_offset = final_target_offset;
    }

    /// Create a resume jump target representing an actual resume.
    pub unsafe fn leaf(suspend_id: i32, target_offset: i32) -> Self {
        rt::local!(v = Self::construct(suspend_id, target_offset, target_offset));
        *v
    }

    /// Create a resume jump target at a loop header, which will have another
    /// resume jump after the loop header is crossed.
    pub unsafe fn at_loop_header(loop_header_offset: i32, next: *const Self) -> Self {
        rt::local!(v = Self::construct((*next).suspend_id(), loop_header_offset, (*next).target_offset()));
        *v
    }
}

pub unsafe fn update_in_liveness_for_out_operand_array_destructure(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    let r = BytecodeArrayIterator::get_register_operand(iterator, 0);
    let reg_count = BytecodeArrayIterator::get_register_count_operand(iterator, (0usize + 1) as i32);
    // DCHECK(!r.is_parameter());
    BytecodeLivenessState::mark_registers_dead(in_liveness, r.index(), reg_count as i32);
}

pub unsafe fn update_in_liveness_for_out_operand<const N: i32, const M: i32>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    let r = BytecodeArrayIterator::get_register_operand(iterator, N);
    // DCHECK(!r.is_parameter());
    BytecodeLivenessState::mark_registers_dead(in_liveness, r.index(), M);
}

pub unsafe fn update_in_liveness_for_out_operand_2<const N: i32>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    let r = BytecodeArrayIterator::get_register_operand(iterator, N);
    if !r.is_parameter() {
        BytecodeLivenessState::mark_register_dead(in_liveness, r.index());
    }
}

rt::forward!(*mut BytecodeLivenessState as UpdateInLivenessForOutOperand<{ Bytecode::ArrayDestructure as u8 }, { OperandType::RegOutList as u8 }, 0, 0>: update_in_liveness_for_out_operand(in_liveness: Self, iterator: *const BytecodeArrayIterator) = update_in_liveness_for_out_operand_array_destructure);

impl<const N: u8, const M: usize, const K: i32>
    UpdateInLivenessForOutOperand<N, { OperandType::RegOutPair as u8 }, M, K> for *mut BytecodeLivenessState
{
    #[inline(always)]
    unsafe fn update_in_liveness_for_out_operand(in_liveness: Self, iterator: *const BytecodeArrayIterator) {
        update_in_liveness_for_out_operand::<K, 2>(in_liveness, iterator)
    }
}

rt::forward!(*mut BytecodeLivenessState as UpdateInLivenessForOutOperand<{ Bytecode::ForInPrepare as u8 }, { OperandType::RegOutTriple as u8 }, 0, 0>: update_in_liveness_for_out_operand(in_liveness: Self, iterator: *const BytecodeArrayIterator) = update_in_liveness_for_out_operand::<0, 3>);
rt::forward!(*mut BytecodeLivenessState as UpdateInLivenessForOutOperand<{ Bytecode::ForInStep as u8 }, { OperandType::RegInOut as u8 }, 0, 0>: update_in_liveness_for_out_operand(in_liveness: Self, iterator: *const BytecodeArrayIterator) = update_in_liveness_for_out_operand_2::<0>);

impl<const N: u8, const M: usize, const K: i32> UpdateInLivenessForOutOperand<N, { OperandType::RegOut as u8 }, M, K>
    for *mut BytecodeLivenessState
{
    #[inline(always)]
    unsafe fn update_in_liveness_for_out_operand(in_liveness: Self, iterator: *const BytecodeArrayIterator) {
        update_in_liveness_for_out_operand_2::<K>(in_liveness, iterator)
    }
}

pub unsafe fn update_in_liveness_for_in_operand<const N: i32>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    let r = BytecodeArrayIterator::get_register_operand(iterator, N);
    if !r.is_parameter() {
        BytecodeLivenessState::mark_register_live(in_liveness, r.index());
    }
}

pub unsafe fn update_in_liveness_for_in_operand_reg_list(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    let r = BytecodeArrayIterator::get_register_operand(iterator, 1);
    let reg_count = BytecodeArrayIterator::get_register_count_operand(iterator, (1usize + 1) as i32);
    if !r.is_parameter() {
        BytecodeLivenessState::mark_registers_live(in_liveness, r.index(), reg_count as i32);
        // DCHECK_EQ(reg_count, 1);
    }
}

pub unsafe fn update_in_liveness_for_in_operand_reg_pair(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    let r = BytecodeArrayIterator::get_register_operand(iterator, 2);
    // DCHECK(!r.is_parameter());
    BytecodeLivenessState::mark_registers_live(in_liveness, r.index(), 2);
}

impl<const N: u8, const M: usize, const K: i32> UpdateInLivenessForInOperand<N, { OperandType::Reg as u8 }, M, K>
    for *mut BytecodeLivenessState
{
    #[inline(always)]
    unsafe fn update_in_liveness_for_in_operand(in_liveness: Self, iterator: *const BytecodeArrayIterator) {
        update_in_liveness_for_in_operand::<K>(in_liveness, iterator)
    }
}

rt::forward!(*mut BytecodeLivenessState as UpdateInLivenessForInOperand<{ Bytecode::ForInStep as u8 }, { OperandType::RegInOut as u8 }, 0, 0>: update_in_liveness_for_in_operand(in_liveness: Self, iterator: *const BytecodeArrayIterator) = update_in_liveness_for_in_operand::<0>);

impl<const N: u8> UpdateInLivenessForInOperand<N, { OperandType::RegList as u8 }, 1, 0> for *mut BytecodeLivenessState {
    #[inline(always)]
    unsafe fn update_in_liveness_for_in_operand(in_liveness: Self, iterator: *const BytecodeArrayIterator) {
        update_in_liveness_for_in_operand_reg_list(in_liveness, iterator)
    }
}

rt::forward!(*mut BytecodeLivenessState as UpdateInLivenessForInOperand<{ Bytecode::ForInNext as u8 }, { OperandType::RegPair as u8 }, 2, 0>: update_in_liveness_for_in_operand(in_liveness: Self, iterator: *const BytecodeArrayIterator) = update_in_liveness_for_in_operand_reg_pair);

pub trait UpdateInLivenessForOutOperand<const BYTECODE: u8, const OPERAND_TYPE: u8, const I: usize, const N: i32>:
    Sized
{
    unsafe fn update_in_liveness_for_out_operand(
        in_liveness: *mut BytecodeLivenessState,
        iterator: *const BytecodeArrayIterator,
    );
}

pub trait UpdateInLivenessForInOperand<const BYTECODE: u8, const OPERAND_TYPE: u8, const I: usize, const N: i32>:
    Sized
{
    unsafe fn update_in_liveness_for_in_operand(
        in_liveness: *mut BytecodeLivenessState,
        iterator: *const BytecodeArrayIterator,
    );
}

pub unsafe fn update_in_liveness_with_usize_bytecode_array_iterator_read_write_accumulator<T: Copy>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: T,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    BytecodeLivenessState::mark_accumulator_dead(in_liveness);
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    BytecodeLivenessState::mark_accumulator_live(in_liveness);
    update_in_liveness_for_in_operand::<0>(in_liveness, iterator);
}

pub unsafe fn update_in_liveness_with_usize_read_write_accumulator<T: Copy>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: T,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    BytecodeLivenessState::mark_accumulator_dead(in_liveness);
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    BytecodeLivenessState::mark_accumulator_live(in_liveness);
}

pub unsafe fn update_in_liveness_with_usize_bytecode_array_iterator<
    const BYTECODE: u8,
    const OPERAND_TYPES0: u8,
    T: Copy,
>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: T,
) where
    *mut BytecodeLivenessState: UpdateInLivenessForOutOperand<BYTECODE, OPERAND_TYPES0, 0, 0>,
{
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    <*mut BytecodeLivenessState as UpdateInLivenessForOutOperand<BYTECODE, OPERAND_TYPES0, 0, 0>>::update_in_liveness_for_out_operand(in_liveness, iterator);
    BytecodeLivenessState::mark_accumulator_live(in_liveness);
}

pub unsafe fn update_in_liveness_with_usize_write_accumulator_2<
    const BYTECODE: u8,
    T: Copy,
    const N: u8,
    const M: usize,
    const K: i32,
>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: T,
) where
    *mut BytecodeLivenessState: UpdateInLivenessForInOperand<BYTECODE, N, M, K>,
{
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    BytecodeLivenessState::mark_accumulator_dead(in_liveness);
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    update_in_liveness_for_in_operand::<0>(in_liveness, iterator);
    <*mut BytecodeLivenessState as UpdateInLivenessForInOperand<BYTECODE, N, M, K>>::update_in_liveness_for_in_operand(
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
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: T,
) where
    *mut BytecodeLivenessState: UpdateInLivenessForInOperand<BYTECODE, N, M, 0>,
{
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    BytecodeLivenessState::mark_accumulator_dead(in_liveness);
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    <*mut BytecodeLivenessState as UpdateInLivenessForInOperand<BYTECODE, N, M, 0>>::update_in_liveness_for_in_operand(
        in_liveness,
        iterator,
    );
}

pub unsafe fn update_in_liveness_with_usize_feedback_slot<const BYTECODE: u8, const OPERAND_TYPES2: u8, const N: i32>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: integer_sequence_4<usize>,
) where
    *mut BytecodeLivenessState: UpdateInLivenessForInOperand<BYTECODE, OPERAND_TYPES2, 2, N>,
{
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    BytecodeLivenessState::mark_accumulator_dead(in_liveness);
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    update_in_liveness_for_in_operand::<0>(in_liveness, iterator);
    update_in_liveness_for_in_operand::<1>(in_liveness, iterator);
    <*mut BytecodeLivenessState as UpdateInLivenessForInOperand<BYTECODE, OPERAND_TYPES2, 2, N>>::update_in_liveness_for_in_operand(in_liveness, iterator);
}

pub unsafe fn update_in_liveness_with_usize_reg_call_property2(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: integer_sequence_5<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    BytecodeLivenessState::mark_accumulator_dead(in_liveness);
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
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: T,
) where
    *mut BytecodeLivenessState:
        UpdateInLivenessForOutOperand<BYTECODE, N, M, K> + UpdateInLivenessForInOperand<BYTECODE, L, N2, 0>,
{
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    <*mut BytecodeLivenessState as UpdateInLivenessForOutOperand<BYTECODE, N, M, K>>::update_in_liveness_for_out_operand(in_liveness, iterator);
    <*mut BytecodeLivenessState as UpdateInLivenessForInOperand<BYTECODE, L, N2, 0>>::update_in_liveness_for_in_operand(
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
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: T,
) where
    *mut BytecodeLivenessState: UpdateInLivenessForInOperand<BYTECODE, OPERAND_TYPES1, M, K>,
{
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    BytecodeLivenessState::mark_accumulator_dead(in_liveness);
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    BytecodeLivenessState::mark_accumulator_live(in_liveness);
    update_in_liveness_for_in_operand::<N>(in_liveness, iterator);
    <*mut BytecodeLivenessState as UpdateInLivenessForInOperand<BYTECODE, OPERAND_TYPES1, M, K>>::update_in_liveness_for_in_operand(in_liveness, iterator);
}

pub unsafe fn update_in_liveness_with_usize_write_accumulator<T: Copy>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: T,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    BytecodeLivenessState::mark_accumulator_dead(in_liveness);
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
}

pub unsafe fn update_in_liveness_with_usize_read_write_accumulator_2<
    T: Copy,
    const N: i32,
    const M: i32,
    const K: i32,
>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: T,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    BytecodeLivenessState::mark_accumulator_dead(in_liveness);
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    BytecodeLivenessState::mark_accumulator_live(in_liveness);
    update_in_liveness_for_in_operand::<N>(in_liveness, iterator);
    update_in_liveness_for_in_operand::<M>(in_liveness, iterator);
    update_in_liveness_for_in_operand::<K>(in_liveness, iterator);
}

pub unsafe fn update_in_liveness_with_usize_reg_debug_break4(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: integer_sequence_4<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    BytecodeLivenessState::mark_accumulator_dead(in_liveness);
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    BytecodeLivenessState::mark_accumulator_live(in_liveness);
    update_in_liveness_for_in_operand::<0>(in_liveness, iterator);
    update_in_liveness_for_in_operand::<1>(in_liveness, iterator);
    update_in_liveness_for_in_operand::<2>(in_liveness, iterator);
    update_in_liveness_for_in_operand::<3>(in_liveness, iterator);
}

pub unsafe fn update_in_liveness_with_usize_2<T: Copy, const N: i32>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: T,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    BytecodeLivenessState::mark_accumulator_live(in_liveness);
    update_in_liveness_for_in_operand::<0>(in_liveness, iterator);
    update_in_liveness_for_in_operand::<N>(in_liveness, iterator);
}

pub unsafe fn update_in_liveness_with_usize_3(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: integer_sequence<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    BytecodeLivenessState::mark_accumulator_live(in_liveness);
    update_in_liveness_for_in_operand::<0>(in_liveness, iterator);
}

pub unsafe fn update_in_liveness_with_usize_3_reg_out_pair(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: integer_sequence<usize>,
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
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: T,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    BytecodeLivenessState::mark_accumulator_live(in_liveness);
}

pub unsafe fn update_in_liveness_with_usize_3_reg(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: integer_sequence<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    update_in_liveness_for_in_operand::<1>(in_liveness, iterator);
    update_in_liveness_for_in_operand::<2>(in_liveness, iterator);
}

pub unsafe fn update_in_liveness_with_usize_bytecode_array_iterator_none<T: Copy>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: T,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    update_in_liveness_for_in_operand::<0>(in_liveness, iterator);
}

pub unsafe fn update_in_liveness_with_usize_3_reg_count(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: integer_sequence<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // The generator object has to be live.
    let generator_reg = BytecodeArrayIterator::get_register_operand(iterator, 0);
    // DCHECK(!generator_reg.is_parameter());
    BytecodeLivenessState::mark_register_live(in_liveness, generator_reg.index());
}

pub unsafe fn update_in_liveness_with_usize_read_accumulator_write_short_star<const BYTECODE: u8>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: integer_sequence_0<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    // DCHECK_IMPLIES(BytecodeOperands::clobbers_accumulator(implicit_register_use),
    //     !in_liveness->accumulator_is_live());
    BytecodeLivenessState::mark_register_dead(
        in_liveness,
        Register::from_short_star(Bytecode::from_raw(BYTECODE)).index(),
    );
    BytecodeLivenessState::mark_accumulator_live(in_liveness);
}

pub unsafe fn update_in_liveness_with_usize_u_imm(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: integer_sequence_4<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // The generator object has to be live.
    let generator_reg = BytecodeArrayIterator::get_register_operand(iterator, 0);
    // DCHECK(!generator_reg.is_parameter());
    BytecodeLivenessState::mark_register_live(in_liveness, generator_reg.index());
    // Suspend additionally reads and returns the accumulator
    // DCHECK(Bytecodes::reads_accumulator(bytecode));
    BytecodeLivenessState::mark_accumulator_live(in_liveness);
}

impl<const BYTECODE: u8, const OPERAND_TYPES2: u8, const N: i32>
    UpdateInLiveness<
        BYTECODE,
        { implicit_register_use::WRITE_ACCUMULATOR },
        { OperandType::Reg as u8 },
        OPERAND_TYPES2,
        { OperandType::FeedbackSlot as u8 },
        N,
    > for *mut BytecodeLivenessState
where
    Self: UpdateInLivenessForInOperand<BYTECODE, OPERAND_TYPES2, 2, N>,
{
    #[inline(always)]
    unsafe fn update_in_liveness(
        in_liveness: Self,
        iterator: *const BytecodeArrayIterator,
        p3: integer_sequence_4<usize>,
    ) {
        update_in_liveness_with_usize_feedback_slot::<BYTECODE, OPERAND_TYPES2, N>(in_liveness, iterator, p3)
    }
}

rt::forward!(*mut BytecodeLivenessState as UpdateInLiveness<{ Bytecode::DebugBreak4 as u8 }, { implicit_register_use::READ_WRITE_ACCUMULATOR }, { OperandType::Reg as u8 }, { OperandType::Reg as u8 }, { OperandType::Reg as u8 }, 0>: update_in_liveness(in_liveness: Self, iterator: *const BytecodeArrayIterator, p3: integer_sequence_4<usize>) = update_in_liveness_with_usize_reg_debug_break4);
rt::forward!(*mut BytecodeLivenessState as UpdateInLiveness_2<{ Bytecode::FindNonDefaultConstructorOrConstruct as u8 }, { implicit_register_use::NONE }, { OperandType::Reg as u8 }, { OperandType::RegOutPair as u8 }>: update_in_liveness(in_liveness: Self, iterator: *const BytecodeArrayIterator, p3: integer_sequence<usize>) = update_in_liveness_with_usize_3_reg_out_pair);
rt::forward!(*mut BytecodeLivenessState as UpdateInLiveness_2<{ Bytecode::ResumeGenerator as u8 }, { implicit_register_use::WRITE_ACCUMULATOR }, { OperandType::RegOutList as u8 }, { OperandType::RegCount as u8 }>: update_in_liveness(in_liveness: Self, iterator: *const BytecodeArrayIterator, p3: integer_sequence<usize>) = update_in_liveness_with_usize_3_reg_count);
rt::forward!(*mut BytecodeLivenessState as UpdateInLiveness<{ Bytecode::SuspendGenerator as u8 }, { implicit_register_use::READ_ACCUMULATOR }, { OperandType::RegList as u8 }, { OperandType::RegCount as u8 }, { OperandType::UImm as u8 }, 0>: update_in_liveness(in_liveness: Self, iterator: *const BytecodeArrayIterator, p3: integer_sequence_4<usize>) = update_in_liveness_with_usize_u_imm);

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
        in_liveness: *mut BytecodeLivenessState,
        iterator: *const BytecodeArrayIterator,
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
        in_liveness: *mut BytecodeLivenessState,
        iterator: *const BytecodeArrayIterator,
        p3: integer_sequence<usize>,
    );
}

pub unsafe fn update_in_liveness_read_write_accumulator_bytecode_liveness_state<T: Copy>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    update_in_liveness_with_usize_bytecode_array_iterator_read_write_accumulator::<T>(
        in_liveness,
        iterator,
        rt::zeroed::<T>(),
    );
}

pub unsafe fn update_in_liveness_read_write_accumulator_bytecode_array_iterator<T: Copy>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    update_in_liveness_with_usize_read_write_accumulator::<T>(in_liveness, iterator, rt::zeroed::<T>());
}

pub unsafe fn update_in_liveness_2<const BYTECODE: u8, const OPERAND_TYPES0: u8, T: Copy>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) where
    *mut BytecodeLivenessState: UpdateInLivenessForOutOperand<BYTECODE, OPERAND_TYPES0, 0, 0>,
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
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) where
    *mut BytecodeLivenessState: UpdateInLivenessForInOperand<BYTECODE, N, M, K>,
{
    update_in_liveness_with_usize_write_accumulator_2::<BYTECODE, T, N, M, K>(in_liveness, iterator, rt::zeroed::<T>());
}

pub unsafe fn update_in_liveness_write_accumulator_bytecode_liveness_state<
    const BYTECODE: u8,
    T: Copy,
    const N: u8,
    const M: usize,
>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) where
    *mut BytecodeLivenessState: UpdateInLivenessForInOperand<BYTECODE, N, M, 0>,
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
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) where
    *mut BytecodeLivenessState:
        UpdateInLiveness<BYTECODE, IMPLICIT_REGISTER_USE, OPERAND_TYPES1, OPERAND_TYPES2, OPERAND_TYPES3, N>,
{
    <*mut BytecodeLivenessState as UpdateInLiveness<
        BYTECODE,
        IMPLICIT_REGISTER_USE,
        OPERAND_TYPES1,
        OPERAND_TYPES2,
        OPERAND_TYPES3,
        N,
    >>::update_in_liveness(in_liveness, iterator, rt::zeroed!(integer_sequence_4<usize>));
}

pub unsafe fn update_in_liveness_write_accumulator_reg(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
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
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) where
    *mut BytecodeLivenessState:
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
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) where
    *mut BytecodeLivenessState: UpdateInLivenessForInOperand<BYTECODE, OPERAND_TYPES1, M, K>,
{
    update_in_liveness_with_usize_bytecode_liveness_state::<BYTECODE, OPERAND_TYPES1, T, N, M, K>(
        in_liveness,
        iterator,
        rt::zeroed::<T>(),
    );
}

pub unsafe fn update_in_liveness_write_accumulator_bytecode_array_iterator<T: Copy>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    update_in_liveness_with_usize_write_accumulator::<T>(in_liveness, iterator, rt::zeroed::<T>());
}

pub unsafe fn update_in_liveness_read_write_accumulator_reg<T: Copy, const N: i32, const M: i32, const K: i32>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    update_in_liveness_with_usize_read_write_accumulator_2::<T, N, M, K>(in_liveness, iterator, rt::zeroed::<T>());
}

pub unsafe fn update_in_liveness_reg_bytecode_liveness_state<T: Copy, const N: i32>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    update_in_liveness_with_usize_2::<T, N>(in_liveness, iterator, rt::zeroed::<T>());
}

pub unsafe fn update_in_liveness_reg_bytecode_liveness_state_2(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    update_in_liveness_with_usize_3(in_liveness, iterator, rt::zeroed!(integer_sequence<usize>));
}

pub unsafe fn update_in_liveness_reg_bytecode_liveness_state_3<
    const BYTECODE: u8,
    const IMPLICIT_REGISTER_USE: u8,
    const OPERAND_TYPES1: u8,
    const OPERAND_TYPES2: u8,
>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) where
    *mut BytecodeLivenessState: UpdateInLiveness_2<BYTECODE, IMPLICIT_REGISTER_USE, OPERAND_TYPES1, OPERAND_TYPES2>,
{
    <*mut BytecodeLivenessState as UpdateInLiveness_2<
        BYTECODE,
        IMPLICIT_REGISTER_USE,
        OPERAND_TYPES1,
        OPERAND_TYPES2,
    >>::update_in_liveness(in_liveness, iterator, rt::zeroed!(integer_sequence<usize>));
}

pub unsafe fn update_in_liveness<T: Copy>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    update_in_liveness_with_usize::<T>(in_liveness, iterator, rt::zeroed::<T>());
}

pub unsafe fn update_in_liveness_none(in_liveness: *mut BytecodeLivenessState, iterator: *const BytecodeArrayIterator) {
    update_in_liveness_with_usize_3_reg(in_liveness, iterator, rt::zeroed!(integer_sequence<usize>));
}

pub unsafe fn update_in_liveness_none_reg<T: Copy>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    update_in_liveness_with_usize_bytecode_array_iterator_none::<T>(in_liveness, iterator, rt::zeroed::<T>());
}

pub unsafe fn update_in_liveness_read_accumulator_write_short_star<const BYTECODE: u8>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    update_in_liveness_with_usize_read_accumulator_write_short_star::<BYTECODE>(
        in_liveness,
        iterator,
        rt::zeroed!(integer_sequence_0<usize>),
    );
}

pub unsafe fn ensure_out_liveness_is_not_alias_no_is_first_update(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut BytecodeLivenessState,
    zone: *mut Zone,
) {
    // We should have copied the next bytecode's in liveness already in the
    // first pass, so on subsequent passes this should already not be an alias.
    // DCHECK_NE(liveness.out, next_bytecode_in_liveness);
}

pub unsafe fn ensure_out_liveness_is_not_alias_is_first_update(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut BytecodeLivenessState,
    zone: *mut Zone,
) {
    if (*liveness).out == next_bytecode_in_liveness {
        // If the out-liveness is aliasing the next bytecode's in-liveness,
        // reallocate it and copy the data to the newly allocated state.
        (*liveness).out =
            Zone::make_bytecode_liveness_state_bytecode_liveness_state(zone, next_bytecode_in_liveness, zone);
    }
}

pub unsafe fn update_out_liveness<const BYTECODE: u8>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    // On subsequent updates, only update out-liveness manually if it isn't
    // already aliasing the next bytecode's in-liveness.
    if (*liveness).out == next_bytecode_in_liveness {
        return;
    }
    // Special case Suspend and Resume to just pass through liveness.
    if BYTECODE == Bytecode::SuspendGenerator as u8 || BYTECODE == Bytecode::ResumeGenerator as u8 {
        // DCHECK_NOT_NULL(next_bytecode_in_liveness);
        BytecodeLivenessState::union_((*liveness).out, next_bytecode_in_liveness);
        return;
    }
    // Special case switch_on_generator_state to ignore resume liveness, since that's
    // a pass through. Instead, just consider the fallthrough live, plus the
    // generator register itself for the resumes.
    if BYTECODE == Bytecode::SwitchOnGeneratorState as u8 {
        // DCHECK_NOT_NULL(next_bytecode_in_liveness);
        BytecodeLivenessState::union_((*liveness).out, next_bytecode_in_liveness);
        return;
    }
    // Update from next bytecode (unless there isn't one or this is an
    // unconditional jump).
    if !next_bytecode_in_liveness.is_null()
        && !Bytecodes::is_unconditional_jump(Bytecode::from_raw(BYTECODE))
        && !Bytecodes::returns(Bytecode::from_raw(BYTECODE))
        && !Bytecodes::unconditionally_throws(Bytecode::from_raw(BYTECODE))
    {
        BytecodeLivenessState::union_((*liveness).out, next_bytecode_in_liveness);
    }
    // DCHECK_NOT_NULL(liveness.out);
    // Update from jump target (if any). Skip loops, we update these manually in
    // the liveness iterations.
    if Bytecodes::is_forward_jump(Bytecode::from_raw(BYTECODE)) {
        let target_offset = BytecodeArrayIterator::get_jump_target_offset(iterator);
        ensure_out_liveness_is_not_alias_no_is_first_update(liveness, next_bytecode_in_liveness, zone);
        BytecodeLivenessState::union_((*liveness).out, (*liveness_map).get_in_liveness(target_offset));
    } else if Bytecodes::is_switch(Bytecode::from_raw(BYTECODE)) {
        ensure_out_liveness_is_not_alias_no_is_first_update(liveness, next_bytecode_in_liveness, zone);
        let range = BytecodeArrayIterator::get_jump_table_target_offsets(iterator);
        let mut begin = JumpTableTargetOffsets::begin(&raw const range);
        let end = JumpTableTargetOffsets::end(&raw const range);
        while JumpTableTargetOffsetsIterator::ne(&raw mut begin, &raw const end) {
            let entry = JumpTableTargetOffsetsIterator::deref(&raw mut begin);
            BytecodeLivenessState::union_((*liveness).out, (*liveness_map).get_in_liveness(entry.target_offset));
            JumpTableTargetOffsetsIterator::inc(&raw mut begin);
        }
    }
    // Update from exception handler (if any).
    if !Bytecodes::is_without_external_side_effects(Bytecode::from_raw(BYTECODE)) {
        // TODO(leszeks): We should look up this range only once per entry.
        rt::local!(table = HandlerTable::construct_from_bytecode_array(bytecode_array.deref()));
        let handler_index =
            HandlerTable::lookup_handler_index_for_range(table, BytecodeArrayIterator::current_offset(iterator));
        if handler_index != HandlerTable::NO_HANDLER_FOUND {
            let index = handler_index as u32;
            ensure_out_liveness_is_not_alias_no_is_first_update(liveness, next_bytecode_in_liveness, zone);
            let was_accumulator_live = BytecodeLivenessState::accumulator_is_live((*liveness).out);
            BytecodeLivenessState::union_((*liveness).out, {
                let a = HandlerTable::get_range_handler(table, index);
                (*liveness_map).get_in_liveness(a)
            });
            BytecodeLivenessState::mark_register_live((*liveness).out, HandlerTable::get_range_data(table, index));
            if !was_accumulator_live {
                // The accumulator is reset to the exception on entry into a handler,
                // and so shouldn't be considered live coming out of this bytecode just
                // because it's live coming into the handler. So, kill the accumulator
                // if the handler is the only thing that made it live.
                BytecodeLivenessState::mark_accumulator_dead((*liveness).out);
                // TODO(leszeks): Ideally the accumulator wouldn't be considered live at
                // the start of the handler, but looking up if the current bytecode is
                // the start of a handler is not free, so we should only do it if we
                // decide it's necessary.
            }
        }
    }
}

pub unsafe fn update_out_liveness_is_first_update<const BYTECODE: u8>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    // On subsequent updates, only update out-liveness manually if it isn't
    // already aliasing the next bytecode's in-liveness.
    // Special case Suspend and Resume to just pass through liveness.
    if BYTECODE == Bytecode::SuspendGenerator as u8 || BYTECODE == Bytecode::ResumeGenerator as u8 {
        // DCHECK_NOT_NULL(next_bytecode_in_liveness);
        (*liveness).out = next_bytecode_in_liveness;
        return;
    }
    // Special case switch_on_generator_state to ignore resume liveness, since that's
    // a pass through. Instead, just consider the fallthrough live, plus the
    // generator register itself for the resumes.
    if BYTECODE == Bytecode::SwitchOnGeneratorState as u8 {
        // DCHECK_NOT_NULL(next_bytecode_in_liveness);
        // The generator register won't be live in the fallthrough, so copy the
        // liveness and make it live here.
        let generator_reg = BytecodeArrayIterator::get_register_operand(iterator, 0);
        // DCHECK(!generator_reg.is_parameter());
        // DCHECK(!next_bytecode_in_liveness->register_is_live(generator_reg.index()));
        (*liveness).out =
            Zone::make_bytecode_liveness_state_bytecode_liveness_state(zone, next_bytecode_in_liveness, zone);
        BytecodeLivenessState::mark_register_live((*liveness).out, generator_reg.index());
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
        (*liveness).out = next_bytecode_in_liveness;
    } else {
        // Otherwise, on the first allocation we need to make sure that there is an
        // allocated out liveness.
        // DCHECK_NULL(liveness.out);
        (*liveness).out = Zone::make_bytecode_liveness_state_i32(
            zone,
            BytecodeArray::register_count(bytecode_array.arrow().arrow().arrow()),
            zone,
        );
    }
    // DCHECK_NOT_NULL(liveness.out);
    // Update from jump target (if any). Skip loops, we update these manually in
    // the liveness iterations.
    if Bytecodes::is_forward_jump(Bytecode::from_raw(BYTECODE)) {
        let target_offset = BytecodeArrayIterator::get_jump_target_offset(iterator);
        ensure_out_liveness_is_not_alias_is_first_update(liveness, next_bytecode_in_liveness, zone);
        BytecodeLivenessState::union_((*liveness).out, (*liveness_map).get_in_liveness(target_offset));
    } else if Bytecodes::is_switch(Bytecode::from_raw(BYTECODE)) {
        ensure_out_liveness_is_not_alias_is_first_update(liveness, next_bytecode_in_liveness, zone);
        let range = BytecodeArrayIterator::get_jump_table_target_offsets(iterator);
        let mut begin = JumpTableTargetOffsets::begin(&raw const range);
        let end = JumpTableTargetOffsets::end(&raw const range);
        while JumpTableTargetOffsetsIterator::ne(&raw mut begin, &raw const end) {
            let entry = JumpTableTargetOffsetsIterator::deref(&raw mut begin);
            BytecodeLivenessState::union_((*liveness).out, (*liveness_map).get_in_liveness(entry.target_offset));
            JumpTableTargetOffsetsIterator::inc(&raw mut begin);
        }
    }
    // Update from exception handler (if any).
    if !Bytecodes::is_without_external_side_effects(Bytecode::from_raw(BYTECODE)) {
        // TODO(leszeks): We should look up this range only once per entry.
        rt::local!(table = HandlerTable::construct_from_bytecode_array(bytecode_array.deref()));
        let handler_index =
            HandlerTable::lookup_handler_index_for_range(table, BytecodeArrayIterator::current_offset(iterator));
        if handler_index != HandlerTable::NO_HANDLER_FOUND {
            let index = handler_index as u32;
            ensure_out_liveness_is_not_alias_is_first_update(liveness, next_bytecode_in_liveness, zone);
            let was_accumulator_live = BytecodeLivenessState::accumulator_is_live((*liveness).out);
            BytecodeLivenessState::union_((*liveness).out, {
                let a = HandlerTable::get_range_handler(table, index);
                (*liveness_map).get_in_liveness(a)
            });
            BytecodeLivenessState::mark_register_live((*liveness).out, HandlerTable::get_range_data(table, index));
            if !was_accumulator_live {
                // The accumulator is reset to the exception on entry into a handler,
                // and so shouldn't be considered live coming out of this bytecode just
                // because it's live coming into the handler. So, kill the accumulator
                // if the handler is the only thing that made it live.
                BytecodeLivenessState::mark_accumulator_dead((*liveness).out);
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
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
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
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    BytecodeLivenessState::copy_from((*liveness).in_, (*liveness).out);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update<
    const BYTECODE: u8,
    T: Copy,
>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    BytecodeLivenessState::copy_from((*liveness).in_, (*liveness).out);
    update_in_liveness_read_write_accumulator_bytecode_liveness_state::<T>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_array_read_write_accumulator_no_is_first_update<const BYTECODE: u8, T: Copy>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    BytecodeLivenessState::copy_from((*liveness).in_, (*liveness).out);
    update_in_liveness_read_write_accumulator_bytecode_array_iterator::<T>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_array_iterator_no_is_first_update<
    const BYTECODE: u8,
    const OPERAND_TYPES0: u8,
    T: Copy,
>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) where
    *mut BytecodeLivenessState: UpdateInLivenessForOutOperand<BYTECODE, OPERAND_TYPES0, 0, 0>,
{
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    BytecodeLivenessState::copy_from((*liveness).in_, (*liveness).out);
    update_in_liveness_2::<BYTECODE, OPERAND_TYPES0, T>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_liveness_write_accumulator_no_is_first_update<
    const BYTECODE: u8,
    T: Copy,
    const N: u8,
    const M: usize,
    const K: i32,
>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) where
    *mut BytecodeLivenessState: UpdateInLivenessForInOperand<BYTECODE, N, M, K>,
{
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    BytecodeLivenessState::copy_from((*liveness).in_, (*liveness).out);
    update_in_liveness_write_accumulator::<BYTECODE, T, N, M, K>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_array_iterator_write_accumulator_no_is_first_update<
    const BYTECODE: u8,
    T: Copy,
    const N: u8,
    const M: usize,
>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) where
    *mut BytecodeLivenessState: UpdateInLivenessForInOperand<BYTECODE, N, M, 0>,
{
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    BytecodeLivenessState::copy_from((*liveness).in_, (*liveness).out);
    update_in_liveness_write_accumulator_bytecode_liveness_state::<BYTECODE, T, N, M>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_no_is_first_update<
    const BYTECODE: u8,
    const IMPLICIT_REGISTER_USE: u8,
    const OPERAND_TYPES1: u8,
    const OPERAND_TYPES2: u8,
    const OPERAND_TYPES3: u8,
    const N: i32,
>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) where
    *mut BytecodeLivenessState:
        UpdateInLiveness<BYTECODE, IMPLICIT_REGISTER_USE, OPERAND_TYPES1, OPERAND_TYPES2, OPERAND_TYPES3, N>,
{
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    BytecodeLivenessState::copy_from((*liveness).in_, (*liveness).out);
    update_in_liveness_reg::<BYTECODE, IMPLICIT_REGISTER_USE, OPERAND_TYPES1, OPERAND_TYPES2, OPERAND_TYPES3, N>(
        (*liveness).in_,
        iterator,
    );
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_reg_no_is_first_update(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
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
    BytecodeLivenessState::copy_from((*liveness).in_, (*liveness).out);
    update_in_liveness_write_accumulator_reg((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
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
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) where
    *mut BytecodeLivenessState:
        UpdateInLivenessForOutOperand<BYTECODE, N, M, K> + UpdateInLivenessForInOperand<BYTECODE, L, N2, 0>,
{
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    BytecodeLivenessState::copy_from((*liveness).in_, (*liveness).out);
    update_in_liveness_3::<BYTECODE, T, N, M, K, L, N2>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_liveness_state_no_is_first_update<
    const BYTECODE: u8,
    const OPERAND_TYPES1: u8,
    T: Copy,
    const N: i32,
    const M: usize,
    const K: i32,
>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) where
    *mut BytecodeLivenessState: UpdateInLivenessForInOperand<BYTECODE, OPERAND_TYPES1, M, K>,
{
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    BytecodeLivenessState::copy_from((*liveness).in_, (*liveness).out);
    update_in_liveness_read_write_accumulator::<BYTECODE, OPERAND_TYPES1, T, N, M, K>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness<const BYTECODE: u8, T: Copy>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    BytecodeLivenessState::copy_from((*liveness).in_, (*liveness).out);
    update_in_liveness_write_accumulator_bytecode_array_iterator::<T>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_liveness_read_write_accumulator_no_is_first_update<
    const BYTECODE: u8,
    T: Copy,
    const N: i32,
    const M: i32,
    const K: i32,
>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    BytecodeLivenessState::copy_from((*liveness).in_, (*liveness).out);
    update_in_liveness_read_write_accumulator_reg::<T, N, M, K>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_liveness_no_is_first_update<const BYTECODE: u8, T: Copy, const N: i32>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    BytecodeLivenessState::copy_from((*liveness).in_, (*liveness).out);
    update_in_liveness_reg_bytecode_liveness_state::<T, N>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_liveness_no_is_first_update_2<const BYTECODE: u8>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    BytecodeLivenessState::copy_from((*liveness).in_, (*liveness).out);
    update_in_liveness_reg_bytecode_liveness_state_2((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_liveness_no_is_first_update_3<
    const BYTECODE: u8,
    const IMPLICIT_REGISTER_USE: u8,
    const OPERAND_TYPES1: u8,
    const OPERAND_TYPES2: u8,
>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) where
    *mut BytecodeLivenessState: UpdateInLiveness_2<BYTECODE, IMPLICIT_REGISTER_USE, OPERAND_TYPES1, OPERAND_TYPES2>,
{
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    BytecodeLivenessState::copy_from((*liveness).in_, (*liveness).out);
    update_in_liveness_reg_bytecode_liveness_state_3::<BYTECODE, IMPLICIT_REGISTER_USE, OPERAND_TYPES1, OPERAND_TYPES2>(
        (*liveness).in_,
        iterator,
    );
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_array_no_is_first_update<const BYTECODE: u8, T: Copy>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    BytecodeLivenessState::copy_from((*liveness).in_, (*liveness).out);
    update_in_liveness::<T>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_liveness_none_no_is_first_update<const BYTECODE: u8>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    BytecodeLivenessState::copy_from((*liveness).in_, (*liveness).out);
    update_in_liveness_none((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_array_iterator_none_no_is_first_update<const BYTECODE: u8, T: Copy>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    BytecodeLivenessState::copy_from((*liveness).in_, (*liveness).out);
    update_in_liveness_none_reg::<T>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_array_read_accumulator_write_short_star_no_is_first_update<
    const BYTECODE: u8,
>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    update_out_liveness::<BYTECODE>(liveness, *next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
    // On subsequent updates, copy liveness from the out vector.
    // TODO(leszeks): If this copy doesn't change liveness, we could
    // opportunistically terminate early.
    BytecodeLivenessState::copy_from((*liveness).in_, (*liveness).out);
    update_in_liveness_read_accumulator_write_short_star::<BYTECODE>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_array_is_first_update_2<const BYTECODE: u8>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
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
    (*liveness).in_ = Zone::make_bytecode_liveness_state_bytecode_liveness_state(zone, (*liveness).out, zone);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update<
    const BYTECODE: u8,
    T: Copy,
>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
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
    (*liveness).in_ = Zone::make_bytecode_liveness_state_bytecode_liveness_state(zone, (*liveness).out, zone);
    update_in_liveness_read_write_accumulator_bytecode_liveness_state::<T>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_array_read_write_accumulator_is_first_update<const BYTECODE: u8, T: Copy>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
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
    (*liveness).in_ = Zone::make_bytecode_liveness_state_bytecode_liveness_state(zone, (*liveness).out, zone);
    update_in_liveness_read_write_accumulator_bytecode_array_iterator::<T>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_array_iterator_is_first_update<
    const BYTECODE: u8,
    const OPERAND_TYPES0: u8,
    T: Copy,
>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) where
    *mut BytecodeLivenessState: UpdateInLivenessForOutOperand<BYTECODE, OPERAND_TYPES0, 0, 0>,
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
    (*liveness).in_ = Zone::make_bytecode_liveness_state_bytecode_liveness_state(zone, (*liveness).out, zone);
    update_in_liveness_2::<BYTECODE, OPERAND_TYPES0, T>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_liveness_write_accumulator_is_first_update<
    const BYTECODE: u8,
    T: Copy,
    const N: u8,
    const M: usize,
    const K: i32,
>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) where
    *mut BytecodeLivenessState: UpdateInLivenessForInOperand<BYTECODE, N, M, K>,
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
    (*liveness).in_ = Zone::make_bytecode_liveness_state_bytecode_liveness_state(zone, (*liveness).out, zone);
    update_in_liveness_write_accumulator::<BYTECODE, T, N, M, K>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_array_iterator_write_accumulator_is_first_update<
    const BYTECODE: u8,
    T: Copy,
    const N: u8,
    const M: usize,
>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) where
    *mut BytecodeLivenessState: UpdateInLivenessForInOperand<BYTECODE, N, M, 0>,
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
    (*liveness).in_ = Zone::make_bytecode_liveness_state_bytecode_liveness_state(zone, (*liveness).out, zone);
    update_in_liveness_write_accumulator_bytecode_liveness_state::<BYTECODE, T, N, M>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_is_first_update<
    const BYTECODE: u8,
    const IMPLICIT_REGISTER_USE: u8,
    const OPERAND_TYPES1: u8,
    const OPERAND_TYPES2: u8,
    const OPERAND_TYPES3: u8,
    const N: i32,
>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) where
    *mut BytecodeLivenessState:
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
    (*liveness).in_ = Zone::make_bytecode_liveness_state_bytecode_liveness_state(zone, (*liveness).out, zone);
    update_in_liveness_reg::<BYTECODE, IMPLICIT_REGISTER_USE, OPERAND_TYPES1, OPERAND_TYPES2, OPERAND_TYPES3, N>(
        (*liveness).in_,
        iterator,
    );
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_reg_is_first_update(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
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
    (*liveness).in_ = Zone::make_bytecode_liveness_state_bytecode_liveness_state(zone, (*liveness).out, zone);
    update_in_liveness_write_accumulator_reg((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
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
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) where
    *mut BytecodeLivenessState:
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
    (*liveness).in_ = Zone::make_bytecode_liveness_state_bytecode_liveness_state(zone, (*liveness).out, zone);
    update_in_liveness_3::<BYTECODE, T, N, M, K, L, N2>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_liveness_state_is_first_update<
    const BYTECODE: u8,
    const OPERAND_TYPES1: u8,
    T: Copy,
    const N: i32,
    const M: usize,
    const K: i32,
>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) where
    *mut BytecodeLivenessState: UpdateInLivenessForInOperand<BYTECODE, OPERAND_TYPES1, M, K>,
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
    (*liveness).in_ = Zone::make_bytecode_liveness_state_bytecode_liveness_state(zone, (*liveness).out, zone);
    update_in_liveness_read_write_accumulator::<BYTECODE, OPERAND_TYPES1, T, N, M, K>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_array_write_accumulator<const BYTECODE: u8, T: Copy>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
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
    (*liveness).in_ = Zone::make_bytecode_liveness_state_bytecode_liveness_state(zone, (*liveness).out, zone);
    update_in_liveness_write_accumulator_bytecode_array_iterator::<T>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_liveness_read_write_accumulator_is_first_update<
    const BYTECODE: u8,
    T: Copy,
    const N: i32,
    const M: i32,
    const K: i32,
>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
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
    (*liveness).in_ = Zone::make_bytecode_liveness_state_bytecode_liveness_state(zone, (*liveness).out, zone);
    update_in_liveness_read_write_accumulator_reg::<T, N, M, K>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_liveness_is_first_update<const BYTECODE: u8, T: Copy, const N: i32>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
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
    (*liveness).in_ = Zone::make_bytecode_liveness_state_bytecode_liveness_state(zone, (*liveness).out, zone);
    update_in_liveness_reg_bytecode_liveness_state::<T, N>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_liveness_is_first_update_2<const BYTECODE: u8>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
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
    (*liveness).in_ = Zone::make_bytecode_liveness_state_bytecode_liveness_state(zone, (*liveness).out, zone);
    update_in_liveness_reg_bytecode_liveness_state_2((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_liveness_is_first_update_3<
    const BYTECODE: u8,
    const IMPLICIT_REGISTER_USE: u8,
    const OPERAND_TYPES1: u8,
    const OPERAND_TYPES2: u8,
>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) where
    *mut BytecodeLivenessState: UpdateInLiveness_2<BYTECODE, IMPLICIT_REGISTER_USE, OPERAND_TYPES1, OPERAND_TYPES2>,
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
    (*liveness).in_ = Zone::make_bytecode_liveness_state_bytecode_liveness_state(zone, (*liveness).out, zone);
    update_in_liveness_reg_bytecode_liveness_state_3::<BYTECODE, IMPLICIT_REGISTER_USE, OPERAND_TYPES1, OPERAND_TYPES2>(
        (*liveness).in_,
        iterator,
    );
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_array_is_first_update<const BYTECODE: u8, T: Copy>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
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
    (*liveness).in_ = Zone::make_bytecode_liveness_state_bytecode_liveness_state(zone, (*liveness).out, zone);
    update_in_liveness::<T>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_liveness_none_is_first_update<const BYTECODE: u8>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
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
    (*liveness).in_ = Zone::make_bytecode_liveness_state_bytecode_liveness_state(zone, (*liveness).out, zone);
    update_in_liveness_none((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_array_iterator_none_is_first_update<const BYTECODE: u8, T: Copy>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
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
    (*liveness).in_ = Zone::make_bytecode_liveness_state_bytecode_liveness_state(zone, (*liveness).out, zone);
    update_in_liveness_none_reg::<T>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_array_read_accumulator_write_short_star_is_first_update<const BYTECODE: u8>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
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
    (*liveness).in_ = Zone::make_bytecode_liveness_state_bytecode_liveness_state(zone, (*liveness).out, zone);
    update_in_liveness_read_accumulator_write_short_star::<BYTECODE>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn update_liveness_bytecode_no_is_first_update(
    bytecode: Bytecode,
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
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
                integer_sequence_0<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::DebugBreakExtraWide => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::DebugBreakExtraWide as u8 },
                integer_sequence_0<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::DebugBreak0 => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::DebugBreak0 as u8 },
                integer_sequence_0<usize>,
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
                integer_sequence<usize>,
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
                integer_sequence<usize>,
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
            update_liveness::<{ Bytecode::LdaZero as u8 }, integer_sequence_0<usize>>(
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
            update_liveness::<{ Bytecode::LdaUndefined as u8 }, integer_sequence_0<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaNull => {
            update_liveness::<{ Bytecode::LdaNull as u8 }, integer_sequence_0<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaTheHole => {
            update_liveness::<{ Bytecode::LdaTheHole as u8 }, integer_sequence_0<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaTdzHole => {
            update_liveness::<{ Bytecode::LdaTdzHole as u8 }, integer_sequence_0<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaTrue => {
            update_liveness::<{ Bytecode::LdaTrue as u8 }, integer_sequence_0<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaFalse => {
            update_liveness::<{ Bytecode::LdaFalse as u8 }, integer_sequence_0<usize>>(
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
                integer_sequence<usize>,
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaContextSlot => {
            update_liveness_bytecode_array_iterator_write_accumulator_no_is_first_update::<
                { Bytecode::LdaContextSlot as u8 },
                integer_sequence<usize>,
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaImmutableContextSlot => {
            update_liveness_bytecode_array_iterator_write_accumulator_no_is_first_update::<
                { Bytecode::LdaImmutableContextSlot as u8 },
                integer_sequence<usize>,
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
                integer_sequence_0<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TestNull => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::TestNull as u8 },
                integer_sequence_0<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TestUndefined => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::TestUndefined as u8 },
                integer_sequence_0<usize>,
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
            update_liveness::<{ Bytecode::LdaLookupContextSlotNoCell as u8 }, integer_sequence<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaLookupContextSlot => {
            update_liveness::<{ Bytecode::LdaLookupContextSlot as u8 }, integer_sequence<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaLookupGlobalSlot => {
            update_liveness::<{ Bytecode::LdaLookupGlobalSlot as u8 }, integer_sequence<usize>>(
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
            update_liveness::<{ Bytecode::LdaLookupContextSlotNoCellInsideTypeof as u8 }, integer_sequence<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaLookupContextSlotInsideTypeof => {
            update_liveness::<{ Bytecode::LdaLookupContextSlotInsideTypeof as u8 }, integer_sequence<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaLookupGlobalSlotInsideTypeof => {
            update_liveness::<{ Bytecode::LdaLookupGlobalSlotInsideTypeof as u8 }, integer_sequence<usize>>(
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
                integer_sequence<usize>,
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::GetNamedPropertyFromSuper => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_no_is_first_update::<
                { Bytecode::GetNamedPropertyFromSuper as u8 },
                integer_sequence<usize>,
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
                integer_sequence<usize>,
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
                integer_sequence<usize>,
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
                integer_sequence<usize>,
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
                integer_sequence_0<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LogicalNot => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::LogicalNot as u8 },
                integer_sequence_0<usize>,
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
                integer_sequence<usize>,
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
                integer_sequence<usize>,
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
                integer_sequence<usize>,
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
                integer_sequence<usize>,
                { OperandType::RegList as u8 },
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::InvokeIntrinsic => {
            update_liveness_bytecode_array_iterator_write_accumulator_no_is_first_update::<
                { Bytecode::InvokeIntrinsic as u8 },
                integer_sequence<usize>,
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
                integer_sequence_0<usize>,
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
                integer_sequence_0<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ToBoolean => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::ToBoolean as u8 },
                integer_sequence_0<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CreateRegExpLiteral => {
            update_liveness::<{ Bytecode::CreateRegExpLiteral as u8 }, integer_sequence<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateArrayLiteral => {
            update_liveness::<{ Bytecode::CreateArrayLiteral as u8 }, integer_sequence<usize>>(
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
                integer_sequence_0<usize>,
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
            update_liveness::<{ Bytecode::CreateObjectLiteral as u8 }, integer_sequence<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateEmptyObjectLiteral => {
            update_liveness::<{ Bytecode::CreateEmptyObjectLiteral as u8 }, integer_sequence_0<usize>>(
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
                integer_sequence<usize>,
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
            update_liveness::<{ Bytecode::CreateClosure as u8 }, integer_sequence<usize>>(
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
            update_liveness::<{ Bytecode::CreateMappedArguments as u8 }, integer_sequence_0<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateUnmappedArguments => {
            update_liveness::<{ Bytecode::CreateUnmappedArguments as u8 }, integer_sequence_0<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::CreateRestParameter => {
            update_liveness::<{ Bytecode::CreateRestParameter as u8 }, integer_sequence_0<usize>>(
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
                integer_sequence<usize>,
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
                integer_sequence<usize>,
                { OperandType::Reg as u8 },
                1,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::SetPendingMessage => {
            update_liveness_bytecode_array_read_write_accumulator_no_is_first_update::<
                { Bytecode::SetPendingMessage as u8 },
                integer_sequence_0<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Throw => {
            update_liveness_bytecode_array_no_is_first_update::<{ Bytecode::Throw as u8 }, integer_sequence_0<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ReThrow => {
            update_liveness_bytecode_array_no_is_first_update::<{ Bytecode::ReThrow as u8 }, integer_sequence_0<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Return => {
            update_liveness_bytecode_array_no_is_first_update::<{ Bytecode::Return as u8 }, integer_sequence_0<usize>>(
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
                integer_sequence_0<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ThrowSuperAlreadyCalledIfNotTdzHole => {
            update_liveness_bytecode_array_no_is_first_update::<
                { Bytecode::ThrowSuperAlreadyCalledIfNotTdzHole as u8 },
                integer_sequence_0<usize>,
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
                integer_sequence<usize>,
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
                integer_sequence<usize>,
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
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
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
                integer_sequence_0<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::DebugBreakExtraWide => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::DebugBreakExtraWide as u8 },
                integer_sequence_0<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::DebugBreak0 => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::DebugBreak0 as u8 },
                integer_sequence_0<usize>,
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
                integer_sequence<usize>,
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
                integer_sequence<usize>,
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
            update_liveness_bytecode_array_write_accumulator::<{ Bytecode::LdaZero as u8 }, integer_sequence_0<usize>>(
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
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::LdaUndefined as u8 },
                integer_sequence_0<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaNull => {
            update_liveness_bytecode_array_write_accumulator::<{ Bytecode::LdaNull as u8 }, integer_sequence_0<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaTheHole => {
            update_liveness_bytecode_array_write_accumulator::<{ Bytecode::LdaTheHole as u8 }, integer_sequence_0<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaTdzHole => {
            update_liveness_bytecode_array_write_accumulator::<{ Bytecode::LdaTdzHole as u8 }, integer_sequence_0<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaTrue => {
            update_liveness_bytecode_array_write_accumulator::<{ Bytecode::LdaTrue as u8 }, integer_sequence_0<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::LdaFalse => {
            update_liveness_bytecode_array_write_accumulator::<{ Bytecode::LdaFalse as u8 }, integer_sequence_0<usize>>(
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
                integer_sequence<usize>,
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaContextSlot => {
            update_liveness_bytecode_array_iterator_write_accumulator_is_first_update::<
                { Bytecode::LdaContextSlot as u8 },
                integer_sequence<usize>,
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaImmutableContextSlot => {
            update_liveness_bytecode_array_iterator_write_accumulator_is_first_update::<
                { Bytecode::LdaImmutableContextSlot as u8 },
                integer_sequence<usize>,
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
                integer_sequence_0<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TestNull => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::TestNull as u8 },
                integer_sequence_0<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::TestUndefined => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::TestUndefined as u8 },
                integer_sequence_0<usize>,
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
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaLookupContextSlot => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::LdaLookupContextSlot as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaLookupGlobalSlot => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::LdaLookupGlobalSlot as u8 },
                integer_sequence<usize>,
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
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaLookupContextSlotInsideTypeof => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::LdaLookupContextSlotInsideTypeof as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LdaLookupGlobalSlotInsideTypeof => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::LdaLookupGlobalSlotInsideTypeof as u8 },
                integer_sequence<usize>,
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
                integer_sequence<usize>,
                { OperandType::Reg as u8 },
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::GetNamedPropertyFromSuper => {
            update_liveness_bytecode_array_iterator_read_write_accumulator_is_first_update::<
                { Bytecode::GetNamedPropertyFromSuper as u8 },
                integer_sequence<usize>,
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
                integer_sequence<usize>,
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
                integer_sequence<usize>,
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
                integer_sequence<usize>,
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
                integer_sequence_0<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::LogicalNot => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::LogicalNot as u8 },
                integer_sequence_0<usize>,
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
                integer_sequence<usize>,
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
                integer_sequence<usize>,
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
                integer_sequence<usize>,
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
                integer_sequence<usize>,
                { OperandType::RegList as u8 },
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::InvokeIntrinsic => {
            update_liveness_bytecode_array_iterator_write_accumulator_is_first_update::<
                { Bytecode::InvokeIntrinsic as u8 },
                integer_sequence<usize>,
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
                integer_sequence_0<usize>,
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
                integer_sequence_0<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ToBoolean => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::ToBoolean as u8 },
                integer_sequence_0<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CreateRegExpLiteral => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::CreateRegExpLiteral as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CreateArrayLiteral => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::CreateArrayLiteral as u8 },
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CreateArrayFromIterable => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::CreateArrayFromIterable as u8 },
                integer_sequence_0<usize>,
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
                integer_sequence<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CreateEmptyObjectLiteral => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::CreateEmptyObjectLiteral as u8 },
                integer_sequence_0<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CloneObject => {
            update_liveness_bytecode_array_iterator_write_accumulator_is_first_update::<
                { Bytecode::CloneObject as u8 },
                integer_sequence<usize>,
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
                integer_sequence<usize>,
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
                integer_sequence_0<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CreateUnmappedArguments => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::CreateUnmappedArguments as u8 },
                integer_sequence_0<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::CreateRestParameter => {
            update_liveness_bytecode_array_write_accumulator::<
                { Bytecode::CreateRestParameter as u8 },
                integer_sequence_0<usize>,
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
                integer_sequence<usize>,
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
                integer_sequence<usize>,
                { OperandType::Reg as u8 },
                1,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::SetPendingMessage => {
            update_liveness_bytecode_array_read_write_accumulator_is_first_update::<
                { Bytecode::SetPendingMessage as u8 },
                integer_sequence_0<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::Throw => {
            update_liveness_bytecode_array_is_first_update::<{ Bytecode::Throw as u8 }, integer_sequence_0<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::ReThrow => {
            update_liveness_bytecode_array_is_first_update::<{ Bytecode::ReThrow as u8 }, integer_sequence_0<usize>>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        Bytecode::Return => {
            update_liveness_bytecode_array_is_first_update::<{ Bytecode::Return as u8 }, integer_sequence_0<usize>>(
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
                integer_sequence_0<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        Bytecode::ThrowSuperAlreadyCalledIfNotTdzHole => {
            update_liveness_bytecode_array_is_first_update::<
                { Bytecode::ThrowSuperAlreadyCalledIfNotTdzHole as u8 },
                integer_sequence_0<usize>,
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
                integer_sequence<usize>,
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
                integer_sequence<usize>,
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
    assignments: *mut BytecodeLoopAssignments,
    iterator: *const BytecodeArrayIterator,
) {
    let num_operands = Bytecodes::number_of_operands(bytecode);
    let operand_types = Bytecodes::get_operand_types(bytecode);
    let mut i: i32 = 0;
    while i < num_operands {
        match *operand_types.offset(i as isize) {
            OperandType::RegInOut | OperandType::RegOut => {
                BytecodeLoopAssignments::add(assignments, BytecodeArrayIterator::get_register_operand(iterator, i));
            }
            OperandType::RegOutList => {
                let r = BytecodeArrayIterator::get_register_operand(iterator, i);
                i += 1;
                let reg_count = BytecodeArrayIterator::get_register_count_operand(iterator, i);
                BytecodeLoopAssignments::add_list(assignments, r, reg_count);
            }
            OperandType::RegOutPair => {
                BytecodeLoopAssignments::add_list(
                    assignments,
                    BytecodeArrayIterator::get_register_operand(iterator, i),
                    2,
                );
            }
            OperandType::RegOutTriple => {
                BytecodeLoopAssignments::add_list(
                    assignments,
                    BytecodeArrayIterator::get_register_operand(iterator, i),
                    3,
                );
            }
            // DCHECK(!Bytecodes::is_register_output_operand_type(operand_types[i]));
            _ => {}
        }
        i = i.wrapping_add(1);
    }
    if Bytecodes::writes_implicit_register(bytecode) {
        BytecodeLoopAssignments::add(assignments, Register::from_short_star(bytecode));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysisImpl {
    pub res: *mut BytecodeAnalysis,
    pub zone: *mut Zone,
    pub bytecode_array: Handle<BytecodeArray>,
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
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeArrayRandomIterator::destroy(&raw mut (*this).iterator);
        ZoneStack::destroy::<64, 64>(&raw mut (*this).loop_stack);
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
        this: *mut Self,
        res: *mut BytecodeAnalysis,
        bytecode_array: Handle<BytecodeArray>,
        zone: *mut Zone,
    ) {
        (*this).res = res;
        (*this).zone = zone;
        (*this).bytecode_array = bytecode_array;
        (*this).loop_infos = ZoneVector::new(zone);
        (*this).loop_stack = ZoneStack::new(zone);
        (*this).loop_end_index_queue = IntVector::new(zone);
        BytecodeArrayRandomIterator::construct(&raw mut (*this).iterator, bytecode_array, zone);
    }

    #[inline]
    pub unsafe fn push_loop(this: *mut Self, mut loop_header: i32, mut loop_end: i32, mut jump_loop_offset: i32) {
        rt::dcheck!(loop_header < loop_end);
        // DCHECK_LT(loop_stack.top().header_offset, loop_header);
        // DCHECK_EQ(res.end_to_header.find(loop_end), res.end_to_header.end());
        // DCHECK_EQ(std::ranges::find(loop_infos, loop_header, &LoopInfo::loop_start), loop_infos.end());
        let mut parent_offset = (*stack::top_mut_2::<64>(&raw mut (*this).loop_stack.base)).header_offset;
        MapI32I32ZoneAllocator::insert_pair_3::<(), ()>(
            &raw mut (*(*this).res).end_to_header.base,
            &mut pair::with_u1(loop_end, loop_header),
        );
        ZoneVector::<LoopInfo>::emplace_back_i32(
            &raw mut (*this).loop_infos,
            &raw mut parent_offset,
            &raw mut loop_header,
            &raw mut loop_end,
            &raw mut jump_loop_offset,
            &mut BytecodeArray::parameter_count(Self::bytecode_array(this).arrow().arrow().arrow()),
            &mut BytecodeArray::register_count(Self::bytecode_array(this).arrow().arrow().arrow()),
            &mut Self::zone(this),
        );
        if (*stack::top_mut_2::<64>(&raw mut (*this).loop_stack.base)).header_offset >= 0 {
            LoopInfo::mark_not_innermost(ZoneVector::index_mut(
                &raw mut (*this).loop_infos,
                (*stack::top_mut_2::<64>(&raw mut (*this).loop_stack.base)).loop_info_index as usize,
            ));
        }
        stack::<LoopStackEntry, ZoneDeque<LoopStackEntry>>::push::<64>(
            &raw mut (*this).loop_stack.base,
            &mut LoopStackEntry {
                header_offset: loop_header,
                loop_info_index: ZoneVector::size(&raw const (*this).loop_infos).wrapping_sub(1) as i32,
            },
        );
    }

    #[inline]
    pub unsafe fn analyze_liveness(this: *const Self) -> bool { (*(*this).res).analyze_liveness }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }

    #[inline]
    pub unsafe fn bytecode_array(this: *const Self) -> DirectHandle<BytecodeArray> {
        DirectHandle::from_handle((*this).bytecode_array)
    }

    #[inline]
    pub unsafe fn liveness_map(this: *mut Self) -> *mut BytecodeLivenessMap {
        optional::deref_mut(&raw mut (*(*this).res).liveness_map)
    }
}

impl rt::Destroy for BytecodeAnalysisImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeAnalysisImpl) { BytecodeAnalysisImpl::destroy(this) }
}

impl BytecodeAnalysisImpl {
    #[inline]
    pub unsafe fn analyze_bc_in_loop(this: *mut Self, current_offset: i32, current_loop_info: *mut LoopInfo) {
        let suspend_id =
            BytecodeArrayIterator::get_unsigned_immediate_operand(&raw const (*this).iterator.base, 3) as i32;
        let resume_offset =
            current_offset.wrapping_add(BytecodeArrayIterator::current_bytecode_size(&raw const (*this).iterator.base));
        LoopInfo::add_resume_target(current_loop_info, &ResumeJumpTarget::leaf(suspend_id, resume_offset));
    }

    #[inline]
    pub unsafe fn analyze_bc_in_loop_resume_generator(
        this: *mut Self,
        current_offset: i32,
        current_loop_info: *mut LoopInfo,
    ) {
        LoopInfo::mark_resumable(current_loop_info);
    }

    pub unsafe fn analyze(this: *mut Self) {
        rt::dcheck!((*(*this).res).bytecode_count == -1);
        (*(*this).res).bytecode_count = BytecodeArrayRandomIterator::size(&raw const (*this).iterator);
        stack::<LoopStackEntry, ZoneDeque<LoopStackEntry>>::push::<64>(
            &raw mut (*this).loop_stack.base,
            &mut LoopStackEntry { header_offset: -1, loop_info_index: -1 },
        );
        let mut next_bytecode_in_liveness: *mut BytecodeLivenessState = ptr::null_mut();
        let osr_loop_end_offset_ = (*(*this).res).osr_bailout_id.to_int();
        rt::dcheck!((osr_loop_end_offset_ < 0) == (*(*this).res).osr_bailout_id.is_none());
        if Self::analyze_liveness(this) {
            optional::<BytecodeLivenessMap>::emplace_2::<i32, *mut Zone, i32>(
                &raw mut (*(*this).res).liveness_map,
                &mut BytecodeArray::length(Self::bytecode_array(this).arrow().arrow().arrow()),
                &mut Self::zone(this),
            );
        }
        BytecodeArrayRandomIterator::go_to_end(&raw mut (*this).iterator);
        while BytecodeArrayRandomIterator::is_valid(&raw const (*this).iterator) {
            let bytecode = BytecodeArrayIterator::current_bytecode(&raw const (*this).iterator.base);
            let current_offset = BytecodeArrayIterator::current_offset(&raw const (*this).iterator.base);
            if matches!(bytecode, Bytecode::JumpLoop) {
                // Every byte up to and including the last byte within the backwards jump
                // instruction is considered part of the loop, set loop end accordingly.
                let loop_end = current_offset
                    .wrapping_add(BytecodeArrayIterator::current_bytecode_size(&raw const (*this).iterator.base));
                let loop_header = BytecodeArrayIterator::get_jump_target_offset(&raw const (*this).iterator.base);
                Self::push_loop(this, loop_header, loop_end, current_offset);
                if current_offset == osr_loop_end_offset_ {
                    (*(*this).res).osr_entry_point = loop_header;
                } else if current_offset < osr_loop_end_offset_ {
                    // Assert that we've found the osr_entry_point if we've gone past the
                    // osr_loop_end_offset. Note, we are iterating the bytecode in reverse,
                    // so the less-than in the above condition is correct.
                    rt::dcheck!(0 <= (*(*this).res).osr_entry_point);
                }
                // Save the index so that we can do another pass later.
                if Self::analyze_liveness(this) {
                    IntVector::push_back(
                        &raw mut (*this).loop_end_index_queue,
                        &mut BytecodeArrayRandomIterator::current_index(&raw const (*this).iterator),
                    );
                }
            }
            // We have to pop from loop_stack if:
            // 1) We entered the body of the loop
            // 2) If we have a JumpLoop that jumps to itself (i.e an empty loop)
            let in_loop = stack::size_2(&raw const (*this).loop_stack.base) > 1
                && (!matches!(bytecode, Bytecode::JumpLoop)
                    || BytecodeArrayIterator::get_jump_target_offset(&raw const (*this).iterator.base)
                        == current_offset);
            if in_loop {
                let current_loop = stack::top_mut_2::<64>(&raw mut (*this).loop_stack.base);
                let current_loop_info =
                    ZoneVector::index_mut(&raw mut (*this).loop_infos, (*current_loop).loop_info_index as usize);
                // TODO(leszeks): Ideally, we'd only set values that were assigned in
                // the loop *and* are live when the loop exits. However, this requires
                // tracking the out-liveness of *all* loop exits, which is not
                // information we currently have.
                update_assignments(
                    bytecode,
                    LoopInfo::assignments_mut(current_loop_info),
                    &raw const (*this).iterator.base,
                );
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
                        Self::analyze_bc_in_loop(this, current_offset, current_loop_info);
                    }
                    Bytecode::ResumeGenerator => {
                        Self::analyze_bc_in_loop_resume_generator(this, current_offset, current_loop_info);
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
                if current_offset == (*current_loop).header_offset {
                    stack::<LoopStackEntry, ZoneDeque<LoopStackEntry>>::pop::<64>(&raw mut (*this).loop_stack.base);
                    if stack::size_2(&raw const (*this).loop_stack.base) > 1 {
                        // If there is still an outer loop, propagate inner loop assignments.
                        let parent_loop_info = ZoneVector::index_mut(
                            &raw mut (*this).loop_infos,
                            (*stack::top_mut_2::<64>(&raw mut (*this).loop_stack.base)).loop_info_index as usize,
                        );
                        if LoopInfo::resumable(current_loop_info) {
                            LoopInfo::mark_resumable(parent_loop_info);
                        }
                        BytecodeLoopAssignments::union_(
                            LoopInfo::assignments_mut(parent_loop_info),
                            LoopInfo::assignments_mut(current_loop_info),
                        );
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
                        let range = LoopInfo::resume_jump_targets(current_loop_info);
                        for target in rt::each(ZoneVector::begin(range), ZoneVector::end(range)) {
                            LoopInfo::add_resume_target(
                                parent_loop_info,
                                &ResumeJumpTarget::at_loop_header(current_offset, target),
                            );
                        }
                    } else {
                        // Otherwise, just propagate inner loop suspends to top-level.
                        let range = LoopInfo::resume_jump_targets(current_loop_info);
                        for target in rt::each(ZoneVector::begin(range), ZoneVector::end(range)) {
                            ZoneVector::push_back(
                                &raw mut (*(*this).res).resume_jump_targets,
                                &mut ResumeJumpTarget::at_loop_header(current_offset, target),
                            );
                        }
                    }
                }
            } else if matches!(bytecode, Bytecode::SuspendGenerator) {
                // If we're not in a loop, we still need to look for suspends.
                // TODO(leszeks): It would be nice to de-duplicate this with the in-loop
                // case
                let suspend_id =
                    BytecodeArrayIterator::get_unsigned_immediate_operand(&raw const (*this).iterator.base, 3) as i32;
                let resume_offset = current_offset
                    .wrapping_add(BytecodeArrayIterator::current_bytecode_size(&raw const (*this).iterator.base));
                ZoneVector::push_back(
                    &raw mut (*(*this).res).resume_jump_targets,
                    &mut ResumeJumpTarget::leaf(suspend_id, resume_offset),
                );
            }
            if Self::analyze_liveness(this) {
                let liveness = BytecodeLivenessMap::insert_new_liveness(Self::liveness_map(this), current_offset);
                update_liveness_bytecode_is_first_update(
                    bytecode,
                    liveness,
                    &raw mut next_bytecode_in_liveness,
                    &raw const (*this).iterator.base,
                    Self::bytecode_array(this),
                    Self::liveness_map(this),
                    Self::zone(this),
                );
            }
            BytecodeArrayRandomIterator::dec(&raw mut (*this).iterator);
        }
        // Now that we've collected all the loops, re-sort them by loop start and pass
        // along to the analysis result.
        SORT.call::<_, rt::MemberFn, _>(
            &raw mut (*this).loop_infos,
            RangesLess { _empty: 0 },
            rt::MemberFn::new(LoopInfo::loop_start as unsafe fn(*const LoopInfo) -> i32),
        );
        (*(*this).res).loop_infos = ZoneVector::<LoopInfo>::release(&raw mut (*this).loop_infos).to_vector();
        // DCHECK_EQ(loop_stack.size(), 1u);
        // DCHECK_EQ(loop_stack.top().header_offset, -1);
        // DCHECK(ResumeJumpTargetsAreValid());
        if !Self::analyze_liveness(this) {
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

        for loop_end_index in rt::values(
            IntVector::begin_mut(&raw mut (*this).loop_end_index_queue),
            IntVector::end_mut(&raw mut (*this).loop_end_index_queue),
        ) {
            BytecodeArrayRandomIterator::go_to_index(&raw mut (*this).iterator, loop_end_index);
            rt::dcheck!(matches!(
                BytecodeArrayIterator::current_bytecode(&raw const (*this).iterator.base),
                Bytecode::JumpLoop
            ));
            let header_offset = BytecodeArrayIterator::get_jump_target_offset(&raw const (*this).iterator.base);
            let end_offset = BytecodeArrayIterator::current_offset(&raw const (*this).iterator.base);
            let header_liveness = BytecodeLivenessMap::get_liveness_mut(Self::liveness_map(this), header_offset);
            let end_liveness = BytecodeLivenessMap::get_liveness_mut(Self::liveness_map(this), end_offset);
            if !BytecodeLivenessState::union_is_changed((*end_liveness).out, (*header_liveness).in_) {
                // Only update the loop body if the loop end liveness changed.
                continue;
            }
            BytecodeLivenessState::copy_from((*end_liveness).in_, (*end_liveness).out);
            next_bytecode_in_liveness = (*end_liveness).in_;
            // Advance into the loop body.
            BytecodeArrayRandomIterator::dec(&raw mut (*this).iterator);
            while BytecodeArrayIterator::current_offset(&raw const (*this).iterator.base) > header_offset {
                let bytecode = BytecodeArrayIterator::current_bytecode(&raw const (*this).iterator.base);
                let current_offset = BytecodeArrayIterator::current_offset(&raw const (*this).iterator.base);
                let liveness = BytecodeLivenessMap::get_liveness_mut(Self::liveness_map(this), current_offset);
                update_liveness_bytecode_no_is_first_update(
                    bytecode,
                    liveness,
                    &raw mut next_bytecode_in_liveness,
                    &raw const (*this).iterator.base,
                    Self::bytecode_array(this),
                    Self::liveness_map(this),
                    Self::zone(this),
                );
                BytecodeArrayRandomIterator::dec(&raw mut (*this).iterator);
            }
            // Now we are at the loop header. Since the in-liveness of the header can't
            // change, we need only to update the out-liveness.
            update_out_liveness_bytecode(
                BytecodeArrayIterator::current_bytecode(&raw const (*this).iterator.base),
                header_liveness,
                next_bytecode_in_liveness,
                &raw const (*this).iterator.base,
                Self::bytecode_array(this),
                Self::liveness_map(this),
                Self::zone(this),
            );
        }
        rt::dcheck!(Self::analyze_liveness(this));
        if V8_FLAGS.trace_environment_liveness.to_value() {
            rt::object!(of = StdoutStream::construct());
            Self::print_liveness_to(this, of as *mut ostream);
        }
        // DCHECK(LivenessIsValid());
    }
}

impl BytecodeAnalysis {
    /// Return true if the given offset is a loop header
    pub unsafe fn is_loop_header(this: *const Self, offset: i32) -> bool {
        let it = LOWER_BOUND.call_loop_info(
            (*this).loop_infos,
            &raw const offset,
            RangesLess { _empty: 0 },
            rt::MemberFn::new(LoopInfo::loop_start as unsafe fn(*const LoopInfo) -> i32),
        );
        it != (*this).loop_infos.end() && LoopInfo::loop_start(it) == offset
    }

    /// Get the loop header offset of the containing loop for arbitrary
    /// {offset}, or -1 if the {offset} is not inside any loop.
    pub unsafe fn get_loop_offset_for(this: *const Self, offset: i32) -> i32 {
        let loop_end_to_header =
            MapI32I32ZoneAllocator::upper_bound(&raw const (*this).end_to_header.base, &raw const offset);
        // If there is no next end => offset is not in a loop.
        if eq_tree_const_iterator(
            loop_end_to_header,
            MapI32I32ZoneAllocator::end(&raw const (*this).end_to_header.base),
        ) {
            return -1;
        }
        // If the header precedes the offset, this is the loop
        //
        //   .> header  <--loop_end_to_header
        //   |
        //   |  <--offset
        //   |
        //   `- end
        if (*MapConstIteratorI32I32::arrow(&raw const loop_end_to_header)).second <= offset {
            return (*MapConstIteratorI32I32::arrow(&raw const loop_end_to_header)).second;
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
            (*this).loop_infos,
            &raw const offset,
            RangesLess { _empty: 0 },
            rt::MemberFn::new(LoopInfo::loop_start as unsafe fn(*const LoopInfo) -> i32),
        );
        // DCHECK_NE(it, loop_infos.end());
        LoopInfo::parent_offset(it)
    }

    /// Get the loop end offset given the header offset of an innermost loop
    pub unsafe fn get_loop_end_offset_for_innermost(this: *const Self, header_offset: i32) -> i32 {
        rt::dcheck!(LoopInfo::innermost(Self::get_loop_info_for(this, header_offset)));
        let loop_end_to_header =
            MapI32I32ZoneAllocator::upper_bound(&raw const (*this).end_to_header.base, &header_offset.wrapping_add(1));
        // DCHECK_EQ(loop_end_to_header->second, header_offset);
        (*MapConstIteratorI32I32::arrow(&raw const loop_end_to_header)).first
    }

    /// Get the loop info of the loop header at {header_offset}.
    pub unsafe fn get_loop_info_for(this: *const Self, header_offset: i32) -> *const LoopInfo {
        rt::dcheck!(Self::is_loop_header(this, header_offset));
        let it = LOWER_BOUND.call_loop_info(
            (*this).loop_infos,
            &raw const header_offset,
            RangesLess { _empty: 0 },
            rt::MemberFn::new(LoopInfo::loop_start as unsafe fn(*const LoopInfo) -> i32),
        );
        rt::dcheck!(LoopInfo::loop_start(it) == header_offset);
        it
    }

    /// Try to get the loop info of the loop header at {header_offset}, returning
    /// null if there isn't any.
    pub unsafe fn try_get_loop_info_for(this: *const Self, header_offset: i32) -> *const LoopInfo {
        let it = LOWER_BOUND.call_loop_info(
            (*this).loop_infos,
            &raw const header_offset,
            RangesLess { _empty: 0 },
            rt::MemberFn::new(LoopInfo::loop_start as unsafe fn(*const LoopInfo) -> i32),
        );
        if it == (*this).loop_infos.end() || LoopInfo::loop_start(it) != header_offset {
            return ptr::null();
        }
        it
    }

    /// Gets the in-/out-liveness for the bytecode at {offset}.
    pub unsafe fn get_in_liveness_for(this: *const Self, offset: i32) -> *const BytecodeLivenessState {
        if !(*this).analyze_liveness {
            return ptr::null();
        }
        (*Self::liveness_map(this)).get_in_liveness(offset)
    }

    pub unsafe fn get_out_liveness_for(this: *const Self, offset: i32) -> *const BytecodeLivenessState {
        if !(*this).analyze_liveness {
            return ptr::null();
        }
        (*Self::liveness_map(this)).get_out_liveness(offset)
    }
}

impl BytecodeAnalysisImpl {
    pub unsafe fn print_liveness_to(this: *const Self, os: *mut ostream) -> *mut ostream {
        rt::object!(iterator = BytecodeArrayIterator::construct((*this).bytecode_array, 0));
        while !BytecodeArrayIterator::done(iterator) {
            let current_offset = BytecodeArrayIterator::current_offset(iterator);
            let in_liveness = BytecodeAnalysis::get_in_liveness_for((*this).res, current_offset);
            let out_liveness = BytecodeAnalysis::get_out_liveness_for((*this).res, current_offset);
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                to_string(t.p(), in_liveness);
                print_str(
                    ostream::shl_i32(
                        print_str(
                            print_string(print_str(print_string(os, t.live()), c" -> ".as_ptr()), {
                                to_string(t_2.p(), out_liveness);
                                t_2.live()
                            }),
                            c" | ".as_ptr(),
                        ),
                        current_offset,
                    ),
                    c": ".as_ptr(),
                );
            }
            ostream::shl(BytecodeArrayIterator::print_current_bytecode_to(iterator, os), Some(endl));
            BytecodeArrayIterator::advance(iterator);
        }
        os
    }
}

impl BytecodeAnalysis {
    pub unsafe fn construct(
        this: *mut Self,
        bytecode_array: Handle<BytecodeArray>,
        zone: *mut Zone,
        osr_bailout_id: BytecodeOffset,
        analyze_liveness: bool,
    ) {
        (*this).osr_bailout_id = osr_bailout_id;
        (*this).analyze_liveness = analyze_liveness;
        (*this).resume_jump_targets = ZoneVector::new(zone);
        ZoneMapLess::construct(&raw mut (*this).end_to_header, zone);
        (*this).loop_infos = ConstVector::new();
        (*this).osr_entry_point = -1;
        (*this).liveness_map = optional::new();
        (*this).bytecode_count = -1;
        rt::object!(analysis = BytecodeAnalysisImpl::construct(this, bytecode_array, zone));
        BytecodeAnalysisImpl::analyze(analysis);
        // DCHECK_IMPLIES(analyze_liveness, liveness_map.has_value());
        rt::dcheck!((*this).bytecode_count != -1);
    }
}

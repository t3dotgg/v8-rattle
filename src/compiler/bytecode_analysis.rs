// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/bytecode-analysis.cc, src/compiler/bytecode-analysis.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__algorithm::ranges_lower_bound::lower_bound;
use crate::lib::__algorithm::ranges_sort::sort;
use crate::lib::__algorithm::ranges_upper_bound::upper_bound;
use crate::lib::__functional::ranges_operations::less;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::lib::__tree::{__tree_const_iterator_5da7, __tree_node___value_type_i32_i32_void_ptr};
use crate::lib::__utility::integer_sequence::{
    __Cr_integer_sequence_092f5, __Cr_integer_sequence_6d1a1, __Cr_integer_sequence_9525d, __Cr_integer_sequence_b4991,
    __Cr_integer_sequence_b668b, integer_sequence_usize_0,
};
use crate::lib::__utility::pair::pair;
use crate::lib::map::{__Cr_op_eq_T_T_70eaf, __map_const_iterator, map_i32_i32_less_i32_9142};
use crate::lib::stack::stack_LoopStackEntry_3fab;
use crate::lib::string::basic_string;
use crate::src::base::logging::{CmpLEImpl_i32_i32, V8_Fatal};
use crate::src::base::vector::base_Vector_d161b;
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::compiler::bytecode_liveness_map::{BytecodeLiveness, BytecodeLivenessMap, BytecodeLivenessState, ToString};
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::interpreter::bytecode_array_iterator::{
    BytecodeArrayIterator, JumpTableTargetOffsets, JumpTableTargetOffsets_iterator,
};
use crate::src::interpreter::bytecode_array_random_iterator::BytecodeArrayRandomIterator;
use crate::src::interpreter::bytecode_operands::operand_type;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes, bytecode};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneStack, ZoneVector, internal_ZoneMap_10317};

impl BytecodeLoopAssignments {
    pub unsafe fn ctor(this: *mut Self, parameter_count: i32, register_count: i32, zone: *mut Zone) {
        (*this).parameter_count_ = parameter_count;
        (*this).bit_vector_ = Zone::New_BitVector(zone, parameter_count.wrapping_add(register_count), zone);
    }

    pub unsafe fn Add(this: *mut Self, r: Register) {
        if r.is_parameter() {
            BitVector::Add((*this).bit_vector_, r.ToParameterIndex());
        } else {
            BitVector::Add((*this).bit_vector_, (*this).parameter_count_.wrapping_add(r.index()));
        }
    }

    pub unsafe fn AddList(this: *mut Self, r: Register, count: u32) {
        BitVector::Add_i32((*this).bit_vector_, (*this).parameter_count_.wrapping_add(r.index()), count as i32);
    }

    pub unsafe fn Union(this: *mut Self, other: *const Self) {
        BitVector::Union((*this).bit_vector_, (*other).bit_vector_);
    }

    pub unsafe fn ContainsParameter(this: *const Self, index: i32) -> bool {
        BitVector::Contains((*this).bit_vector_, index)
    }

    pub unsafe fn ContainsLocal(this: *const Self, index: i32) -> bool {
        BitVector::Contains((*this).bit_vector_, (*this).parameter_count_.wrapping_add(index))
    }
}

impl ResumeJumpTarget {
    pub unsafe fn ctor(this: *mut Self, suspend_id: i32, target_offset: i32, final_target_offset: i32) {
        (*this).suspend_id_ = suspend_id;
        (*this).target_offset_ = target_offset;
        (*this).final_target_offset_ = final_target_offset;
    }

    /// Create a resume jump target representing an actual resume.
    pub unsafe fn Leaf(suspend_id: i32, target_offset: i32) -> Self {
        rt::local!(v_1, Self);
        Self::ctor(v_1, suspend_id, target_offset, target_offset);
        *v_1
    }

    /// Create a resume jump target at a loop header, which will have another
    /// resume jump after the loop header is crossed.
    pub unsafe fn AtLoopHeader(loop_header_offset: i32, next: *const Self) -> Self {
        rt::local!(v_1, Self);
        Self::ctor(v_1, (*next).suspend_id(), loop_header_offset, (*next).target_offset());
        *v_1
    }
}

pub unsafe fn UpdateInLivenessForOutOperand_196_19_0(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    let r = BytecodeArrayIterator::GetRegisterOperand(iterator, 0);
    let reg_count = BytecodeArrayIterator::GetRegisterCountOperand(iterator, (0usize + 1) as i32);
    BytecodeLivenessState::MarkRegistersDead(in_liveness, r.index(), reg_count as i32);
}

pub unsafe fn local_UpdateInLivenessForOutOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_a89c5<
    const N: i32,
    const M: i32,
>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    let r = BytecodeArrayIterator::GetRegisterOperand(iterator, N);
    BytecodeLivenessState::MarkRegistersDead(in_liveness, r.index(), M);
}

pub unsafe fn local_UpdateInLivenessForOutOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_f2565<
    const N: i32,
>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    let r = BytecodeArrayIterator::GetRegisterOperand(iterator, N);
    if !r.is_parameter() {
        BytecodeLivenessState::MarkRegisterDead(in_liveness, r.index());
    }
}

pub unsafe fn local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f<const N: i32>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    let r = BytecodeArrayIterator::GetRegisterOperand(iterator, N);
    if !r.is_parameter() {
        BytecodeLivenessState::MarkRegisterLive(in_liveness, r.index());
    }
}

pub unsafe fn local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_b184d(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    let r = BytecodeArrayIterator::GetRegisterOperand(iterator, 1);
    let reg_count = BytecodeArrayIterator::GetRegisterCountOperand(iterator, (1usize + 1) as i32);
    if !r.is_parameter() {
        BytecodeLivenessState::MarkRegistersLive(in_liveness, r.index(), reg_count as i32);
    }
}

pub unsafe fn UpdateInLivenessForInOperand_181_17_2(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    let r = BytecodeArrayIterator::GetRegisterOperand(iterator, 2);
    BytecodeLivenessState::MarkRegistersLive(in_liveness, r.index(), 2);
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_a58ad<T: Copy>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: T,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    BytecodeLivenessState::MarkAccumulatorDead(in_liveness);
    BytecodeLivenessState::MarkAccumulatorLive(in_liveness);
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<0>(
        in_liveness,
        iterator,
    );
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_38ba3<T: Copy>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: T,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    BytecodeLivenessState::MarkAccumulatorDead(in_liveness);
    BytecodeLivenessState::MarkAccumulatorLive(in_liveness);
}

pub unsafe fn UpdateInLiveness_196_5_19_13_0_1(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: __Cr_integer_sequence_9525d<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    UpdateInLivenessForOutOperand_196_19_0(in_liveness, iterator);
    BytecodeLivenessState::MarkAccumulatorLive(in_liveness);
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_8bf33(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: __Cr_integer_sequence_6d1a1<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    BytecodeLivenessState::MarkAccumulatorDead(in_liveness);
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<0>(
        in_liveness,
        iterator,
    );
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_b184d(in_liveness, iterator);
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_e23b3(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: __Cr_integer_sequence_b668b<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    BytecodeLivenessState::MarkAccumulatorDead(in_liveness);
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_b184d(in_liveness, iterator);
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_1c003<T: Copy, const N: i32>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: T,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    BytecodeLivenessState::MarkAccumulatorDead(in_liveness);
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<0>(
        in_liveness,
        iterator,
    );
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<N>(
        in_liveness,
        iterator,
    );
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_fe741(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: __Cr_integer_sequence_6d1a1<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    BytecodeLivenessState::MarkAccumulatorDead(in_liveness);
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<0>(
        in_liveness,
        iterator,
    );
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<1>(
        in_liveness,
        iterator,
    );
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<2>(
        in_liveness,
        iterator,
    );
}

pub unsafe fn UpdateInLiveness_108_2_15_15_15_15_9_0_1_2_3_4(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: __Cr_integer_sequence_092f5<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    BytecodeLivenessState::MarkAccumulatorDead(in_liveness);
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<0>(
        in_liveness,
        iterator,
    );
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<1>(
        in_liveness,
        iterator,
    );
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<2>(
        in_liveness,
        iterator,
    );
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<3>(
        in_liveness,
        iterator,
    );
}

pub unsafe fn UpdateInLiveness_115_4_4_16_13_20_0_1_2_3(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: __Cr_integer_sequence_6d1a1<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    local_UpdateInLivenessForOutOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_a89c5::<3, 2>(
        in_liveness,
        iterator,
    );
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_b184d(in_liveness, iterator);
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_8e2bd<T: Copy>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: T,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    BytecodeLivenessState::MarkAccumulatorDead(in_liveness);
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<0>(
        in_liveness,
        iterator,
    );
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_36891(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: __Cr_integer_sequence_6d1a1<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    BytecodeLivenessState::MarkAccumulatorDead(in_liveness);
    BytecodeLivenessState::MarkAccumulatorLive(in_liveness);
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<0>(
        in_liveness,
        iterator,
    );
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_b184d(in_liveness, iterator);
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_4dcb5<T: Copy>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: T,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    BytecodeLivenessState::MarkAccumulatorDead(in_liveness);
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_4c3b3<
    T: Copy,
    const N: i32,
    const M: i32,
>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: T,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    BytecodeLivenessState::MarkAccumulatorDead(in_liveness);
    BytecodeLivenessState::MarkAccumulatorLive(in_liveness);
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<N>(
        in_liveness,
        iterator,
    );
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<M>(
        in_liveness,
        iterator,
    );
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_0d1a3<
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
    BytecodeLivenessState::MarkAccumulatorDead(in_liveness);
    BytecodeLivenessState::MarkAccumulatorLive(in_liveness);
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<N>(
        in_liveness,
        iterator,
    );
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<M>(
        in_liveness,
        iterator,
    );
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<K>(
        in_liveness,
        iterator,
    );
}

pub unsafe fn UpdateInLiveness_8_3_15_15_15_15_0_1_2_3(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: __Cr_integer_sequence_6d1a1<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    BytecodeLivenessState::MarkAccumulatorDead(in_liveness);
    BytecodeLivenessState::MarkAccumulatorLive(in_liveness);
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<0>(
        in_liveness,
        iterator,
    );
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<1>(
        in_liveness,
        iterator,
    );
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<2>(
        in_liveness,
        iterator,
    );
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<3>(
        in_liveness,
        iterator,
    );
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_0277b<T: Copy, const N: i32>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: T,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    BytecodeLivenessState::MarkAccumulatorLive(in_liveness);
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<0>(
        in_liveness,
        iterator,
    );
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<N>(
        in_liveness,
        iterator,
    );
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_ac0d7(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: __Cr_integer_sequence_b668b<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    BytecodeLivenessState::MarkAccumulatorLive(in_liveness);
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<0>(
        in_liveness,
        iterator,
    );
}

pub unsafe fn UpdateInLiveness_103_0_15_15_20_0_1_2(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: __Cr_integer_sequence_b668b<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    local_UpdateInLivenessForOutOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_a89c5::<2, 2>(
        in_liveness,
        iterator,
    );
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<0>(
        in_liveness,
        iterator,
    );
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<1>(
        in_liveness,
        iterator,
    );
}

pub unsafe fn UpdateInLiveness_181_2_15_15_17_9_0_1_2_3(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: __Cr_integer_sequence_6d1a1<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    BytecodeLivenessState::MarkAccumulatorDead(in_liveness);
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<0>(
        in_liveness,
        iterator,
    );
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<1>(
        in_liveness,
        iterator,
    );
    UpdateInLivenessForInOperand_181_17_2(in_liveness, iterator);
}

pub unsafe fn UpdateInLiveness_180_5_21_9_0_1(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: __Cr_integer_sequence_9525d<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    local_UpdateInLivenessForOutOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_a89c5::<0, 3>(
        in_liveness,
        iterator,
    );
    BytecodeLivenessState::MarkAccumulatorLive(in_liveness);
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_3084b<T: Copy, const N: i32>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: T,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    local_UpdateInLivenessForOutOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_f2565::<N>(
        in_liveness,
        iterator,
    );
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<0>(
        in_liveness,
        iterator,
    );
}

pub unsafe fn UpdateInLiveness_integer_sequence_usize_0(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: integer_sequence_usize_0,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    local_UpdateInLivenessForOutOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_f2565::<0>(
        in_liveness,
        iterator,
    );
    BytecodeLivenessState::MarkAccumulatorLive(in_liveness);
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_8c569<T: Copy>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: T,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    BytecodeLivenessState::MarkAccumulatorLive(in_liveness);
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_5dbcb(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: __Cr_integer_sequence_b668b<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<1>(
        in_liveness,
        iterator,
    );
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<2>(
        in_liveness,
        iterator,
    );
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_26cd3<T: Copy>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: T,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    local_UpdateInLivenessForInOperand_BytecodeLivenessState_ptr_BytecodeArrayIterator_6a64f::<0>(
        in_liveness,
        iterator,
    );
}

pub unsafe fn UpdateInLiveness_194_2_15_19_13_0_1_2(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: __Cr_integer_sequence_b668b<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // The generator object has to be live.
    let generator_reg = BytecodeArrayIterator::GetRegisterOperand(iterator, 0);
    BytecodeLivenessState::MarkRegisterLive(in_liveness, generator_reg.index());
}

pub unsafe fn UpdateInLiveness_integer_sequence_usize<const BYTECODE: u8>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: __Cr_integer_sequence_b4991<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // Otherwise, walk all accumulator and register writes and reads.
    BytecodeLivenessState::MarkRegisterDead(in_liveness, Register::FromShortStar(BYTECODE).index());
    BytecodeLivenessState::MarkAccumulatorLive(in_liveness);
}

pub unsafe fn UpdateInLiveness_193_1_15_16_13_12_0_1_2_3(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    p3: __Cr_integer_sequence_6d1a1<usize>,
) {
    // Special case Suspend and Resume to just pass through liveness.
    // The generator object has to be live.
    let generator_reg = BytecodeArrayIterator::GetRegisterOperand(iterator, 0);
    BytecodeLivenessState::MarkRegisterLive(in_liveness, generator_reg.index());
    // Suspend additionally reads and returns the accumulator
    BytecodeLivenessState::MarkAccumulatorLive(in_liveness);
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_d7105<T: Copy>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_a58ad::<T>(
        in_liveness,
        iterator,
        rt::zeroed::<T>(),
    );
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_bb733<T: Copy>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_38ba3::<T>(
        in_liveness,
        iterator,
        rt::zeroed::<T>(),
    );
}

pub unsafe fn UpdateInLiveness_196_5_19_13(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    UpdateInLiveness_196_5_19_13_0_1(in_liveness, iterator, rt::zeroed!(__Cr_integer_sequence_9525d<usize>));
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_06621(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_8bf33(
        in_liveness,
        iterator,
        rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>),
    );
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_0f7b3(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_e23b3(
        in_liveness,
        iterator,
        rt::zeroed!(__Cr_integer_sequence_b668b<usize>),
    );
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_d42f5<T: Copy, const N: i32>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_1c003::<T, N>(
        in_liveness,
        iterator,
        rt::zeroed::<T>(),
    );
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_d0727(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_fe741(
        in_liveness,
        iterator,
        rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>),
    );
}

pub unsafe fn UpdateInLiveness_108_2_15_15_15_15_9(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    UpdateInLiveness_108_2_15_15_15_15_9_0_1_2_3_4(
        in_liveness,
        iterator,
        rt::zeroed!(__Cr_integer_sequence_092f5<usize>),
    );
}

pub unsafe fn UpdateInLiveness_115_4_4_16_13_20(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    UpdateInLiveness_115_4_4_16_13_20_0_1_2_3(in_liveness, iterator, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>));
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_f1893<T: Copy>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_8e2bd::<T>(
        in_liveness,
        iterator,
        rt::zeroed::<T>(),
    );
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_501a3(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_36891(
        in_liveness,
        iterator,
        rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>),
    );
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_be027<T: Copy>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_4dcb5::<T>(
        in_liveness,
        iterator,
        rt::zeroed::<T>(),
    );
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_43a2d<
    T: Copy,
    const N: i32,
    const M: i32,
>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_4c3b3::<T, N, M>(
        in_liveness,
        iterator,
        rt::zeroed::<T>(),
    );
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_134df<
    T: Copy,
    const N: i32,
    const M: i32,
    const K: i32,
>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_0d1a3::<T, N, M, K>(
        in_liveness,
        iterator,
        rt::zeroed::<T>(),
    );
}

pub unsafe fn UpdateInLiveness_8_3_15_15_15_15(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    UpdateInLiveness_8_3_15_15_15_15_0_1_2_3(in_liveness, iterator, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>));
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_3ca07<T: Copy, const N: i32>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_0277b::<T, N>(
        in_liveness,
        iterator,
        rt::zeroed::<T>(),
    );
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_63b17(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_ac0d7(
        in_liveness,
        iterator,
        rt::zeroed!(__Cr_integer_sequence_b668b<usize>),
    );
}

pub unsafe fn UpdateInLiveness_103_0_15_15_20(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    UpdateInLiveness_103_0_15_15_20_0_1_2(in_liveness, iterator, rt::zeroed!(__Cr_integer_sequence_b668b<usize>));
}

pub unsafe fn UpdateInLiveness_181_2_15_15_17_9(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    UpdateInLiveness_181_2_15_15_17_9_0_1_2_3(in_liveness, iterator, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>));
}

pub unsafe fn UpdateInLiveness_180_5_21_9(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    UpdateInLiveness_180_5_21_9_0_1(in_liveness, iterator, rt::zeroed!(__Cr_integer_sequence_9525d<usize>));
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_e793d<T: Copy, const N: i32>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_3084b::<T, N>(
        in_liveness,
        iterator,
        rt::zeroed::<T>(),
    );
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_3a623(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    UpdateInLiveness_integer_sequence_usize_0(in_liveness, iterator, rt::zeroed!(integer_sequence_usize_0));
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_854bd<T: Copy>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_8c569::<T>(
        in_liveness,
        iterator,
        rt::zeroed::<T>(),
    );
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_bb05f(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_5dbcb(
        in_liveness,
        iterator,
        rt::zeroed!(__Cr_integer_sequence_b668b<usize>),
    );
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_49bcf<T: Copy>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_26cd3::<T>(
        in_liveness,
        iterator,
        rt::zeroed::<T>(),
    );
}

pub unsafe fn UpdateInLiveness_194_2_15_19_13(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    UpdateInLiveness_194_2_15_19_13_0_1_2(in_liveness, iterator, rt::zeroed!(__Cr_integer_sequence_b668b<usize>));
}

pub unsafe fn local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_83cb5<const BYTECODE: u8>(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    UpdateInLiveness_integer_sequence_usize::<BYTECODE>(
        in_liveness,
        iterator,
        rt::zeroed!(__Cr_integer_sequence_b4991<usize>),
    );
}

pub unsafe fn UpdateInLiveness_193_1_15_16_13_12(
    in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
) {
    UpdateInLiveness_193_1_15_16_13_12_0_1_2_3(in_liveness, iterator, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>));
}

pub unsafe fn EnsureOutLivenessIsNotAlias_0(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut BytecodeLivenessState,
    zone: *mut Zone,
) {
    // We should have copied the next bytecode's in liveness already in the
    // first pass, so on subsequent passes this should already not be an alias.
}

pub unsafe fn EnsureOutLivenessIsNotAlias_1(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut BytecodeLivenessState,
    zone: *mut Zone,
) {
    if (*liveness).out == next_bytecode_in_liveness {
        // If the out-liveness is aliasing the next bytecode's in-liveness,
        // reallocate it and copy the data to the newly allocated state.
        (*liveness).out =
            Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, next_bytecode_in_liveness, zone);
    }
}

pub unsafe fn local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f<const BYTECODE: u8>(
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
    if BYTECODE == bytecode::kSuspendGenerator || BYTECODE == bytecode::kResumeGenerator {
        BytecodeLivenessState::Union((*liveness).out, next_bytecode_in_liveness);
        return;
    }
    // Special case SwitchOnGeneratorState to ignore resume liveness, since that's
    // a pass through. Instead, just consider the fallthrough live, plus the
    // generator register itself for the resumes.
    if BYTECODE == bytecode::kSwitchOnGeneratorState {
        BytecodeLivenessState::Union((*liveness).out, next_bytecode_in_liveness);
        return;
    }
    // Update from next bytecode (unless there isn't one or this is an
    // unconditional jump).
    if !next_bytecode_in_liveness.is_null()
        && !Bytecodes::IsUnconditionalJump(BYTECODE)
        && !Bytecodes::Returns(BYTECODE)
        && !Bytecodes::UnconditionallyThrows(BYTECODE)
    {
        BytecodeLivenessState::Union((*liveness).out, next_bytecode_in_liveness);
    }
    // Update from jump target (if any). Skip loops, we update these manually in
    // the liveness iterations.
    if Bytecodes::IsForwardJump(BYTECODE) {
        let target_offset = BytecodeArrayIterator::GetJumpTargetOffset(iterator);
        EnsureOutLivenessIsNotAlias_0(liveness, next_bytecode_in_liveness, zone);
        BytecodeLivenessState::Union((*liveness).out, (*liveness_map).GetInLiveness(target_offset));
    } else if Bytecodes::IsSwitch(BYTECODE) {
        EnsureOutLivenessIsNotAlias_0(liveness, next_bytecode_in_liveness, zone);
        let range_1 = BytecodeArrayIterator::GetJumpTableTargetOffsets(iterator);
        let mut begin_1 = JumpTableTargetOffsets::begin(&raw const range_1);
        let end_1 = JumpTableTargetOffsets::end(&raw const range_1);
        while JumpTableTargetOffsets_iterator::op_ne(&raw mut begin_1, &raw const end_1) {
            let entry = JumpTableTargetOffsets_iterator::op_deref(&raw mut begin_1);
            BytecodeLivenessState::Union((*liveness).out, (*liveness_map).GetInLiveness(entry.target_offset));
            JumpTableTargetOffsets_iterator::op_inc(&raw mut begin_1);
        }
    }
    // Update from exception handler (if any).
    if !Bytecodes::IsWithoutExternalSideEffects(BYTECODE) {
        // TODO(leszeks): We should look up this range only once per entry.
        rt::local!(table, HandlerTable);
        HandlerTable::ctor_Tagged_BytecodeArray(table, bytecode_array.internal_op_deref_const_6bcd5());
        let handler_index =
            HandlerTable::LookupHandlerIndexForRange(table, BytecodeArrayIterator::current_offset(iterator));
        if handler_index != HandlerTable::kNoHandlerFound {
            let index = handler_index as u32;
            EnsureOutLivenessIsNotAlias_0(liveness, next_bytecode_in_liveness, zone);
            let was_accumulator_live = BytecodeLivenessState::AccumulatorIsLive((*liveness).out);
            BytecodeLivenessState::Union((*liveness).out, {
                let a_1 = HandlerTable::GetRangeHandler(table, index);
                (*liveness_map).GetInLiveness(a_1)
            });
            BytecodeLivenessState::MarkRegisterLive((*liveness).out, HandlerTable::GetRangeData(table, index));
            if !was_accumulator_live {
                // The accumulator is reset to the exception on entry into a handler,
                // and so shouldn't be considered live coming out of this bytecode just
                // because it's live coming into the handler. So, kill the accumulator
                // if the handler is the only thing that made it live.
                BytecodeLivenessState::MarkAccumulatorDead((*liveness).out);
                // TODO(leszeks): Ideally the accumulator wouldn't be considered live at
                // the start of the handler, but looking up if the current bytecode is
                // the start of a handler is not free, so we should only do it if we
                // decide it's necessary.
            }
        }
    }
}

pub unsafe fn local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__03917<const BYTECODE: u8>(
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
    if BYTECODE == bytecode::kSuspendGenerator || BYTECODE == bytecode::kResumeGenerator {
        (*liveness).out = next_bytecode_in_liveness;
        return;
    }
    // Special case SwitchOnGeneratorState to ignore resume liveness, since that's
    // a pass through. Instead, just consider the fallthrough live, plus the
    // generator register itself for the resumes.
    if BYTECODE == bytecode::kSwitchOnGeneratorState {
        // The generator register won't be live in the fallthrough, so copy the
        // liveness and make it live here.
        let generator_reg = BytecodeArrayIterator::GetRegisterOperand(iterator, 0);
        (*liveness).out =
            Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, next_bytecode_in_liveness, zone);
        BytecodeLivenessState::MarkRegisterLive((*liveness).out, generator_reg.index());
        return;
    }
    // Update from next bytecode (unless there isn't one or this is an
    // unconditional jump).
    if !next_bytecode_in_liveness.is_null()
        && !Bytecodes::IsUnconditionalJump(BYTECODE)
        && !Bytecodes::Returns(BYTECODE)
        && !Bytecodes::UnconditionallyThrows(BYTECODE)
    {
        // On first update, we can assume that this out-liveness is the same as
        // the next liveness, and can directly alias it -- we'll allocate a new
        // one using EnsureOutLivenessIsNotAlias if it needs to be mutated.
        (*liveness).out = next_bytecode_in_liveness;
    } else {
        // Otherwise, on the first allocation we need to make sure that there is an
        // allocated out liveness.
        (*liveness).out = Zone::New_BytecodeLivenessState(
            zone,
            BytecodeArray::register_count(bytecode_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            zone,
        );
    }
    // Update from jump target (if any). Skip loops, we update these manually in
    // the liveness iterations.
    if Bytecodes::IsForwardJump(BYTECODE) {
        let target_offset = BytecodeArrayIterator::GetJumpTargetOffset(iterator);
        EnsureOutLivenessIsNotAlias_1(liveness, next_bytecode_in_liveness, zone);
        BytecodeLivenessState::Union((*liveness).out, (*liveness_map).GetInLiveness(target_offset));
    } else if Bytecodes::IsSwitch(BYTECODE) {
        EnsureOutLivenessIsNotAlias_1(liveness, next_bytecode_in_liveness, zone);
        let range_1 = BytecodeArrayIterator::GetJumpTableTargetOffsets(iterator);
        let mut begin_1 = JumpTableTargetOffsets::begin(&raw const range_1);
        let end_1 = JumpTableTargetOffsets::end(&raw const range_1);
        while JumpTableTargetOffsets_iterator::op_ne(&raw mut begin_1, &raw const end_1) {
            let entry = JumpTableTargetOffsets_iterator::op_deref(&raw mut begin_1);
            BytecodeLivenessState::Union((*liveness).out, (*liveness_map).GetInLiveness(entry.target_offset));
            JumpTableTargetOffsets_iterator::op_inc(&raw mut begin_1);
        }
    }
    // Update from exception handler (if any).
    if !Bytecodes::IsWithoutExternalSideEffects(BYTECODE) {
        // TODO(leszeks): We should look up this range only once per entry.
        rt::local!(table, HandlerTable);
        HandlerTable::ctor_Tagged_BytecodeArray(table, bytecode_array.internal_op_deref_const_6bcd5());
        let handler_index =
            HandlerTable::LookupHandlerIndexForRange(table, BytecodeArrayIterator::current_offset(iterator));
        if handler_index != HandlerTable::kNoHandlerFound {
            let index = handler_index as u32;
            EnsureOutLivenessIsNotAlias_1(liveness, next_bytecode_in_liveness, zone);
            let was_accumulator_live = BytecodeLivenessState::AccumulatorIsLive((*liveness).out);
            BytecodeLivenessState::Union((*liveness).out, {
                let a_1 = HandlerTable::GetRangeHandler(table, index);
                (*liveness_map).GetInLiveness(a_1)
            });
            BytecodeLivenessState::MarkRegisterLive((*liveness).out, HandlerTable::GetRangeData(table, index));
            if !was_accumulator_live {
                // The accumulator is reset to the exception on entry into a handler,
                // and so shouldn't be considered live coming out of this bytecode just
                // because it's live coming into the handler. So, kill the accumulator
                // if the handler is the only thing that made it live.
                BytecodeLivenessState::MarkAccumulatorDead((*liveness).out);
                // TODO(leszeks): Ideally the accumulator wouldn't be considered live at
                // the start of the handler, but looking up if the current bytecode is
                // the start of a handler is not free, so we should only do it if we
                // decide it's necessary.
            }
        }
    }
}

pub unsafe fn UpdateOutLiveness_0(
    bytecode: Bytecode,
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    match bytecode {
        bytecode::kWide => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kExtraWide => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDebugBreakWide => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<2>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDebugBreakExtraWide => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<3>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDebugBreak0 => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<4>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDebugBreak1 => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<5>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDebugBreak2 => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<6>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDebugBreak3 => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<7>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDebugBreak4 => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<8>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDebugBreak5 => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<9>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDebugBreak6 => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<10>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdar => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<11>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaZero => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<12>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaSmi => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<13>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaUndefined => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<14>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaNull => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<15>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaTheHole => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<16>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaTdzHole => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<17>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaTrue => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<18>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaFalse => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<19>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaConstant => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<20>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaContextSlotNoCell => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<21>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaContextSlot => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<22>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaImmutableContextSlot => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<23>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaCurrentContextSlotNoCell => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<24>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaCurrentContextSlot => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<25>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaImmutableCurrentContextSlot => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<26>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<27>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kMov => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<28>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kPushContext => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<29>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kPopContext => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<30>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kTestReferenceEqual => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<31>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kTestUndetectable => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<32>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kTestNull => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<33>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kTestUndefined => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<34>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kTestTypeOf => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<35>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaGlobal => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<36>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaGlobalInsideTypeof => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<37>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStaGlobal => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<38>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStaContextSlotNoCell => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<39>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStaCurrentContextSlotNoCell => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<40>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStaContextSlot => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<41>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStaCurrentContextSlot => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<42>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaLookupSlot => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<43>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaLookupContextSlotNoCell => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<44>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaLookupContextSlot => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<45>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaLookupGlobalSlot => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<46>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaLookupSlotInsideTypeof => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<47>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaLookupContextSlotNoCellInsideTypeof => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<48>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaLookupContextSlotInsideTypeof => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<49>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaLookupGlobalSlotInsideTypeof => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<50>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStaLookupSlot => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<51>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kGetNamedProperty => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<52>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kGetNamedPropertyFromSuper => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<53>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kGetKeyedProperty => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<54>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kGetEnumeratedKeyedProperty => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<55>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kGetPrivateField => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<56>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaModuleVariable => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<57>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStaModuleVariable => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<58>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kSetNamedProperty => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<59>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDefineNamedOwnProperty => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<60>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDefineNamedOwnPropertyInLiteral => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<61>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kSetKeyedProperty => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<62>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDefineKeyedOwnProperty => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<63>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStaInArrayLiteral => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<64>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDefineKeyedOwnPropertyInLiteral => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<65>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kSetPrototypeProperties => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<66>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kSetPrivateField => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<67>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kAdd => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<68>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kSub => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<69>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kMul => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<70>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDiv => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<71>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kMod => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<72>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kExp => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<73>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kBitwiseOr => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<74>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kBitwiseXor => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<75>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kBitwiseAnd => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<76>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kShiftLeft => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<77>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kShiftRight => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<78>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kShiftRightLogical => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<79>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kAdd_StringConstant_Internalize => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<80>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kAddSmi => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<81>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kSubSmi => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<82>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kMulSmi => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<83>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDivSmi => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<84>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kModSmi => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<85>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kExpSmi => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<86>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kBitwiseOrSmi => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<87>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kBitwiseXorSmi => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<88>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kBitwiseAndSmi => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<89>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kShiftLeftSmi => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<90>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kShiftRightSmi => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<91>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kShiftRightLogicalSmi => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<92>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kInc => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<93>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDec => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<94>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kNegate => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<95>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kBitwiseNot => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<96>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kToBooleanLogicalNot => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<97>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLogicalNot => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<98>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kTypeOf => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<99>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDeletePropertyStrict => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<100>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDeletePropertySloppy => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<101>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kGetSuperConstructor => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<102>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kFindNonDefaultConstructorOrConstruct => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<103>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallAnyReceiver => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<104>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallProperty => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<105>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallProperty0 => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<106>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallProperty1 => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<107>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallProperty2 => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<108>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallUndefinedReceiver => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<109>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallUndefinedReceiver0 => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<110>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallUndefinedReceiver1 => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<111>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallUndefinedReceiver2 => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<112>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallWithSpread => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<113>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallRuntime => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<114>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallRuntimeForPair => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<115>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallJSRuntime => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<116>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kInvokeIntrinsic => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<117>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kConstruct => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<118>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kConstructWithSpread => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<119>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kConstructForwardAllArgs => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<120>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kTestEqual => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<121>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kTestEqualStrict => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<122>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kTestLessThan => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<123>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kTestGreaterThan => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<124>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kTestLessThanOrEqual => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<125>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kTestGreaterThanOrEqual => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<126>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kTestInstanceOf => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<127>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kTestIn => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<128>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kToName => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<129>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kToNumber => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<130>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kToNumeric => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<131>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kToObject => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<132>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kToString => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<133>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kToBoolean => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<134>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCreateRegExpLiteral => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<135>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCreateArrayLiteral => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<136>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCreateArrayFromIterable => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<137>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCreateEmptyArrayLiteral => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<138>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCreateObjectLiteral => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<139>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCreateEmptyObjectLiteral => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<140>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCloneObject => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<141>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kGetTemplateObject => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<142>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCreateClosure => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<143>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCreateBlockContext => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<144>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCreateCatchContext => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<145>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCreateFunctionContext => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<146>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCreateFunctionContextWithCells => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<147>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCreateEvalContext => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<148>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCreateWithContext => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<149>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCreateMappedArguments => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<150>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCreateUnmappedArguments => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<151>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCreateRestParameter => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<152>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpLoop => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<153>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJump => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<154>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpConstant => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<155>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfNullConstant => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<156>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfNotNullConstant => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<157>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfUndefinedConstant => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<158>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfNotUndefinedConstant => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<159>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfUndefinedOrNullConstant => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<160>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfTrueConstant => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<161>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfFalseConstant => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<162>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfJSReceiverConstant => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<163>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfForInDoneConstant => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<164>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfToBooleanTrueConstant => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<165>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfToBooleanFalseConstant => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<166>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfToBooleanTrue => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<167>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfToBooleanFalse => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<168>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfTrue => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<169>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfFalse => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<170>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfNull => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<171>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfNotNull => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<172>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfUndefined => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<173>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfNotUndefined => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<174>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfUndefinedOrNull => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<175>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfJSReceiver => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<176>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfForInDone => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<177>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kSwitchOnSmiNoFeedback => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<178>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kForInEnumerate => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<179>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kForInPrepare => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<180>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kForInNext => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<181>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kForInStep => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<182>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kForOfNext => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<183>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kSetPendingMessage => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<184>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kThrow => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<185>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kReThrow => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<186>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kReturn => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<187>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kThrowReferenceErrorIfTdzHole => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<188>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kThrowSuperNotCalledIfTdzHole => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<189>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kThrowSuperAlreadyCalledIfNotTdzHole => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<190>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kThrowIfNotSuperConstructor => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<191>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kSwitchOnGeneratorState => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<192>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kSuspendGenerator => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<193>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kResumeGenerator => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<194>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kGetIterator => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<195>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kArrayDestructure => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<196>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDebugger => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<197>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kIncBlockCounter => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<198>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kAbort => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<199>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar15 => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<200>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar14 => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<201>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar13 => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<202>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar12 => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<203>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar11 => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<204>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar10 => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<205>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar9 => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<206>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar8 => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<207>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar7 => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<208>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar6 => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<209>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar5 => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<210>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar4 => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<211>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar3 => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<212>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar2 => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<213>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar1 => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<214>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar0 => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<215>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kIllegal => {
            local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<216>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        _ => {}
    }
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__1d8b5<const BYTECODE: u8>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<BYTECODE>(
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
    BytecodeLivenessState::CopyFrom((*liveness).in_, (*liveness).out);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__30863<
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
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<BYTECODE>(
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
    BytecodeLivenessState::CopyFrom((*liveness).in_, (*liveness).out);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_d7105::<T>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157<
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
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<BYTECODE>(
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
    BytecodeLivenessState::CopyFrom((*liveness).in_, (*liveness).out);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_bb733::<T>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn UpdateLiveness_0_196_5_19_13(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<196>(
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
    BytecodeLivenessState::CopyFrom((*liveness).in_, (*liveness).out);
    UpdateInLiveness_196_5_19_13((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__ac743<const BYTECODE: u8>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<BYTECODE>(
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
    BytecodeLivenessState::CopyFrom((*liveness).in_, (*liveness).out);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_06621((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__087c1<const BYTECODE: u8>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<BYTECODE>(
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
    BytecodeLivenessState::CopyFrom((*liveness).in_, (*liveness).out);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_0f7b3((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__b8071<
    const BYTECODE: u8,
    T: Copy,
    const N: i32,
>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<BYTECODE>(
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
    BytecodeLivenessState::CopyFrom((*liveness).in_, (*liveness).out);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_d42f5::<T, N>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__10a7d<const BYTECODE: u8>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<BYTECODE>(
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
    BytecodeLivenessState::CopyFrom((*liveness).in_, (*liveness).out);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_d0727((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn UpdateLiveness_0_108_2_15_15_15_15_9(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<108>(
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
    BytecodeLivenessState::CopyFrom((*liveness).in_, (*liveness).out);
    UpdateInLiveness_108_2_15_15_15_15_9((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn UpdateLiveness_0_115_4_4_16_13_20(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<115>(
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
    BytecodeLivenessState::CopyFrom((*liveness).in_, (*liveness).out);
    UpdateInLiveness_115_4_4_16_13_20((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__cb215<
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
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<BYTECODE>(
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
    BytecodeLivenessState::CopyFrom((*liveness).in_, (*liveness).out);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_f1893::<T>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__5d59f<const BYTECODE: u8>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<BYTECODE>(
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
    BytecodeLivenessState::CopyFrom((*liveness).in_, (*liveness).out);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_501a3((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31<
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
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<BYTECODE>(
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
    BytecodeLivenessState::CopyFrom((*liveness).in_, (*liveness).out);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_be027::<T>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__390c1<
    const BYTECODE: u8,
    T: Copy,
    const N: i32,
    const M: i32,
>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<BYTECODE>(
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
    BytecodeLivenessState::CopyFrom((*liveness).in_, (*liveness).out);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_43a2d::<T, N, M>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__80989<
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
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<BYTECODE>(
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
    BytecodeLivenessState::CopyFrom((*liveness).in_, (*liveness).out);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_134df::<T, N, M, K>(
        (*liveness).in_,
        iterator,
    );
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn UpdateLiveness_0_8_3_15_15_15_15(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<8>(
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
    BytecodeLivenessState::CopyFrom((*liveness).in_, (*liveness).out);
    UpdateInLiveness_8_3_15_15_15_15((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__48d81<
    const BYTECODE: u8,
    T: Copy,
    const N: i32,
>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<BYTECODE>(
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
    BytecodeLivenessState::CopyFrom((*liveness).in_, (*liveness).out);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_3ca07::<T, N>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__ae921<const BYTECODE: u8>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<BYTECODE>(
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
    BytecodeLivenessState::CopyFrom((*liveness).in_, (*liveness).out);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_63b17((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn UpdateLiveness_0_103_0_15_15_20(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<103>(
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
    BytecodeLivenessState::CopyFrom((*liveness).in_, (*liveness).out);
    UpdateInLiveness_103_0_15_15_20((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn UpdateLiveness_0_181_2_15_15_17_9(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<181>(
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
    BytecodeLivenessState::CopyFrom((*liveness).in_, (*liveness).out);
    UpdateInLiveness_181_2_15_15_17_9((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn UpdateLiveness_0_180_5_21_9(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<180>(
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
    BytecodeLivenessState::CopyFrom((*liveness).in_, (*liveness).out);
    UpdateInLiveness_180_5_21_9((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__64f2f<
    const BYTECODE: u8,
    T: Copy,
    const N: i32,
>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<BYTECODE>(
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
    BytecodeLivenessState::CopyFrom((*liveness).in_, (*liveness).out);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_e793d::<T, N>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__c3261<const BYTECODE: u8>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<BYTECODE>(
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
    BytecodeLivenessState::CopyFrom((*liveness).in_, (*liveness).out);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_3a623((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d<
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
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<BYTECODE>(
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
    BytecodeLivenessState::CopyFrom((*liveness).in_, (*liveness).out);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_854bd::<T>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__aaae3<const BYTECODE: u8>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<BYTECODE>(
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
    BytecodeLivenessState::CopyFrom((*liveness).in_, (*liveness).out);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_bb05f((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__025b5<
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
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<BYTECODE>(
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
    BytecodeLivenessState::CopyFrom((*liveness).in_, (*liveness).out);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_49bcf::<T>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn UpdateLiveness_0_194_2_15_19_13(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<194>(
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
    BytecodeLivenessState::CopyFrom((*liveness).in_, (*liveness).out);
    UpdateInLiveness_194_2_15_19_13((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9b711<const BYTECODE: u8>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<BYTECODE>(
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
    BytecodeLivenessState::CopyFrom((*liveness).in_, (*liveness).out);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_83cb5::<BYTECODE>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn UpdateLiveness_0_193_1_15_16_13_12(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8651f::<193>(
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
    BytecodeLivenessState::CopyFrom((*liveness).in_, (*liveness).out);
    UpdateInLiveness_193_1_15_16_13_12((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__eebf7<const BYTECODE: u8>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__03917::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    (*liveness).in_ = Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, (*liveness).out, zone);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8d725<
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
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__03917::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    (*liveness).in_ = Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, (*liveness).out, zone);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_d7105::<T>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49<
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
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__03917::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    (*liveness).in_ = Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, (*liveness).out, zone);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_bb733::<T>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn UpdateLiveness_1_196_5_19_13(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__03917::<196>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    (*liveness).in_ = Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, (*liveness).out, zone);
    UpdateInLiveness_196_5_19_13((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__1ae89<const BYTECODE: u8>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__03917::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    (*liveness).in_ = Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, (*liveness).out, zone);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_06621((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__04767<const BYTECODE: u8>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__03917::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    (*liveness).in_ = Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, (*liveness).out, zone);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_0f7b3((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__76555<
    const BYTECODE: u8,
    T: Copy,
    const N: i32,
>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__03917::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    (*liveness).in_ = Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, (*liveness).out, zone);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_d42f5::<T, N>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fbe59<const BYTECODE: u8>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__03917::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    (*liveness).in_ = Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, (*liveness).out, zone);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_d0727((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn UpdateLiveness_1_108_2_15_15_15_15_9(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__03917::<108>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    (*liveness).in_ = Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, (*liveness).out, zone);
    UpdateInLiveness_108_2_15_15_15_15_9((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn UpdateLiveness_1_115_4_4_16_13_20(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__03917::<115>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    (*liveness).in_ = Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, (*liveness).out, zone);
    UpdateInLiveness_115_4_4_16_13_20((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4a2b<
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
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__03917::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    (*liveness).in_ = Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, (*liveness).out, zone);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_f1893::<T>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__5e0d9<const BYTECODE: u8>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__03917::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    (*liveness).in_ = Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, (*liveness).out, zone);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_501a3((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf<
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
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__03917::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    (*liveness).in_ = Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, (*liveness).out, zone);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_be027::<T>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__05415<
    const BYTECODE: u8,
    T: Copy,
    const N: i32,
    const M: i32,
>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__03917::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    (*liveness).in_ = Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, (*liveness).out, zone);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_43a2d::<T, N, M>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7f4f1<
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
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__03917::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    (*liveness).in_ = Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, (*liveness).out, zone);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_134df::<T, N, M, K>(
        (*liveness).in_,
        iterator,
    );
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn UpdateLiveness_1_8_3_15_15_15_15(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__03917::<8>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    (*liveness).in_ = Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, (*liveness).out, zone);
    UpdateInLiveness_8_3_15_15_15_15((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__41833<
    const BYTECODE: u8,
    T: Copy,
    const N: i32,
>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__03917::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    (*liveness).in_ = Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, (*liveness).out, zone);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_3ca07::<T, N>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8e35d<const BYTECODE: u8>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__03917::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    (*liveness).in_ = Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, (*liveness).out, zone);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_63b17((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn UpdateLiveness_1_103_0_15_15_20(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__03917::<103>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    (*liveness).in_ = Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, (*liveness).out, zone);
    UpdateInLiveness_103_0_15_15_20((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn UpdateLiveness_1_181_2_15_15_17_9(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__03917::<181>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    (*liveness).in_ = Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, (*liveness).out, zone);
    UpdateInLiveness_181_2_15_15_17_9((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn UpdateLiveness_1_180_5_21_9(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__03917::<180>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    (*liveness).in_ = Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, (*liveness).out, zone);
    UpdateInLiveness_180_5_21_9((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__31fb1<
    const BYTECODE: u8,
    T: Copy,
    const N: i32,
>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__03917::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    (*liveness).in_ = Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, (*liveness).out, zone);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_e793d::<T, N>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__0d843<const BYTECODE: u8>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__03917::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    (*liveness).in_ = Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, (*liveness).out, zone);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_3a623((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105<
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
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__03917::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    (*liveness).in_ = Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, (*liveness).out, zone);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_854bd::<T>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__62359<const BYTECODE: u8>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__03917::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    (*liveness).in_ = Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, (*liveness).out, zone);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_bb05f((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f3e71<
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
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__03917::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    (*liveness).in_ = Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, (*liveness).out, zone);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_49bcf::<T>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn UpdateLiveness_1_194_2_15_19_13(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__03917::<194>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    (*liveness).in_ = Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, (*liveness).out, zone);
    UpdateInLiveness_194_2_15_19_13((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__d4ec9<const BYTECODE: u8>(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__03917::<BYTECODE>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    (*liveness).in_ = Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, (*liveness).out, zone);
    local_UpdateInLiveness_BytecodeLivenessState_ptr_BytecodeArrayIterator_83cb5::<BYTECODE>((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn UpdateLiveness_1_193_1_15_16_13_12(
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    local_UpdateOutLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__03917::<193>(
        liveness,
        *next_bytecode_in_liveness,
        iterator,
        bytecode_array,
        liveness_map,
        zone,
    );
    // On the first update, allocate the in-liveness as a copy of the
    // out-liveness.
    (*liveness).in_ = Zone::New_BytecodeLivenessState_BytecodeLivenessState_ref(zone, (*liveness).out, zone);
    UpdateInLiveness_193_1_15_16_13_12((*liveness).in_, iterator);
    *next_bytecode_in_liveness = (*liveness).in_;
}

pub unsafe fn UpdateLiveness_0(
    bytecode: Bytecode,
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    match bytecode {
        bytecode::kWide => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__1d8b5::<0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kExtraWide => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__1d8b5::<1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDebugBreakWide => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<
                2,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kDebugBreakExtraWide => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<
                3,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kDebugBreak0 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<
                4,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kDebugBreak1 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__30863::<5, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDebugBreak2 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__390c1::<
                6,
                __Cr_integer_sequence_9525d<usize>,
                0,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kDebugBreak3 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__80989::<
                7,
                __Cr_integer_sequence_b668b<usize>,
                0,
                1,
                2,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kDebugBreak4 => {
            UpdateLiveness_0_8_3_15_15_15_15(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDebugBreak5 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__390c1::<
                9,
                __Cr_integer_sequence_b668b<usize>,
                1,
                2,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kDebugBreak6 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__80989::<
                10,
                __Cr_integer_sequence_6d1a1<usize>,
                1,
                2,
                3,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdar => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__cb215::<11, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaZero => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<
                12,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaSmi => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<13, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaUndefined => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<
                14,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaNull => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<
                15,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaTheHole => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<
                16,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaTdzHole => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<
                17,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaTrue => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<
                18,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaFalse => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<
                19,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaConstant => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<20, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaContextSlotNoCell => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__cb215::<
                21,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaContextSlot => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__cb215::<
                22,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaImmutableContextSlot => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__cb215::<
                23,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaCurrentContextSlotNoCell => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<24, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaCurrentContextSlot => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<25, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaImmutableCurrentContextSlot => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<26, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__c3261::<27>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kMov => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__64f2f::<
                28,
                __Cr_integer_sequence_9525d<usize>,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kPushContext => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__c3261::<29>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kPopContext => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__025b5::<30, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kTestReferenceEqual => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__30863::<31, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kTestUndetectable => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<
                32,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kTestNull => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<
                33,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kTestUndefined => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<
                34,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kTestTypeOf => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<35, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaGlobal => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<
                36,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaGlobalInsideTypeof => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<
                37,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kStaGlobal => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<
                38,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kStaContextSlotNoCell => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__ae921::<39>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStaCurrentContextSlotNoCell => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<40, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStaContextSlot => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__ae921::<41>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStaCurrentContextSlot => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<42, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaLookupSlot => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<43, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaLookupContextSlotNoCell => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<
                44,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaLookupContextSlot => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<
                45,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaLookupGlobalSlot => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<
                46,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaLookupSlotInsideTypeof => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<47, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaLookupContextSlotNoCellInsideTypeof => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<
                48,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaLookupContextSlotInsideTypeof => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<
                49,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaLookupGlobalSlotInsideTypeof => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<
                50,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kStaLookupSlot => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<
                51,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kGetNamedProperty => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__cb215::<
                52,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kGetNamedPropertyFromSuper => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__30863::<
                53,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kGetKeyedProperty => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__30863::<
                54,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kGetEnumeratedKeyedProperty => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__80989::<
                55,
                __Cr_integer_sequence_6d1a1<usize>,
                0,
                1,
                2,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kGetPrivateField => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__b8071::<
                56,
                __Cr_integer_sequence_092f5<usize>,
                3,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaModuleVariable => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<
                57,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kStaModuleVariable => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<
                58,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kSetNamedProperty => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__ae921::<59>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDefineNamedOwnProperty => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__ae921::<60>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDefineNamedOwnPropertyInLiteral => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__ae921::<61>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kSetKeyedProperty => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__48d81::<
                62,
                __Cr_integer_sequence_b668b<usize>,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kDefineKeyedOwnProperty => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__48d81::<
                63,
                __Cr_integer_sequence_6d1a1<usize>,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kStaInArrayLiteral => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__48d81::<
                64,
                __Cr_integer_sequence_b668b<usize>,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kDefineKeyedOwnPropertyInLiteral => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__48d81::<
                65,
                __Cr_integer_sequence_6d1a1<usize>,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kSetPrototypeProperties => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<
                66,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kSetPrivateField => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__48d81::<
                67,
                __Cr_integer_sequence_092f5<usize>,
                3,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kAdd => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__30863::<
                68,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kSub => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__30863::<
                69,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kMul => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__30863::<
                70,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kDiv => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__30863::<
                71,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kMod => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__30863::<
                72,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kExp => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__30863::<
                73,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kBitwiseOr => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__30863::<
                74,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kBitwiseXor => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__30863::<
                75,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kBitwiseAnd => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__30863::<
                76,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kShiftLeft => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__30863::<
                77,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kShiftRight => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__30863::<
                78,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kShiftRightLogical => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__30863::<
                79,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kAdd_StringConstant_Internalize => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__30863::<
                80,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kAddSmi => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<
                81,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kSubSmi => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<
                82,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kMulSmi => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<
                83,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kDivSmi => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<
                84,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kModSmi => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<
                85,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kExpSmi => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<
                86,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kBitwiseOrSmi => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<
                87,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kBitwiseXorSmi => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<
                88,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kBitwiseAndSmi => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<
                89,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kShiftLeftSmi => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<
                90,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kShiftRightSmi => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<
                91,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kShiftRightLogicalSmi => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<
                92,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kInc => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<93, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDec => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<94, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kNegate => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<95, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kBitwiseNot => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<96, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kToBooleanLogicalNot => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<
                97,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLogicalNot => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<
                98,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kTypeOf => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<99, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDeletePropertyStrict => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__30863::<100, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDeletePropertySloppy => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__30863::<101, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kGetSuperConstructor => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__c3261::<102>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kFindNonDefaultConstructorOrConstruct => {
            UpdateLiveness_0_103_0_15_15_20(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallAnyReceiver => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__ac743::<104>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallProperty => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__ac743::<105>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallProperty0 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__b8071::<
                106,
                __Cr_integer_sequence_b668b<usize>,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCallProperty1 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__10a7d::<107>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallProperty2 => {
            UpdateLiveness_0_108_2_15_15_15_15_9(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallUndefinedReceiver => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__ac743::<109>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallUndefinedReceiver0 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__cb215::<
                110,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCallUndefinedReceiver1 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__b8071::<
                111,
                __Cr_integer_sequence_b668b<usize>,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCallUndefinedReceiver2 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__10a7d::<112>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallWithSpread => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__ac743::<113>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallRuntime => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__087c1::<114>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallRuntimeForPair => {
            UpdateLiveness_0_115_4_4_16_13_20(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallJSRuntime => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__087c1::<116>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kInvokeIntrinsic => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__087c1::<117>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kConstruct => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__5d59f::<118>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kConstructWithSpread => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__5d59f::<119>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kConstructForwardAllArgs => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__30863::<
                120,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kTestEqual => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__30863::<
                121,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kTestEqualStrict => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__30863::<
                122,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kTestLessThan => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__30863::<
                123,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kTestGreaterThan => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__30863::<
                124,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kTestLessThanOrEqual => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__30863::<
                125,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kTestGreaterThanOrEqual => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__30863::<
                126,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kTestInstanceOf => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__30863::<
                127,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kTestIn => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__30863::<
                128,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kToName => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<
                129,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kToNumber => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<130, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kToNumeric => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<131, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kToObject => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__c3261::<132>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kToString => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<
                133,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kToBoolean => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<
                134,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCreateRegExpLiteral => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<
                135,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCreateArrayLiteral => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<
                136,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCreateArrayFromIterable => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<
                137,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCreateEmptyArrayLiteral => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<138, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCreateObjectLiteral => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<
                139,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCreateEmptyObjectLiteral => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<
                140,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCloneObject => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__cb215::<
                141,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kGetTemplateObject => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<
                142,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCreateClosure => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<
                143,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCreateBlockContext => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<144, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCreateCatchContext => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__cb215::<
                145,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCreateFunctionContext => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<
                146,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCreateFunctionContextWithCells => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<
                147,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCreateEvalContext => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<
                148,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCreateWithContext => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__cb215::<
                149,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCreateMappedArguments => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<
                150,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCreateUnmappedArguments => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<
                151,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCreateRestParameter => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f7b31::<
                152,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kJumpLoop => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__1d8b5::<153>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJump => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__1d8b5::<154>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpConstant => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__1d8b5::<155>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfNullConstant => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<156, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfNotNullConstant => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<157, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfUndefinedConstant => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<158, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfNotUndefinedConstant => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<159, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfUndefinedOrNullConstant => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<160, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfTrueConstant => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<161, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfFalseConstant => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<162, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfJSReceiverConstant => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<163, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfForInDoneConstant => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__aaae3::<164>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfToBooleanTrueConstant => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<165, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfToBooleanFalseConstant => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<166, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfToBooleanTrue => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<167, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfToBooleanFalse => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<168, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfTrue => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<169, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfFalse => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<170, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfNull => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<171, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfNotNull => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<172, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfUndefined => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<173, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfNotUndefined => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<174, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfUndefinedOrNull => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<175, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfJSReceiver => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<176, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfForInDone => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__aaae3::<177>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kSwitchOnSmiNoFeedback => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<
                178,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kForInEnumerate => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__cb215::<179, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kForInPrepare => {
            UpdateLiveness_0_180_5_21_9(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kForInNext => {
            UpdateLiveness_0_181_2_15_15_17_9(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kForInStep => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__64f2f::<
                182,
                integer_sequence_usize_0,
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kForOfNext => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__b8071::<
                183,
                __Cr_integer_sequence_b668b<usize>,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kSetPendingMessage => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fd157::<
                184,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kThrow => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<
                185,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kReThrow => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<
                186,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kReturn => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<
                187,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kThrowReferenceErrorIfTdzHole => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<188, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kThrowSuperNotCalledIfTdzHole => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<
                189,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kThrowSuperAlreadyCalledIfNotTdzHole => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7547d::<
                190,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kThrowIfNotSuperConstructor => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__025b5::<191, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kSwitchOnGeneratorState => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__025b5::<
                192,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kSuspendGenerator => {
            UpdateLiveness_0_193_1_15_16_13_12(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kResumeGenerator => {
            UpdateLiveness_0_194_2_15_19_13(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kGetIterator => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__cb215::<
                195,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kArrayDestructure => {
            UpdateLiveness_0_196_5_19_13(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDebugger => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__1d8b5::<197>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kIncBlockCounter => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__1d8b5::<198>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kAbort => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__1d8b5::<199>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar15 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9b711::<200>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar14 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9b711::<201>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar13 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9b711::<202>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar12 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9b711::<203>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar11 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9b711::<204>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar10 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9b711::<205>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar9 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9b711::<206>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar8 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9b711::<207>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar7 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9b711::<208>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar6 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9b711::<209>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar5 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9b711::<210>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar4 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9b711::<211>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar3 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9b711::<212>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar2 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9b711::<213>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar1 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9b711::<214>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar0 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9b711::<215>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kIllegal => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__1d8b5::<216>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        _ => {}
    }
}

pub unsafe fn UpdateLiveness_1(
    bytecode: Bytecode,
    liveness: *mut BytecodeLiveness,
    next_bytecode_in_liveness: *mut *mut BytecodeLivenessState,
    iterator: *const BytecodeArrayIterator,
    bytecode_array: DirectHandle<BytecodeArray>,
    liveness_map: *const BytecodeLivenessMap,
    zone: *mut Zone,
) {
    match bytecode {
        bytecode::kWide => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__eebf7::<0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kExtraWide => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__eebf7::<1>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDebugBreakWide => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<
                2,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kDebugBreakExtraWide => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<
                3,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kDebugBreak0 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<
                4,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kDebugBreak1 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8d725::<5, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDebugBreak2 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__05415::<
                6,
                __Cr_integer_sequence_9525d<usize>,
                0,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kDebugBreak3 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7f4f1::<
                7,
                __Cr_integer_sequence_b668b<usize>,
                0,
                1,
                2,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kDebugBreak4 => {
            UpdateLiveness_1_8_3_15_15_15_15(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDebugBreak5 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__05415::<
                9,
                __Cr_integer_sequence_b668b<usize>,
                1,
                2,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kDebugBreak6 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7f4f1::<
                10,
                __Cr_integer_sequence_6d1a1<usize>,
                1,
                2,
                3,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdar => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4a2b::<11, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaZero => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<
                12,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaSmi => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<13, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaUndefined => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<
                14,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaNull => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<
                15,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaTheHole => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<
                16,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaTdzHole => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<
                17,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaTrue => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<
                18,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaFalse => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<
                19,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaConstant => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<20, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaContextSlotNoCell => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4a2b::<
                21,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaContextSlot => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4a2b::<
                22,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaImmutableContextSlot => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4a2b::<
                23,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaCurrentContextSlotNoCell => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<24, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaCurrentContextSlot => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<25, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaImmutableCurrentContextSlot => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<26, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__0d843::<27>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kMov => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__31fb1::<
                28,
                __Cr_integer_sequence_9525d<usize>,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kPushContext => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__0d843::<29>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kPopContext => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f3e71::<30, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kTestReferenceEqual => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8d725::<31, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kTestUndetectable => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<
                32,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kTestNull => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<
                33,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kTestUndefined => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<
                34,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kTestTypeOf => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<35, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaGlobal => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<
                36,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaGlobalInsideTypeof => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<
                37,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kStaGlobal => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<
                38,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kStaContextSlotNoCell => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8e35d::<39>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStaCurrentContextSlotNoCell => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<40, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStaContextSlot => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8e35d::<41>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStaCurrentContextSlot => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<42, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaLookupSlot => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<43, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaLookupContextSlotNoCell => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<
                44,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaLookupContextSlot => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<
                45,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaLookupGlobalSlot => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<
                46,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaLookupSlotInsideTypeof => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<47, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kLdaLookupContextSlotNoCellInsideTypeof => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<
                48,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaLookupContextSlotInsideTypeof => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<
                49,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaLookupGlobalSlotInsideTypeof => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<
                50,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kStaLookupSlot => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<
                51,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kGetNamedProperty => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4a2b::<
                52,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kGetNamedPropertyFromSuper => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8d725::<
                53,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kGetKeyedProperty => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8d725::<
                54,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kGetEnumeratedKeyedProperty => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__7f4f1::<
                55,
                __Cr_integer_sequence_6d1a1<usize>,
                0,
                1,
                2,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kGetPrivateField => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__76555::<
                56,
                __Cr_integer_sequence_092f5<usize>,
                3,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLdaModuleVariable => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<
                57,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kStaModuleVariable => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<
                58,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kSetNamedProperty => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8e35d::<59>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDefineNamedOwnProperty => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8e35d::<60>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDefineNamedOwnPropertyInLiteral => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8e35d::<61>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kSetKeyedProperty => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__41833::<
                62,
                __Cr_integer_sequence_b668b<usize>,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kDefineKeyedOwnProperty => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__41833::<
                63,
                __Cr_integer_sequence_6d1a1<usize>,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kStaInArrayLiteral => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__41833::<
                64,
                __Cr_integer_sequence_b668b<usize>,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kDefineKeyedOwnPropertyInLiteral => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__41833::<
                65,
                __Cr_integer_sequence_6d1a1<usize>,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kSetPrototypeProperties => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<
                66,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kSetPrivateField => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__41833::<
                67,
                __Cr_integer_sequence_092f5<usize>,
                3,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kAdd => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8d725::<
                68,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kSub => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8d725::<
                69,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kMul => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8d725::<
                70,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kDiv => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8d725::<
                71,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kMod => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8d725::<
                72,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kExp => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8d725::<
                73,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kBitwiseOr => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8d725::<
                74,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kBitwiseXor => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8d725::<
                75,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kBitwiseAnd => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8d725::<
                76,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kShiftLeft => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8d725::<
                77,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kShiftRight => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8d725::<
                78,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kShiftRightLogical => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8d725::<
                79,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kAdd_StringConstant_Internalize => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8d725::<
                80,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kAddSmi => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<
                81,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kSubSmi => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<
                82,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kMulSmi => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<
                83,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kDivSmi => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<
                84,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kModSmi => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<
                85,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kExpSmi => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<
                86,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kBitwiseOrSmi => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<
                87,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kBitwiseXorSmi => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<
                88,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kBitwiseAndSmi => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<
                89,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kShiftLeftSmi => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<
                90,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kShiftRightSmi => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<
                91,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kShiftRightLogicalSmi => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<
                92,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kInc => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<93, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDec => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<94, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kNegate => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<95, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kBitwiseNot => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<96, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kToBooleanLogicalNot => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<
                97,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kLogicalNot => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<
                98,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kTypeOf => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<99, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDeletePropertyStrict => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8d725::<100, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDeletePropertySloppy => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8d725::<101, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kGetSuperConstructor => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__0d843::<102>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kFindNonDefaultConstructorOrConstruct => {
            UpdateLiveness_1_103_0_15_15_20(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallAnyReceiver => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__1ae89::<104>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallProperty => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__1ae89::<105>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallProperty0 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__76555::<
                106,
                __Cr_integer_sequence_b668b<usize>,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCallProperty1 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fbe59::<107>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallProperty2 => {
            UpdateLiveness_1_108_2_15_15_15_15_9(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallUndefinedReceiver => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__1ae89::<109>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallUndefinedReceiver0 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4a2b::<
                110,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCallUndefinedReceiver1 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__76555::<
                111,
                __Cr_integer_sequence_b668b<usize>,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCallUndefinedReceiver2 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__fbe59::<112>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallWithSpread => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__1ae89::<113>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallRuntime => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__04767::<114>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallRuntimeForPair => {
            UpdateLiveness_1_115_4_4_16_13_20(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCallJSRuntime => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__04767::<116>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kInvokeIntrinsic => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__04767::<117>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kConstruct => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__5e0d9::<118>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kConstructWithSpread => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__5e0d9::<119>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kConstructForwardAllArgs => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8d725::<
                120,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kTestEqual => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8d725::<
                121,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kTestEqualStrict => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8d725::<
                122,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kTestLessThan => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8d725::<
                123,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kTestGreaterThan => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8d725::<
                124,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kTestLessThanOrEqual => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8d725::<
                125,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kTestGreaterThanOrEqual => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8d725::<
                126,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kTestInstanceOf => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8d725::<
                127,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kTestIn => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__8d725::<
                128,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kToName => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<
                129,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kToNumber => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<130, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kToNumeric => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<131, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kToObject => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__0d843::<132>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kToString => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<
                133,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kToBoolean => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<
                134,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCreateRegExpLiteral => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<
                135,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCreateArrayLiteral => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<
                136,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCreateArrayFromIterable => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<
                137,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCreateEmptyArrayLiteral => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<138, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCreateObjectLiteral => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<
                139,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCreateEmptyObjectLiteral => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<
                140,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCloneObject => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4a2b::<
                141,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kGetTemplateObject => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<
                142,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCreateClosure => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<
                143,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCreateBlockContext => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<144, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kCreateCatchContext => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4a2b::<
                145,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCreateFunctionContext => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<
                146,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCreateFunctionContextWithCells => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<
                147,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCreateEvalContext => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<
                148,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCreateWithContext => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4a2b::<
                149,
                __Cr_integer_sequence_9525d<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCreateMappedArguments => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<
                150,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCreateUnmappedArguments => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<
                151,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kCreateRestParameter => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4fdf::<
                152,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kJumpLoop => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__eebf7::<153>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJump => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__eebf7::<154>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpConstant => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__eebf7::<155>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfNullConstant => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<156, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfNotNullConstant => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<157, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfUndefinedConstant => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<158, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfNotUndefinedConstant => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<159, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfUndefinedOrNullConstant => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<160, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfTrueConstant => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<161, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfFalseConstant => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<162, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfJSReceiverConstant => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<163, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfForInDoneConstant => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__62359::<164>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfToBooleanTrueConstant => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<165, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfToBooleanFalseConstant => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<166, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfToBooleanTrue => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<167, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfToBooleanFalse => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<168, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfTrue => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<169, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfFalse => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<170, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfNull => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<171, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfNotNull => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<172, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfUndefined => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<173, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfNotUndefined => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<174, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfUndefinedOrNull => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<175, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfJSReceiver => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<176, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kJumpIfForInDone => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__62359::<177>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kSwitchOnSmiNoFeedback => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<
                178,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kForInEnumerate => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4a2b::<179, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kForInPrepare => {
            UpdateLiveness_1_180_5_21_9(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kForInNext => {
            UpdateLiveness_1_181_2_15_15_17_9(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kForInStep => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__31fb1::<
                182,
                integer_sequence_usize_0,
                0,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kForOfNext => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__76555::<
                183,
                __Cr_integer_sequence_b668b<usize>,
                1,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kSetPendingMessage => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__9be49::<
                184,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kThrow => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<
                185,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kReThrow => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<
                186,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kReturn => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<
                187,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kThrowReferenceErrorIfTdzHole => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<188, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kThrowSuperNotCalledIfTdzHole => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<
                189,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kThrowSuperAlreadyCalledIfNotTdzHole => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__e2105::<
                190,
                __Cr_integer_sequence_b4991<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kThrowIfNotSuperConstructor => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f3e71::<191, integer_sequence_usize_0>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kSwitchOnGeneratorState => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f3e71::<
                192,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kSuspendGenerator => {
            UpdateLiveness_1_193_1_15_16_13_12(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kResumeGenerator => {
            UpdateLiveness_1_194_2_15_19_13(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kGetIterator => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__f4a2b::<
                195,
                __Cr_integer_sequence_b668b<usize>,
            >(liveness, next_bytecode_in_liveness, iterator, bytecode_array, liveness_map, zone);
        }
        bytecode::kArrayDestructure => {
            UpdateLiveness_1_196_5_19_13(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kDebugger => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__eebf7::<197>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kIncBlockCounter => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__eebf7::<198>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kAbort => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__eebf7::<199>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar15 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__d4ec9::<200>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar14 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__d4ec9::<201>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar13 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__d4ec9::<202>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar12 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__d4ec9::<203>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar11 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__d4ec9::<204>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar10 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__d4ec9::<205>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar9 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__d4ec9::<206>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar8 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__d4ec9::<207>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar7 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__d4ec9::<208>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar6 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__d4ec9::<209>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar5 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__d4ec9::<210>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar4 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__d4ec9::<211>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar3 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__d4ec9::<212>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar2 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__d4ec9::<213>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar1 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__d4ec9::<214>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kStar0 => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__d4ec9::<215>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        bytecode::kIllegal => {
            local_UpdateLiveness_BytecodeLiveness_ref_BytecodeLivenessState_ptr__eebf7::<216>(
                liveness,
                next_bytecode_in_liveness,
                iterator,
                bytecode_array,
                liveness_map,
                zone,
            );
        }
        _ => {}
    }
}

pub unsafe fn UpdateAssignments(
    bytecode: Bytecode,
    assignments: *mut BytecodeLoopAssignments,
    iterator: *const BytecodeArrayIterator,
) {
    let num_operands = Bytecodes::NumberOfOperands(bytecode);
    let operand_types = Bytecodes::GetOperandTypes(bytecode);
    let mut i: i32 = 0;
    while i < num_operands {
        match *operand_types.offset(i as isize) {
            operand_type::kRegInOut | operand_type::kRegOut => {
                BytecodeLoopAssignments::Add(assignments, BytecodeArrayIterator::GetRegisterOperand(iterator, i));
            }
            operand_type::kRegOutList => {
                let r = BytecodeArrayIterator::GetRegisterOperand(iterator, i);
                i = i.wrapping_add(1);
                let reg_count = BytecodeArrayIterator::GetRegisterCountOperand(iterator, i);
                BytecodeLoopAssignments::AddList(assignments, r, reg_count);
            }
            operand_type::kRegOutPair => {
                BytecodeLoopAssignments::AddList(
                    assignments,
                    BytecodeArrayIterator::GetRegisterOperand(iterator, i),
                    2,
                );
            }
            operand_type::kRegOutTriple => {
                BytecodeLoopAssignments::AddList(
                    assignments,
                    BytecodeArrayIterator::GetRegisterOperand(iterator, i),
                    3,
                );
            }
            _ => {}
        }
        i = i.wrapping_add(1);
    }
    if Bytecodes::WritesImplicitRegister(bytecode) {
        BytecodeLoopAssignments::Add(assignments, Register::FromShortStar(bytecode));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysis_BytecodeAnalysisImpl {
    pub res_: *mut BytecodeAnalysis,
    pub zone_: *mut Zone,
    pub bytecode_array_: Handle<BytecodeArray>,
    /// LoopInfos stored in visit order (reverse order of loop ends). Will be
    /// re-sorted after analysis and passed to the BytecodeAnalysis in loop start
    /// order.
    pub loop_infos_: ZoneVector<LoopInfo>,
    pub loop_stack_: ZoneStack<BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry>,
    pub loop_end_index_queue_: ZoneVector<i32>,
    pub iterator_: BytecodeArrayRandomIterator,
}

impl rt::Destroy for BytecodeAnalysis_BytecodeAnalysisImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeAnalysis_BytecodeAnalysisImpl) {
        BytecodeAnalysis_BytecodeAnalysisImpl::dtor(this)
    }
}

impl BytecodeAnalysis_BytecodeAnalysisImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeArrayRandomIterator::dtor(&raw mut (*this).iterator_);
        ZoneStack::<BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry>::dtor::<64, 64>(&raw mut (*this).loop_stack_);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        res: *mut BytecodeAnalysis,
        bytecode_array: Handle<BytecodeArray>,
        zone: *mut Zone,
    ) {
        (*this).res_ = res;
        (*this).zone_ = zone;
        (*this).bytecode_array_ = bytecode_array;
        (*this).loop_infos_ = ZoneVector::<LoopInfo>::new(zone);
        (*this).loop_stack_ = ZoneStack::<BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry>::new(zone);
        (*this).loop_end_index_queue_ = ZoneVector::<i32>::new(zone);
        BytecodeArrayRandomIterator::ctor(&raw mut (*this).iterator_, bytecode_array, zone);
    }

    #[inline]
    pub unsafe fn PushLoop(this: *mut Self, mut loop_header: i32, mut loop_end: i32, mut jump_loop_offset: i32) {
        let mut parent_offset =
            (*stack_LoopStackEntry_3fab::__Cr_top_ce181::<64>(&raw mut (*this).loop_stack_.base)).header_offset;
        map_i32_i32_less_i32_9142::insert_pair_const_i32_i32_ref(
            &raw mut (*(*this).res_).end_to_header_.base,
            &mut pair::<i32, i32>::__Cr_new_T_T_155_a811d(loop_end, loop_header),
        );
        ZoneVector::<LoopInfo>::emplace_back_i32_ref_i32_ref_5585(
            &raw mut (*this).loop_infos_,
            &raw mut parent_offset,
            &raw mut loop_header,
            &raw mut loop_end,
            &raw mut jump_loop_offset,
            &mut BytecodeArray::parameter_count(
                Self::bytecode_array(this).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            &mut BytecodeArray::register_count(
                Self::bytecode_array(this).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            &mut Self::zone(this),
        );
        if (*stack_LoopStackEntry_3fab::__Cr_top_ce181::<64>(&raw mut (*this).loop_stack_.base)).header_offset >= 0 {
            LoopInfo::mark_not_innermost(ZoneVector::<LoopInfo>::op_index(
                &raw mut (*this).loop_infos_,
                (*stack_LoopStackEntry_3fab::__Cr_top_ce181::<64>(&raw mut (*this).loop_stack_.base)).loop_info_index
                    as usize,
            ));
        }
        stack_LoopStackEntry_3fab::__Cr_push_T_fe67f::<64>(
            &raw mut (*this).loop_stack_.base,
            &mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry {
                header_offset: loop_header,
                loop_info_index: ZoneVector::<LoopInfo>::size(&raw const (*this).loop_infos_).wrapping_sub(1) as i32,
            },
        );
    }

    #[inline]
    pub unsafe fn analyze_liveness(this: *const Self) -> bool { (*(*this).res_).analyze_liveness_ }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }

    #[inline]
    pub unsafe fn bytecode_array(this: *const Self) -> DirectHandle<BytecodeArray> {
        DirectHandle::<BytecodeArray>::internal_new_T_674_f08ef((*this).bytecode_array_)
    }

    #[inline]
    pub unsafe fn liveness_map(this: *mut Self) -> *mut BytecodeLivenessMap {
        __Cr_optional_15d95::<BytecodeLivenessMap>::__Cr_op_deref_67575(&raw mut (*(*this).res_).liveness_map_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry {
    pub header_offset: i32,
    pub loop_info_index: i32,
}

impl BytecodeAnalysis_BytecodeAnalysisImpl {
    #[inline]
    pub unsafe fn AnalyzeBCInLoop_193(this: *mut Self, current_offset: i32, current_loop_info: *mut LoopInfo) {
        let suspend_id =
            BytecodeArrayIterator::GetUnsignedImmediateOperand(&raw const (*this).iterator_.base, 3) as i32;
        let resume_offset = current_offset
            .wrapping_add(BytecodeArrayIterator::current_bytecode_size(&raw const (*this).iterator_.base));
        LoopInfo::AddResumeTarget(current_loop_info, &ResumeJumpTarget::Leaf(suspend_id, resume_offset));
    }

    #[inline]
    pub unsafe fn AnalyzeBCInLoop_194(this: *mut Self, current_offset: i32, current_loop_info: *mut LoopInfo) {
        LoopInfo::mark_resumable(current_loop_info);
    }

    pub unsafe fn Analyze(this: *mut Self) {
        (*(*this).res_).bytecode_count_ = BytecodeArrayRandomIterator::size(&raw const (*this).iterator_);
        stack_LoopStackEntry_3fab::__Cr_push_T_fe67f::<64>(
            &raw mut (*this).loop_stack_.base,
            &mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry { header_offset: -1, loop_info_index: -1 },
        );
        let mut next_bytecode_in_liveness: *mut BytecodeLivenessState = std::ptr::null_mut::<BytecodeLivenessState>();
        let osr_loop_end_offset_ = (*(*this).res_).osr_bailout_id_.ToInt();
        if Self::analyze_liveness(this) {
            __Cr_optional_15d95::<BytecodeLivenessMap>::emplace_i32_Zone_ptr_0(
                &raw mut (*(*this).res_).liveness_map_,
                &mut BytecodeArray::length(
                    Self::bytecode_array(this).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
                &mut Self::zone(this),
            );
        }
        BytecodeArrayRandomIterator::GoToEnd(&raw mut (*this).iterator_);
        while BytecodeArrayRandomIterator::IsValid(&raw const (*this).iterator_) {
            let bytecode = BytecodeArrayIterator::current_bytecode(&raw const (*this).iterator_.base);
            let current_offset = BytecodeArrayIterator::current_offset(&raw const (*this).iterator_.base);
            if bytecode == bytecode::kJumpLoop {
                // Every byte up to and including the last byte within the backwards jump
                // instruction is considered part of the loop, set loop end accordingly.
                let loop_end = current_offset
                    .wrapping_add(BytecodeArrayIterator::current_bytecode_size(&raw const (*this).iterator_.base));
                let loop_header = BytecodeArrayIterator::GetJumpTargetOffset(&raw const (*this).iterator_.base);
                Self::PushLoop(this, loop_header, loop_end, current_offset);
                if current_offset == osr_loop_end_offset_ {
                    (*(*this).res_).osr_entry_point_ = loop_header;
                } else if current_offset < osr_loop_end_offset_ {
                    // Assert that we've found the osr_entry_point if we've gone past the
                    // osr_loop_end_offset. Note, we are iterating the bytecode in reverse,
                    // so the less-than in the above condition is correct.
                }
                // Save the index so that we can do another pass later.
                if Self::analyze_liveness(this) {
                    ZoneVector::<i32>::internal_push_back_T_ed28d(
                        &raw mut (*this).loop_end_index_queue_,
                        &mut BytecodeArrayRandomIterator::current_index(&raw const (*this).iterator_),
                    );
                }
            }
            // We have to pop from loop_stack_ if:
            // 1) We entered the body of the loop
            // 2) If we have a JumpLoop that jumps to itself (i.e an empty loop)
            let in_loop = stack_LoopStackEntry_3fab::__Cr_size_const_0de81(&raw const (*this).loop_stack_.base) > 1
                && (bytecode != bytecode::kJumpLoop
                    || BytecodeArrayIterator::GetJumpTargetOffset(&raw const (*this).iterator_.base) == current_offset);
            if in_loop {
                let current_loop = stack_LoopStackEntry_3fab::__Cr_top_ce181::<64>(&raw mut (*this).loop_stack_.base);
                let current_loop_info = ZoneVector::<LoopInfo>::op_index(
                    &raw mut (*this).loop_infos_,
                    (*current_loop).loop_info_index as usize,
                );
                // TODO(leszeks): Ideally, we'd only set values that were assigned in
                // the loop *and* are live when the loop exits. However, this requires
                // tracking the out-liveness of *all* loop exits, which is not
                // information we currently have.
                UpdateAssignments(
                    bytecode,
                    LoopInfo::assignments(current_loop_info),
                    &raw const (*this).iterator_.base,
                );
                match bytecode {
                    bytecode::kWide => {}
                    bytecode::kExtraWide => {}
                    bytecode::kDebugBreakWide => {}
                    bytecode::kDebugBreakExtraWide => {}
                    bytecode::kDebugBreak0 => {}
                    bytecode::kDebugBreak1 => {}
                    bytecode::kDebugBreak2 => {}
                    bytecode::kDebugBreak3 => {}
                    bytecode::kDebugBreak4 => {}
                    bytecode::kDebugBreak5 => {}
                    bytecode::kDebugBreak6 => {}
                    bytecode::kLdar => {}
                    bytecode::kLdaZero => {}
                    bytecode::kLdaSmi => {}
                    bytecode::kLdaUndefined => {}
                    bytecode::kLdaNull => {}
                    bytecode::kLdaTheHole => {}
                    bytecode::kLdaTdzHole => {}
                    bytecode::kLdaTrue => {}
                    bytecode::kLdaFalse => {}
                    bytecode::kLdaConstant => {}
                    bytecode::kLdaContextSlotNoCell => {}
                    bytecode::kLdaContextSlot => {}
                    bytecode::kLdaImmutableContextSlot => {}
                    bytecode::kLdaCurrentContextSlotNoCell => {}
                    bytecode::kLdaCurrentContextSlot => {}
                    bytecode::kLdaImmutableCurrentContextSlot => {}
                    bytecode::kStar => {}
                    bytecode::kMov => {}
                    bytecode::kPushContext => {}
                    bytecode::kPopContext => {}
                    bytecode::kTestReferenceEqual => {}
                    bytecode::kTestUndetectable => {}
                    bytecode::kTestNull => {}
                    bytecode::kTestUndefined => {}
                    bytecode::kTestTypeOf => {}
                    bytecode::kLdaGlobal => {}
                    bytecode::kLdaGlobalInsideTypeof => {}
                    bytecode::kStaGlobal => {}
                    bytecode::kStaContextSlotNoCell => {}
                    bytecode::kStaCurrentContextSlotNoCell => {}
                    bytecode::kStaContextSlot => {}
                    bytecode::kStaCurrentContextSlot => {}
                    bytecode::kLdaLookupSlot => {}
                    bytecode::kLdaLookupContextSlotNoCell => {}
                    bytecode::kLdaLookupContextSlot => {}
                    bytecode::kLdaLookupGlobalSlot => {}
                    bytecode::kLdaLookupSlotInsideTypeof => {}
                    bytecode::kLdaLookupContextSlotNoCellInsideTypeof => {}
                    bytecode::kLdaLookupContextSlotInsideTypeof => {}
                    bytecode::kLdaLookupGlobalSlotInsideTypeof => {}
                    bytecode::kStaLookupSlot => {}
                    bytecode::kGetNamedProperty => {}
                    bytecode::kGetNamedPropertyFromSuper => {}
                    bytecode::kGetKeyedProperty => {}
                    bytecode::kGetEnumeratedKeyedProperty => {}
                    bytecode::kGetPrivateField => {}
                    bytecode::kLdaModuleVariable => {}
                    bytecode::kStaModuleVariable => {}
                    bytecode::kSetNamedProperty => {}
                    bytecode::kDefineNamedOwnProperty => {}
                    bytecode::kDefineNamedOwnPropertyInLiteral => {}
                    bytecode::kSetKeyedProperty => {}
                    bytecode::kDefineKeyedOwnProperty => {}
                    bytecode::kStaInArrayLiteral => {}
                    bytecode::kDefineKeyedOwnPropertyInLiteral => {}
                    bytecode::kSetPrototypeProperties => {}
                    bytecode::kSetPrivateField => {}
                    bytecode::kAdd => {}
                    bytecode::kSub => {}
                    bytecode::kMul => {}
                    bytecode::kDiv => {}
                    bytecode::kMod => {}
                    bytecode::kExp => {}
                    bytecode::kBitwiseOr => {}
                    bytecode::kBitwiseXor => {}
                    bytecode::kBitwiseAnd => {}
                    bytecode::kShiftLeft => {}
                    bytecode::kShiftRight => {}
                    bytecode::kShiftRightLogical => {}
                    bytecode::kAdd_StringConstant_Internalize => {}
                    bytecode::kAddSmi => {}
                    bytecode::kSubSmi => {}
                    bytecode::kMulSmi => {}
                    bytecode::kDivSmi => {}
                    bytecode::kModSmi => {}
                    bytecode::kExpSmi => {}
                    bytecode::kBitwiseOrSmi => {}
                    bytecode::kBitwiseXorSmi => {}
                    bytecode::kBitwiseAndSmi => {}
                    bytecode::kShiftLeftSmi => {}
                    bytecode::kShiftRightSmi => {}
                    bytecode::kShiftRightLogicalSmi => {}
                    bytecode::kInc => {}
                    bytecode::kDec => {}
                    bytecode::kNegate => {}
                    bytecode::kBitwiseNot => {}
                    bytecode::kToBooleanLogicalNot => {}
                    bytecode::kLogicalNot => {}
                    bytecode::kTypeOf => {}
                    bytecode::kDeletePropertyStrict => {}
                    bytecode::kDeletePropertySloppy => {}
                    bytecode::kGetSuperConstructor => {}
                    bytecode::kFindNonDefaultConstructorOrConstruct => {}
                    bytecode::kCallAnyReceiver => {}
                    bytecode::kCallProperty => {}
                    bytecode::kCallProperty0 => {}
                    bytecode::kCallProperty1 => {}
                    bytecode::kCallProperty2 => {}
                    bytecode::kCallUndefinedReceiver => {}
                    bytecode::kCallUndefinedReceiver0 => {}
                    bytecode::kCallUndefinedReceiver1 => {}
                    bytecode::kCallUndefinedReceiver2 => {}
                    bytecode::kCallWithSpread => {}
                    bytecode::kCallRuntime => {}
                    bytecode::kCallRuntimeForPair => {}
                    bytecode::kCallJSRuntime => {}
                    bytecode::kInvokeIntrinsic => {}
                    bytecode::kConstruct => {}
                    bytecode::kConstructWithSpread => {}
                    bytecode::kConstructForwardAllArgs => {}
                    bytecode::kTestEqual => {}
                    bytecode::kTestEqualStrict => {}
                    bytecode::kTestLessThan => {}
                    bytecode::kTestGreaterThan => {}
                    bytecode::kTestLessThanOrEqual => {}
                    bytecode::kTestGreaterThanOrEqual => {}
                    bytecode::kTestInstanceOf => {}
                    bytecode::kTestIn => {}
                    bytecode::kToName => {}
                    bytecode::kToNumber => {}
                    bytecode::kToNumeric => {}
                    bytecode::kToObject => {}
                    bytecode::kToString => {}
                    bytecode::kToBoolean => {}
                    bytecode::kCreateRegExpLiteral => {}
                    bytecode::kCreateArrayLiteral => {}
                    bytecode::kCreateArrayFromIterable => {}
                    bytecode::kCreateEmptyArrayLiteral => {}
                    bytecode::kCreateObjectLiteral => {}
                    bytecode::kCreateEmptyObjectLiteral => {}
                    bytecode::kCloneObject => {}
                    bytecode::kGetTemplateObject => {}
                    bytecode::kCreateClosure => {}
                    bytecode::kCreateBlockContext => {}
                    bytecode::kCreateCatchContext => {}
                    bytecode::kCreateFunctionContext => {}
                    bytecode::kCreateFunctionContextWithCells => {}
                    bytecode::kCreateEvalContext => {}
                    bytecode::kCreateWithContext => {}
                    bytecode::kCreateMappedArguments => {}
                    bytecode::kCreateUnmappedArguments => {}
                    bytecode::kCreateRestParameter => {}
                    bytecode::kJumpLoop => {}
                    bytecode::kJump => {}
                    bytecode::kJumpConstant => {}
                    bytecode::kJumpIfNullConstant => {}
                    bytecode::kJumpIfNotNullConstant => {}
                    bytecode::kJumpIfUndefinedConstant => {}
                    bytecode::kJumpIfNotUndefinedConstant => {}
                    bytecode::kJumpIfUndefinedOrNullConstant => {}
                    bytecode::kJumpIfTrueConstant => {}
                    bytecode::kJumpIfFalseConstant => {}
                    bytecode::kJumpIfJSReceiverConstant => {}
                    bytecode::kJumpIfForInDoneConstant => {}
                    bytecode::kJumpIfToBooleanTrueConstant => {}
                    bytecode::kJumpIfToBooleanFalseConstant => {}
                    bytecode::kJumpIfToBooleanTrue => {}
                    bytecode::kJumpIfToBooleanFalse => {}
                    bytecode::kJumpIfTrue => {}
                    bytecode::kJumpIfFalse => {}
                    bytecode::kJumpIfNull => {}
                    bytecode::kJumpIfNotNull => {}
                    bytecode::kJumpIfUndefined => {}
                    bytecode::kJumpIfNotUndefined => {}
                    bytecode::kJumpIfUndefinedOrNull => {}
                    bytecode::kJumpIfJSReceiver => {}
                    bytecode::kJumpIfForInDone => {}
                    bytecode::kSwitchOnSmiNoFeedback => {}
                    bytecode::kForInEnumerate => {}
                    bytecode::kForInPrepare => {}
                    bytecode::kForInNext => {}
                    bytecode::kForInStep => {}
                    bytecode::kForOfNext => {}
                    bytecode::kSetPendingMessage => {}
                    bytecode::kThrow => {}
                    bytecode::kReThrow => {}
                    bytecode::kReturn => {}
                    bytecode::kThrowReferenceErrorIfTdzHole => {}
                    bytecode::kThrowSuperNotCalledIfTdzHole => {}
                    bytecode::kThrowSuperAlreadyCalledIfNotTdzHole => {}
                    bytecode::kThrowIfNotSuperConstructor => {}
                    bytecode::kSwitchOnGeneratorState => {}
                    bytecode::kSuspendGenerator => {
                        Self::AnalyzeBCInLoop_193(this, current_offset, current_loop_info);
                    }
                    bytecode::kResumeGenerator => {
                        Self::AnalyzeBCInLoop_194(this, current_offset, current_loop_info);
                    }
                    bytecode::kGetIterator => {}
                    bytecode::kArrayDestructure => {}
                    bytecode::kDebugger => {}
                    bytecode::kIncBlockCounter => {}
                    bytecode::kAbort => {}
                    bytecode::kStar15 => {}
                    bytecode::kStar14 => {}
                    bytecode::kStar13 => {}
                    bytecode::kStar12 => {}
                    bytecode::kStar11 => {}
                    bytecode::kStar10 => {}
                    bytecode::kStar9 => {}
                    bytecode::kStar8 => {}
                    bytecode::kStar7 => {}
                    bytecode::kStar6 => {}
                    bytecode::kStar5 => {}
                    bytecode::kStar4 => {}
                    bytecode::kStar3 => {}
                    bytecode::kStar2 => {}
                    bytecode::kStar1 => {}
                    bytecode::kStar0 => {}
                    bytecode::kIllegal => {}
                    _ => {}
                }
                // If we've reached the header of the loop, pop it off the stack.
                if current_offset == (*current_loop).header_offset {
                    stack_LoopStackEntry_3fab::__Cr_pop_ab3a7::<64>(&raw mut (*this).loop_stack_.base);
                    if stack_LoopStackEntry_3fab::__Cr_size_const_0de81(&raw const (*this).loop_stack_.base) > 1 {
                        // If there is still an outer loop, propagate inner loop assignments.
                        let parent_loop_info = ZoneVector::<LoopInfo>::op_index(
                            &raw mut (*this).loop_infos_,
                            (*stack_LoopStackEntry_3fab::__Cr_top_ce181::<64>(&raw mut (*this).loop_stack_.base))
                                .loop_info_index as usize,
                        );
                        if LoopInfo::resumable(current_loop_info) {
                            LoopInfo::mark_resumable(parent_loop_info);
                        }
                        BytecodeLoopAssignments::Union(
                            LoopInfo::assignments(parent_loop_info),
                            LoopInfo::assignments(current_loop_info),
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
                        let range_1 = LoopInfo::resume_jump_targets(current_loop_info);
                        for target in rt::each(
                            ZoneVector::<ResumeJumpTarget>::begin_const(range_1),
                            ZoneVector::<ResumeJumpTarget>::end_const(range_1),
                        ) {
                            LoopInfo::AddResumeTarget(
                                parent_loop_info,
                                &ResumeJumpTarget::AtLoopHeader(current_offset, target),
                            );
                        }
                    } else {
                        // Otherwise, just propagate inner loop suspends to top-level.
                        let range_2 = LoopInfo::resume_jump_targets(current_loop_info);
                        for target in rt::each(
                            ZoneVector::<ResumeJumpTarget>::begin_const(range_2),
                            ZoneVector::<ResumeJumpTarget>::end_const(range_2),
                        ) {
                            ZoneVector::<ResumeJumpTarget>::internal_push_back_T_ed28d(
                                &raw mut (*(*this).res_).resume_jump_targets_,
                                &mut ResumeJumpTarget::AtLoopHeader(current_offset, target),
                            );
                        }
                    }
                }
            } else if bytecode == bytecode::kSuspendGenerator {
                // If we're not in a loop, we still need to look for suspends.
                // TODO(leszeks): It would be nice to de-duplicate this with the in-loop
                // case
                let suspend_id =
                    BytecodeArrayIterator::GetUnsignedImmediateOperand(&raw const (*this).iterator_.base, 3) as i32;
                let resume_offset = current_offset
                    .wrapping_add(BytecodeArrayIterator::current_bytecode_size(&raw const (*this).iterator_.base));
                ZoneVector::<ResumeJumpTarget>::internal_push_back_T_ed28d(
                    &raw mut (*(*this).res_).resume_jump_targets_,
                    &mut ResumeJumpTarget::Leaf(suspend_id, resume_offset),
                );
            }
            if Self::analyze_liveness(this) {
                let liveness = BytecodeLivenessMap::InsertNewLiveness(Self::liveness_map(this), current_offset);
                UpdateLiveness_1(
                    bytecode,
                    liveness,
                    &raw mut next_bytecode_in_liveness,
                    &raw const (*this).iterator_.base,
                    Self::bytecode_array(this),
                    Self::liveness_map(this),
                    Self::zone(this),
                );
            }
            BytecodeArrayRandomIterator::op_dec(&raw mut (*this).iterator_);
        }
        // Now that we've collected all the loops, re-sort them by loop start and pass
        // along to the analysis result.
        sort.call_5ae1(
            &raw mut (*this).loop_infos_,
            less { _empty: 0 },
            rt::MemberFn::new(LoopInfo::loop_start as unsafe fn(*const LoopInfo) -> i32),
        );
        (*(*this).res_).loop_infos_ =
            ZoneVector::<LoopInfo>::Release(&raw mut (*this).loop_infos_).to_Vector_const_LoopInfo_LoopInfo();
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
            ZoneVector::<i32>::begin(&raw mut (*this).loop_end_index_queue_),
            ZoneVector::<i32>::end(&raw mut (*this).loop_end_index_queue_),
        ) {
            BytecodeArrayRandomIterator::GoToIndex(&raw mut (*this).iterator_, loop_end_index);
            let header_offset = BytecodeArrayIterator::GetJumpTargetOffset(&raw const (*this).iterator_.base);
            let end_offset = BytecodeArrayIterator::current_offset(&raw const (*this).iterator_.base);
            let header_liveness = BytecodeLivenessMap::GetLiveness(Self::liveness_map(this), header_offset);
            let end_liveness = BytecodeLivenessMap::GetLiveness(Self::liveness_map(this), end_offset);
            if !BytecodeLivenessState::UnionIsChanged((*end_liveness).out, (*header_liveness).in_) {
                // Only update the loop body if the loop end liveness changed.
                continue;
            }
            BytecodeLivenessState::CopyFrom((*end_liveness).in_, (*end_liveness).out);
            next_bytecode_in_liveness = (*end_liveness).in_;
            // Advance into the loop body.
            BytecodeArrayRandomIterator::op_dec(&raw mut (*this).iterator_);
            while BytecodeArrayIterator::current_offset(&raw const (*this).iterator_.base) > header_offset {
                let bytecode = BytecodeArrayIterator::current_bytecode(&raw const (*this).iterator_.base);
                let current_offset = BytecodeArrayIterator::current_offset(&raw const (*this).iterator_.base);
                let liveness = BytecodeLivenessMap::GetLiveness(Self::liveness_map(this), current_offset);
                UpdateLiveness_0(
                    bytecode,
                    liveness,
                    &raw mut next_bytecode_in_liveness,
                    &raw const (*this).iterator_.base,
                    Self::bytecode_array(this),
                    Self::liveness_map(this),
                    Self::zone(this),
                );
                BytecodeArrayRandomIterator::op_dec(&raw mut (*this).iterator_);
            }
            // Now we are at the loop header. Since the in-liveness of the header can't
            // change, we need only to update the out-liveness.
            UpdateOutLiveness_0(
                BytecodeArrayIterator::current_bytecode(&raw const (*this).iterator_.base),
                header_liveness,
                next_bytecode_in_liveness,
                &raw const (*this).iterator_.base,
                Self::bytecode_array(this),
                Self::liveness_map(this),
                Self::zone(this),
            );
        }
        if (*v8_flags.p()).trace_environment_liveness.to_bool() {
            rt::local!(of, StdoutStream);
            StdoutStream::ctor(of);
            let _of = rt::guard(of);
            Self::PrintLivenessTo(this, of as *mut ostream);
        }
    }
}

impl BytecodeAnalysis {
    /// Return true if the given offset is a loop header
    pub unsafe fn IsLoopHeader(this: *const Self, offset: i32) -> bool {
        let it = lower_bound.call_431b(
            (*this).loop_infos_,
            &raw const offset,
            less { _empty: 0 },
            rt::MemberFn::new(LoopInfo::loop_start as unsafe fn(*const LoopInfo) -> i32),
        );
        it != (*this).loop_infos_.end() && LoopInfo::loop_start(it) == offset
    }

    /// Get the loop header offset of the containing loop for arbitrary
    /// {offset}, or -1 if the {offset} is not inside any loop.
    pub unsafe fn GetLoopOffsetFor(this: *const Self, offset: i32) -> i32 {
        let loop_end_to_header =
            map_i32_i32_less_i32_9142::upper_bound_const(&raw const (*this).end_to_header_.base, &raw const offset);
        // If there is no next end => offset is not in a loop.
        if __Cr_op_eq_T_T_70eaf::<i32, i32, __tree_node___value_type_i32_i32_void_ptr>(
            loop_end_to_header,
            map_i32_i32_less_i32_9142::end_const(&raw const (*this).end_to_header_.base),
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
        if (*__map_const_iterator::<__tree_const_iterator_5da7>::__Cr_op_arrow_const_58c93(
            &raw const loop_end_to_header,
        ))
        .second
            <= offset
        {
            return (*__map_const_iterator::<__tree_const_iterator_5da7>::__Cr_op_arrow_const_58c93(
                &raw const loop_end_to_header,
            ))
            .second;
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
        let it = upper_bound.call_7e34(
            (*this).loop_infos_,
            &raw const offset,
            less { _empty: 0 },
            rt::MemberFn::new(LoopInfo::loop_start as unsafe fn(*const LoopInfo) -> i32),
        );
        LoopInfo::parent_offset(it)
    }

    /// Get the loop end offset given the header offset of an innermost loop
    pub unsafe fn GetLoopEndOffsetForInnermost(this: *const Self, header_offset: i32) -> i32 {
        let loop_end_to_header = map_i32_i32_less_i32_9142::upper_bound_const(
            &raw const (*this).end_to_header_.base,
            &header_offset.wrapping_add(1),
        );
        (*__map_const_iterator::<__tree_const_iterator_5da7>::__Cr_op_arrow_const_58c93(&raw const loop_end_to_header))
            .first
    }

    /// Get the loop info of the loop header at {header_offset}.
    pub unsafe fn GetLoopInfoFor(this: *const Self, header_offset: i32) -> *const LoopInfo {
        let it = lower_bound.call_431b(
            (*this).loop_infos_,
            &raw const header_offset,
            less { _empty: 0 },
            rt::MemberFn::new(LoopInfo::loop_start as unsafe fn(*const LoopInfo) -> i32),
        );
        it
    }

    /// Try to get the loop info of the loop header at {header_offset}, returning
    /// null if there isn't any.
    pub unsafe fn TryGetLoopInfoFor(this: *const Self, header_offset: i32) -> *const LoopInfo {
        let it = lower_bound.call_431b(
            (*this).loop_infos_,
            &raw const header_offset,
            less { _empty: 0 },
            rt::MemberFn::new(LoopInfo::loop_start as unsafe fn(*const LoopInfo) -> i32),
        );
        if it == (*this).loop_infos_.end() || LoopInfo::loop_start(it) != header_offset {
            return std::ptr::null::<LoopInfo>();
        }
        it
    }

    /// Gets the in-/out-liveness for the bytecode at {offset}.
    pub unsafe fn GetInLivenessFor(this: *const Self, offset: i32) -> *const BytecodeLivenessState {
        if !(*this).analyze_liveness_ {
            return std::ptr::null::<BytecodeLivenessState>();
        }
        (*Self::liveness_map(this)).GetInLiveness(offset)
    }

    pub unsafe fn GetOutLivenessFor(this: *const Self, offset: i32) -> *const BytecodeLivenessState {
        if !(*this).analyze_liveness_ {
            return std::ptr::null::<BytecodeLivenessState>();
        }
        (*Self::liveness_map(this)).GetOutLiveness(offset)
    }
}

impl BytecodeAnalysis_BytecodeAnalysisImpl {
    pub unsafe fn PrintLivenessTo(this: *const Self, os: *mut ostream) -> *mut ostream {
        rt::local!(iterator, BytecodeArrayIterator);
        BytecodeArrayIterator::ctor(iterator, (*this).bytecode_array_, 0);
        let _iterator = rt::guard(iterator);
        while !BytecodeArrayIterator::done(iterator) {
            let current_offset = BytecodeArrayIterator::current_offset(iterator);
            let in_liveness = BytecodeAnalysis::GetInLivenessFor((*this).res_, current_offset);
            let out_liveness = BytecodeAnalysis::GetOutLivenessFor((*this).res_, current_offset);
            {
                rt::temp!(t_1, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                ToString(t_1.p(), in_liveness);
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(os, t_1.live()),
                                    c" -> ".as_ptr(),
                                ),
                                {
                                    ToString(t_2.p(), out_liveness);
                                    t_2.live()
                                },
                            ),
                            c" | ".as_ptr(),
                        ),
                        current_offset,
                    ),
                    c": ".as_ptr(),
                );
            }
            ostream::__Cr_op_shl_fn_54236(
                BytecodeArrayIterator::PrintCurrentBytecodeTo(iterator, os),
                Some(endl_i8_char_traits_i8),
            );
            BytecodeArrayIterator::Advance(iterator);
        }
        os
    }
}

impl BytecodeAnalysis {
    pub unsafe fn ctor(
        this: *mut Self,
        bytecode_array: Handle<BytecodeArray>,
        zone: *mut Zone,
        osr_bailout_id: BytecodeOffset,
        analyze_liveness: bool,
    ) {
        (*this).osr_bailout_id_ = osr_bailout_id;
        (*this).analyze_liveness_ = analyze_liveness;
        (*this).resume_jump_targets_ = ZoneVector::<ResumeJumpTarget>::new(zone);
        internal_ZoneMap_10317::<i32, i32>::ctor(&raw mut (*this).end_to_header_, zone);
        (*this).loop_infos_ = base_Vector_d161b::<LoopInfo>::new();
        (*this).osr_entry_point_ = -1;
        (*this).liveness_map_ = __Cr_optional_15d95::<BytecodeLivenessMap>::__Cr_new_0c043();
        (*this).bytecode_count_ = -1;
        rt::local!(analysis, BytecodeAnalysis_BytecodeAnalysisImpl);
        BytecodeAnalysis_BytecodeAnalysisImpl::ctor(analysis, this, bytecode_array, zone);
        let _analysis = rt::guard(analysis);
        BytecodeAnalysis_BytecodeAnalysisImpl::Analyze(analysis);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeLoopAssignments {
    pub parameter_count_: i32,
    pub bit_vector_: *mut BitVector,
}

/// Jump targets for resuming a suspended generator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResumeJumpTarget {
    /// The suspend id of the resume.
    pub suspend_id_: i32,
    /// The target offset of this resume jump.
    pub target_offset_: i32,
    /// The final offset of this resume, which may be across multiple jumps.
    pub final_target_offset_: i32,
}

impl ResumeJumpTarget {
    #[inline]
    pub unsafe fn suspend_id(self) -> i32 { self.suspend_id_ }

    #[inline]
    pub unsafe fn target_offset(self) -> i32 { self.target_offset_ }

    #[inline]
    pub unsafe fn is_leaf(self) -> bool { self.target_offset_ == self.final_target_offset_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopInfo {
    /// The offset to the parent loop, or -1 if there is no parent.
    pub parent_offset_: i32,
    pub loop_start_: i32,
    pub loop_end_: i32,
    pub jump_loop_offset_: i32,
    pub resumable_: bool,
    pub innermost_: bool,
    pub assignments_: BytecodeLoopAssignments,
    pub resume_jump_targets_: ZoneVector<ResumeJumpTarget>,
}

impl LoopInfo {
    #[inline]
    pub unsafe fn ctor_i32_i32_i32_i32_i32_i32_Zone_ptr(
        this: *mut Self,
        parent_offset: i32,
        loop_start: i32,
        loop_end: i32,
        jump_loop_offset: i32,
        parameter_count: i32,
        register_count: i32,
        zone: *mut Zone,
    ) {
        (*this).parent_offset_ = parent_offset;
        (*this).loop_start_ = loop_start;
        (*this).loop_end_ = loop_end;
        (*this).jump_loop_offset_ = jump_loop_offset;
        (*this).resumable_ = false;
        (*this).innermost_ = true;
        BytecodeLoopAssignments::ctor(&raw mut (*this).assignments_, parameter_count, register_count, zone);
        (*this).resume_jump_targets_ = ZoneVector::<ResumeJumpTarget>::new(zone);
    }

    #[inline]
    pub unsafe fn ctor_i32_i32_i32_i32_i32_Zone_ptr(
        this: *mut Self,
        parent_offset: i32,
        loop_start: i32,
        loop_end: i32,
        parameter_count: i32,
        register_count: i32,
        zone: *mut Zone,
    ) {
        Self::ctor_i32_i32_i32_i32_i32_i32_Zone_ptr(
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
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).parent_offset_ = (*p1).parent_offset_;
        (*this).loop_start_ = (*p1).loop_start_;
        (*this).loop_end_ = (*p1).loop_end_;
        (*this).jump_loop_offset_ = (*p1).jump_loop_offset_;
        (*this).resumable_ = (*p1).resumable_;
        (*this).innermost_ = (*p1).innermost_;
        (*this).assignments_ = (*p1).assignments_;
        ZoneVector::<ResumeJumpTarget>::internal_ctor_T_526a1(
            &raw mut (*this).resume_jump_targets_,
            &raw mut (*p1).resume_jump_targets_,
        );
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).parent_offset_ = (*p1).parent_offset_;
        (*this).loop_start_ = (*p1).loop_start_;
        (*this).loop_end_ = (*p1).loop_end_;
        (*this).jump_loop_offset_ = (*p1).jump_loop_offset_;
        (*this).resumable_ = (*p1).resumable_;
        (*this).innermost_ = (*p1).innermost_;
        (*this).assignments_ = (*p1).assignments_;
        ZoneVector::<ResumeJumpTarget>::internal_op_assign_T_d2e55(
            &raw mut (*this).resume_jump_targets_,
            &raw mut (*p1).resume_jump_targets_,
        );
        this
    }

    #[inline]
    pub unsafe fn parent_offset(this: *const Self) -> i32 { (*this).parent_offset_ }

    #[inline]
    pub unsafe fn loop_start(this: *const Self) -> i32 { (*this).loop_start_ }

    #[inline]
    pub unsafe fn loop_end(this: *const Self) -> i32 { (*this).loop_end_ }

    #[inline]
    pub unsafe fn jump_loop_offset(this: *const Self) -> i32 { (*this).jump_loop_offset_ }

    #[inline]
    pub unsafe fn resumable(this: *const Self) -> bool { (*this).resumable_ }

    #[inline]
    pub unsafe fn mark_resumable(this: *mut Self) { (*this).resumable_ = true; }

    #[inline]
    pub unsafe fn innermost(this: *const Self) -> bool { (*this).innermost_ }

    #[inline]
    pub unsafe fn mark_not_innermost(this: *mut Self) { (*this).innermost_ = false; }

    #[inline]
    pub unsafe fn resume_jump_targets(this: *const Self) -> *const ZoneVector<ResumeJumpTarget> {
        &raw const (*this).resume_jump_targets_
    }

    #[inline]
    pub unsafe fn AddResumeTarget(this: *mut Self, target: *const ResumeJumpTarget) {
        ZoneVector::<ResumeJumpTarget>::internal_push_back_T_8c5cf(&raw mut (*this).resume_jump_targets_, target);
    }

    #[inline]
    pub unsafe fn assignments(this: *mut Self) -> *mut BytecodeLoopAssignments { &raw mut (*this).assignments_ }

    #[inline]
    pub unsafe fn assignments_const(this: *const Self) -> *const BytecodeLoopAssignments {
        &raw const (*this).assignments_
    }
}

/// Analyze the bytecodes to find the loop ranges, loop nesting, loop assignments
/// and liveness.  NOTE: The broker/serializer relies on the fact that an
/// analysis for OSR (osr_bailout_id is not None) subsumes an analysis for
/// non-OSR (osr_bailout_id is None).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeAnalysis {
    pub osr_bailout_id_: BytecodeOffset,
    pub analyze_liveness_: bool,
    pub resume_jump_targets_: ZoneVector<ResumeJumpTarget>,
    pub end_to_header_: internal_ZoneMap_10317<i32, i32>,
    /// Sorted vector of LoopInfos, in order of loop header offset.
    pub loop_infos_: base_Vector_d161b<LoopInfo>,
    pub osr_entry_point_: i32,
    pub liveness_map_: __Cr_optional_15d95<BytecodeLivenessMap>,
    pub bytecode_count_: i32,
}

impl rt::Destroy for BytecodeAnalysis {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeAnalysis) { BytecodeAnalysis::dtor(this) }
}

impl BytecodeAnalysis {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_ZoneMap_10317::<i32, i32>::dtor(&raw mut (*this).end_to_header_); }

    /// Get the top-level resume jump targets.
    #[inline]
    pub unsafe fn resume_jump_targets(this: *const Self) -> *const ZoneVector<ResumeJumpTarget> {
        &raw const (*this).resume_jump_targets_
    }

    /// In the case of OSR, the analysis also computes the (bytecode offset of the)
    /// OSR entry point from the {osr_bailout_id} that was given to the
    /// constructor.
    #[inline]
    pub unsafe fn osr_entry_point(this: *const Self) -> i32 {
        let _cmp = CmpLEImpl_i32_i32(0, (*this).osr_entry_point_);
        rt::check!(_cmp, V8_Fatal, c"0 <= osr_entry_point_");
        (*this).osr_entry_point_
    }

    /// Return the osr_bailout_id (for verification purposes).
    #[inline]
    pub unsafe fn osr_bailout_id(this: *const Self) -> BytecodeOffset { (*this).osr_bailout_id_ }

    #[inline]
    pub unsafe fn liveness_map(this: *const Self) -> *const BytecodeLivenessMap {
        __Cr_optional_15d95::<BytecodeLivenessMap>::__Cr_op_deref_const_d5249(&raw const (*this).liveness_map_)
    }
}

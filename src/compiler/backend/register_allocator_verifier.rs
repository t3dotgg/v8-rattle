// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/register-allocator-verifier.cc, src/compiler/backend/register-allocator-verifier.h

use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_i32;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::codegen::machine_type::{
    CanBeTaggedOrCompressedPointer, ElementSizeLog2Of, MachineRepresentation, machine_representation,
};
use crate::src::common::globals::kMinInt;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, ConstantOperand, ImmediateOperand, Instruction, InstructionBlock, InstructionOperand,
    InstructionSequence, Instruction_GapPosition, LocationOperand, MoveOperands, ParallelMove, PhiInstruction,
    ReferenceMap, RpoNumber, UnallocatedOperand, op_shl_InstructionOperand_ref,
};
use crate::src::compiler::frame::Frame;
use crate::src::copies::base::logging::{
    CmpEQImpl_3d2c, CmpLTImpl_i32_usize, CmpNEImpl_ConstraintType_ConstraintType, CmpNEImpl_i32_i32,
};
use crate::src::copies::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::src::copies::lib::__tree::{__tree_const_iterator_RpoNumber_8633, op_ne___tree_const_iterator_a023_ref};
use crate::src::copies::lib::__utility::pair::{
    get_0_3554, get_0_bde3, get_1_3c4c, get_1_6ef1, make_pair_337a, make_pair_8c7a, make_pair_8db0,
    make_pair_InstructionOperand_ref_i32_ref, make_pair_b603, pair_1e97, pair_const_PendingAssessment_ptr_i32,
};
use crate::src::copies::lib::map::{
    __map_const_iterator_7a7e, __map_const_iterator_cb7d, __map_iterator_13f5, __map_iterator_4a0f,
    __map_iterator_6b02, __map_iterator_8809, map_8042, map_RpoNumber_a069, map_RpoNumber_b94b, map_b801,
    op_eq___map_iterator_13f5_ref, op_eq___map_iterator_4a0f_ref, op_eq___map_iterator_6b02_ref,
    op_eq___map_iterator_8809_ref, op_ne___map_const_iterator_7a7e_ref, op_ne___map_const_iterator_cb7d_ref,
    op_ne___map_iterator_4a0f_ref,
};
use crate::src::copies::lib::queue::queue_b848;
use crate::src::copies::lib::set::{set_84e0, set_RpoNumber_271b, set_i32_less_i32_ZoneIntAllocator};
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    InstructionOperandVector, IntVector, ZoneMap_RpoNumber_BlockAssessments_ptr,
    ZoneMap_RpoNumber_DelayedAssessments_ptr, ZoneMap_a1d5, ZoneMap_a9e2, ZoneQueue_dbb9, ZoneSet_9b87,
    ZoneSet_RpoNumber, ZoneSet_i32, ZoneVector_InstructionBlock_ptr, ZoneVector_InstructionConstraint,
    ZoneVector_Instruction_ptr, ZoneVector_MoveOperands_ptr, ZoneVector_PhiInstruction_ptr, ZoneVector_RpoNumber,
};

pub unsafe fn OperandCount(instr: *const Instruction) -> usize {
    Instruction::InputCount(instr)
        .wrapping_add(Instruction::OutputCount(instr))
        .wrapping_add(Instruction::TempCount(instr))
}

pub unsafe fn VerifyEmptyGaps(instr: *const Instruction) {
    let mut i = Instruction::FIRST_GAP_POSITION as i32;
    while i <= Instruction::LAST_GAP_POSITION as i32 {
        let inner_pos = i as Instruction_GapPosition;
        rt::check!(
            Instruction::GetParallelMove_const(instr, inner_pos).is_null(),
            V8_Fatal,
            c"(instr->GetParallelMove(inner_pos)) == nullptr"
        );
        i = i.wrapping_add(1);
    }
}

pub unsafe fn VerifyAllocatedGaps(instr: *const Instruction, caller_info: *const i8) {
    let mut i = Instruction::FIRST_GAP_POSITION as i32;
    while i <= Instruction::LAST_GAP_POSITION as i32 {
        'next: {
            let inner_pos = i as Instruction_GapPosition;
            let moves = Instruction::GetParallelMove_const(instr, inner_pos);
            if moves.is_null() {
                break 'next;
            }
            let range_1: *const ParallelMove = moves;
            for at_1 in rt::each(
                ZoneVector_MoveOperands_ptr::begin_const(range_1 as *const ZoneVector_MoveOperands_ptr),
                ZoneVector_MoveOperands_ptr::end_const(range_1 as *const ZoneVector_MoveOperands_ptr),
            ) {
                let move_ = *at_1 as *const MoveOperands;
                if MoveOperands::IsRedundant(move_) {
                    continue;
                }
                if !((*MoveOperands::source_const(move_)).IsAllocated()
                    || (*MoveOperands::source_const(move_)).IsConstant())
                {
                    V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(caller_info));
                }
                if !(*MoveOperands::destination_const(move_)).IsAllocated() {
                    V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(caller_info));
                }
            }
        }
        i = i.wrapping_add(1);
    }
}

pub unsafe fn GetValue(imm: *const ImmediateOperand) -> i32 {
    match (*imm).type_() {
        ImmediateOperand::INLINE_INT32 => return (*imm).inline_int32_value(),
        ImmediateOperand::INLINE_INT64 => return (*imm).inline_int64_value() as i32,
        ImmediateOperand::INDEXED_RPO | ImmediateOperand::INDEXED_IMM => return (*imm).indexed_value(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl RegisterAllocatorVerifier {
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, sequence: *const InstructionSequence, frame: *const Frame) {
        (*this).zone_ = zone;
        (*this).sequence_ = sequence;
        (*this).constraints_ = ZoneVector_InstructionConstraint::new(zone);
        ZoneMap_RpoNumber_BlockAssessments_ptr::ctor(&raw mut (*this).assessments_, zone);
        ZoneMap_RpoNumber_DelayedAssessments_ptr::ctor(&raw mut (*this).outstanding_assessments_, zone);
        (*this).spill_slot_delta_ = Frame::GetTotalFrameSlotCount(frame).wrapping_sub(Frame::GetSpillSlotCount(frame));
        (*this).caller_info_ = std::ptr::null::<i8>();
        ZoneVector_InstructionConstraint::reserve(
            &raw mut (*this).constraints_,
            ZoneVector_Instruction_ptr::size(InstructionSequence::instructions(sequence)),
        );
        // TODO(dcarney): model unique constraints.
        // Construct OperandConstraints for all InstructionOperands, eliminating
        // kSameAsInput along the way.
        let range_1: *const ZoneVector_Instruction_ptr = InstructionSequence::instructions(sequence);
        for at_1 in
            rt::each(ZoneVector_Instruction_ptr::begin_const(range_1), ZoneVector_Instruction_ptr::end_const(range_1))
        {
            let instr = *at_1 as *const Instruction;
            // All gaps should be totally unallocated at this point.
            VerifyEmptyGaps(instr);
            let operand_count = OperandCount(instr);
            let op_constraints = Zone::AllocateArray_9383(zone, operand_count);
            let mut count: usize = 0;
            let mut i: usize = 0;
            while i < Instruction::InputCount(instr) {
                Self::BuildConstraint(this, Instruction::InputAt_const(instr, i), op_constraints.add(count));
                Self::VerifyInput(op_constraints.add(count));
                i = i.wrapping_add(1);
                count = count.wrapping_add(1);
            }
            let mut i: usize = 0;
            while i < Instruction::TempCount(instr) {
                Self::BuildConstraint(this, Instruction::TempAt_const(instr, i), op_constraints.add(count));
                Self::VerifyTemp(op_constraints.add(count));
                i = i.wrapping_add(1);
                count = count.wrapping_add(1);
            }
            let mut i: usize = 0;
            while i < Instruction::OutputCount(instr) {
                Self::BuildConstraint(this, Instruction::OutputAt_const(instr, i), op_constraints.add(count));
                if (*op_constraints.add(count)).type_ as i32 == Self::kSameAsInput as i32 {
                    let input_index = (*op_constraints.add(count)).value_;
                    let _cmp = CmpLTImpl_i32_usize(input_index, Instruction::InputCount(instr));
                    rt::check!(_cmp, V8_Fatal, c"input_index < instr->InputCount()");
                    (*op_constraints.add(count)).type_ = (*op_constraints.offset(input_index as isize)).type_;
                    (*op_constraints.add(count)).value_ = (*op_constraints.offset(input_index as isize)).value_;
                }
                Self::VerifyOutput(op_constraints.add(count));
                i = i.wrapping_add(1);
                count = count.wrapping_add(1);
            }
            let instr_constraint = RegisterAllocatorVerifier_InstructionConstraint {
                instruction_: instr,
                operand_constaints_size_: operand_count,
                operand_constraints_: op_constraints,
            };
            ZoneVector_InstructionConstraint::push_back(Self::constraints(this), &raw const instr_constraint);
        }
    }

    pub unsafe fn VerifyInput(constraint: *const RegisterAllocatorVerifier_OperandConstraint) {
        let _cmp = CmpNEImpl_ConstraintType_ConstraintType(Self::kSameAsInput, (*constraint).type_);
        rt::check!(_cmp, V8_Fatal, c"kSameAsInput != constraint.type_");
        if (*constraint).type_ as i32 != Self::kImmediate as i32 {
            let _cmp = CmpNEImpl_i32_i32(InstructionOperand::kInvalidVirtualRegister, (*constraint).virtual_register_);
            rt::check!(_cmp, V8_Fatal, c"InstructionOperand::kInvalidVirtualRegister != constraint.virtual_register_");
        }
    }

    pub unsafe fn VerifyTemp(constraint: *const RegisterAllocatorVerifier_OperandConstraint) {
        let _cmp = CmpNEImpl_ConstraintType_ConstraintType(Self::kSameAsInput, (*constraint).type_);
        rt::check!(_cmp, V8_Fatal, c"kSameAsInput != constraint.type_");
        let _cmp = CmpNEImpl_ConstraintType_ConstraintType(Self::kImmediate, (*constraint).type_);
        rt::check!(_cmp, V8_Fatal, c"kImmediate != constraint.type_");
        let _cmp = CmpNEImpl_ConstraintType_ConstraintType(Self::kConstant, (*constraint).type_);
        rt::check!(_cmp, V8_Fatal, c"kConstant != constraint.type_");
    }

    pub unsafe fn VerifyOutput(constraint: *const RegisterAllocatorVerifier_OperandConstraint) {
        let _cmp = CmpNEImpl_ConstraintType_ConstraintType(Self::kImmediate, (*constraint).type_);
        rt::check!(_cmp, V8_Fatal, c"kImmediate != constraint.type_");
        let _cmp = CmpNEImpl_i32_i32(InstructionOperand::kInvalidVirtualRegister, (*constraint).virtual_register_);
        rt::check!(_cmp, V8_Fatal, c"InstructionOperand::kInvalidVirtualRegister != constraint.virtual_register_");
    }

    pub unsafe fn VerifyAssignment(this: *mut Self, caller_info: *const i8) {
        (*this).caller_info_ = caller_info;
        rt::check!(
            ZoneVector_Instruction_ptr::size(InstructionSequence::instructions(Self::sequence(this)))
                == ZoneVector_InstructionConstraint::size(Self::constraints(this)),
            V8_Fatal,
            c"sequence()->instructions().size() == constraints()->size()"
        );
        let mut instr_it = InstructionSequence::begin(Self::sequence(this));
        let range_1: *mut ZoneVector_InstructionConstraint = Self::constraints(this);
        for instr_constraint in
            rt::each(ZoneVector_InstructionConstraint::begin(range_1), ZoneVector_InstructionConstraint::end(range_1))
        {
            let instr = (*instr_constraint).instruction_;
            // All gaps should be totally allocated at this point.
            VerifyAllocatedGaps(instr, (*this).caller_info_);
            let operand_count = (*instr_constraint).operand_constaints_size_;
            let op_constraints =
                (*instr_constraint).operand_constraints_ as *const RegisterAllocatorVerifier_OperandConstraint;
            let _cmp = CmpEQImpl_3d2c(instr, *instr_it);
            rt::check!(_cmp, V8_Fatal, c"instr == *instr_it");
            rt::check!(operand_count == OperandCount(instr), V8_Fatal, c"operand_count == OperandCount(instr)");
            let mut count: usize = 0;
            let mut i: usize = 0;
            while i < Instruction::InputCount(instr) {
                Self::CheckConstraint(this, Instruction::InputAt_const(instr, i), op_constraints.add(count));
                i = i.wrapping_add(1);
                count = count.wrapping_add(1);
            }
            let mut i: usize = 0;
            while i < Instruction::TempCount(instr) {
                Self::CheckConstraint(this, Instruction::TempAt_const(instr, i), op_constraints.add(count));
                i = i.wrapping_add(1);
                count = count.wrapping_add(1);
            }
            let mut i: usize = 0;
            while i < Instruction::OutputCount(instr) {
                Self::CheckConstraint(this, Instruction::OutputAt_const(instr, i), op_constraints.add(count));
                i = i.wrapping_add(1);
                count = count.wrapping_add(1);
            }
            instr_it = instr_it.add(1);
        }
    }

    pub unsafe fn BuildConstraint(
        this: *mut Self,
        op: *const InstructionOperand,
        constraint: *mut RegisterAllocatorVerifier_OperandConstraint,
    ) {
        (*constraint).value_ = kMinInt;
        (*constraint).virtual_register_ = InstructionOperand::kInvalidVirtualRegister;
        if (*op).IsConstant() {
            (*constraint).type_ = Self::kConstant;
            (*constraint).value_ =
                (*ConstantOperand::compiler_cast_InstructionOperand_ptr_df8c0(op)).virtual_register();
            (*constraint).virtual_register_ = (*constraint).value_;
        } else if (*op).IsImmediate() {
            let imm = ImmediateOperand::compiler_cast_InstructionOperand_ptr_888c7(op);
            (*constraint).type_ = Self::kImmediate;
            (*constraint).value_ = GetValue(imm);
        } else {
            rt::check!((*op).IsUnallocated(), V8_Fatal, c"op->IsUnallocated()");
            let unallocated = UnallocatedOperand::compiler_cast_InstructionOperand_ptr_e45dd(op);
            let vreg: i32 = (*unallocated).virtual_register();
            (*constraint).virtual_register_ = vreg;
            if (*unallocated).basic_policy() as i32 == UnallocatedOperand::FIXED_SLOT as i32 {
                (*constraint).type_ = Self::kFixedSlot;
                (*constraint).value_ = (*unallocated).fixed_slot_index();
            } else {
                match (*unallocated).extended_policy() {
                    UnallocatedOperand::REGISTER_OR_SLOT | UnallocatedOperand::NONE => {
                        if InstructionSequence::IsFP(Self::sequence(this), vreg) {
                            (*constraint).type_ = Self::kRegisterOrSlotFP;
                        } else {
                            (*constraint).type_ = Self::kRegisterOrSlot;
                        }
                    }
                    UnallocatedOperand::REGISTER_OR_SLOT_OR_CONSTANT => {
                        (*constraint).type_ = Self::kRegisterOrSlotOrConstant;
                    }
                    UnallocatedOperand::FIXED_REGISTER => {
                        if (*unallocated).HasSecondaryStorage() {
                            (*constraint).type_ = Self::kRegisterAndSlot;
                            (*constraint).spilled_slot_ = (*unallocated).GetSecondaryStorage();
                        } else {
                            (*constraint).type_ = Self::kFixedRegister;
                        }
                        (*constraint).value_ = (*unallocated).fixed_register_index();
                    }
                    UnallocatedOperand::FIXED_FP_REGISTER => {
                        (*constraint).type_ = Self::kFixedFPRegister;
                        (*constraint).value_ = (*unallocated).fixed_register_index();
                    }
                    UnallocatedOperand::MUST_HAVE_REGISTER => {
                        if InstructionSequence::IsFP(Self::sequence(this), vreg) {
                            (*constraint).type_ = Self::kFPRegister;
                        } else {
                            (*constraint).type_ = Self::kRegister;
                        }
                    }
                    UnallocatedOperand::MUST_HAVE_SLOT => {
                        (*constraint).type_ = Self::kSlot;
                        (*constraint).value_ =
                            ElementSizeLog2Of(InstructionSequence::GetRepresentation(Self::sequence(this), vreg));
                    }
                    UnallocatedOperand::SAME_AS_INPUT => {
                        (*constraint).type_ = Self::kSameAsInput;
                        (*constraint).value_ = (*unallocated).input_index();
                    }
                    _ => {}
                }
            }
        }
    }

    pub unsafe fn CheckConstraint(
        this: *mut Self,
        op: *const InstructionOperand,
        constraint: *const RegisterAllocatorVerifier_OperandConstraint,
    ) {
        match (*constraint).type_ {
            Self::kConstant => {
                if !(*op).IsConstant() {
                    V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!((*this).caller_info_));
                }
                let _cmp = CmpEQImpl_i32_i32(
                    (*ConstantOperand::compiler_cast_InstructionOperand_ptr_df8c0(op)).virtual_register(),
                    (*constraint).value_,
                );
                rt::check!(_cmp, V8_Fatal, c"ConstantOperand::cast(op)->virtual_register() == constraint->value_");
                return;
            }
            Self::kImmediate => {
                if !(*op).IsImmediate() {
                    V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!((*this).caller_info_));
                }
                let imm = ImmediateOperand::compiler_cast_InstructionOperand_ptr_888c7(op);
                let value = GetValue(imm);
                let _cmp = CmpEQImpl_i32_i32(value, (*constraint).value_);
                rt::check!(_cmp, V8_Fatal, c"value == constraint->value_");
                return;
            }
            Self::kRegister => {
                if !InstructionOperand::IsRegister(op) {
                    V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!((*this).caller_info_));
                }
                return;
            }
            Self::kFPRegister => {
                if !InstructionOperand::IsFPRegister(op) {
                    V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!((*this).caller_info_));
                }
                return;
            }
            Self::kFixedRegister | Self::kRegisterAndSlot => {
                if !InstructionOperand::IsRegister(op) {
                    V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!((*this).caller_info_));
                }
                let _cmp = CmpEQImpl_i32_i32(
                    (*LocationOperand::compiler_cast_InstructionOperand_ptr_def07(op)).register_code(),
                    (*constraint).value_,
                );
                rt::check!(_cmp, V8_Fatal, c"LocationOperand::cast(op)->register_code() == constraint->value_");
                return;
            }
            Self::kFixedFPRegister => {
                if !InstructionOperand::IsFPRegister(op) {
                    V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!((*this).caller_info_));
                }
                let _cmp = CmpEQImpl_i32_i32(
                    (*LocationOperand::compiler_cast_InstructionOperand_ptr_def07(op)).register_code(),
                    (*constraint).value_,
                );
                rt::check!(_cmp, V8_Fatal, c"LocationOperand::cast(op)->register_code() == constraint->value_");
                return;
            }
            Self::kFixedSlot => {
                if !(InstructionOperand::IsStackSlot(op) || InstructionOperand::IsFPStackSlot(op)) {
                    V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!((*this).caller_info_));
                }
                let _cmp = CmpEQImpl_i32_i32(
                    (*LocationOperand::compiler_cast_InstructionOperand_ptr_def07(op)).index(),
                    (*constraint).value_,
                );
                rt::check!(_cmp, V8_Fatal, c"LocationOperand::cast(op)->index() == constraint->value_");
                return;
            }
            Self::kSlot => {
                if !(InstructionOperand::IsStackSlot(op) || InstructionOperand::IsFPStackSlot(op)) {
                    V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!((*this).caller_info_));
                }
                let _cmp = CmpEQImpl_i32_i32(
                    ElementSizeLog2Of(
                        (*LocationOperand::compiler_cast_InstructionOperand_ptr_def07(op)).representation(),
                    ),
                    (*constraint).value_,
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"ElementSizeLog2Of(LocationOperand::cast(op)->representation()) == constraint->value_"
                );
                return;
            }
            Self::kRegisterOrSlot => {
                if !(InstructionOperand::IsRegister(op) || InstructionOperand::IsStackSlot(op)) {
                    V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!((*this).caller_info_));
                }
                return;
            }
            Self::kRegisterOrSlotFP => {
                if !(InstructionOperand::IsFPRegister(op) || InstructionOperand::IsFPStackSlot(op)) {
                    V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!((*this).caller_info_));
                }
                return;
            }
            Self::kRegisterOrSlotOrConstant => {
                if !(InstructionOperand::IsRegister(op) || InstructionOperand::IsStackSlot(op) || (*op).IsConstant()) {
                    V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!((*this).caller_info_));
                }
                return;
            }
            Self::kSameAsInput => {
                V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!((*this).caller_info_));
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl BlockAssessments {
    pub unsafe fn DropInterferingStackSlots(this: *mut Self, op: InstructionOperand) {
        let loc = LocationOperand::cast_InstructionOperand_ref(&raw const op);
        let num_slots: i32 = loc.NumStackSlots();
        (*this).max_stack_slot_width_ = (*this).max_stack_slot_width_.max(num_slots);
        let index: i32 = loc.index();
        map_b801::erase_InstructionOperand_ref(&raw mut (*this).map_.base, &raw const op);
        set_84e0::erase(&raw mut (*this).stale_ref_stack_slots_.base, &raw const op);
        // Erase any stack slots at lower indices covered by `op`.
        for i in index.wrapping_sub(num_slots).wrapping_add(1)..index {
            let probe = AllocatedOperand::new(LocationOperand::STACK_SLOT, machine_representation::kWord32, i);
            map_b801::erase_InstructionOperand_ref(&raw mut (*this).map_.base, &raw const probe.base.base);
            set_84e0::erase(&raw mut (*this).stale_ref_stack_slots_.base, &raw const probe.base.base);
        }
        // Erase any wider stack slots anchored at higher indices that overlap `op`.
        let mut i: i32 = index.wrapping_add(1);
        while i < index.wrapping_add((*this).max_stack_slot_width_) {
            let probe = AllocatedOperand::new(LocationOperand::STACK_SLOT, machine_representation::kWord32, i);
            let it = map_b801::find(&raw mut (*this).map_.base, &raw const probe.base.base);
            if op_ne___map_iterator_4a0f_ref(it, map_b801::end(&raw mut (*this).map_.base))
                && InstructionOperand::InterferesWith(
                    &raw const (*__map_iterator_4a0f::op_arrow(&raw const it)).first,
                    &raw const op,
                )
            {
                set_84e0::erase(
                    &raw mut (*this).stale_ref_stack_slots_.base,
                    &raw const (*__map_iterator_4a0f::op_arrow(&raw const it)).first,
                );
                map_b801::erase(&raw mut (*this).map_.base, it);
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn PerformMoves(this: *mut Self, instruction: *const Instruction) {
        let first = Instruction::GetParallelMove_const(instruction, Instruction::START);
        Self::PerformParallelMoves(this, first);
        let last = Instruction::GetParallelMove_const(instruction, Instruction::END);
        Self::PerformParallelMoves(this, last);
    }

    pub unsafe fn PerformParallelMoves(this: *mut Self, moves: *const ParallelMove) {
        if moves.is_null() {
            return;
        }
        rt::check!(map_b801::empty(&raw const (*this).map_for_moves_.base), V8_Fatal, c"map_for_moves_.empty()");
        let mut has_complex_dest: bool = false;
        let range_1: *const ParallelMove = moves;
        for move_ in rt::values(
            ZoneVector_MoveOperands_ptr::begin_const(range_1 as *const ZoneVector_MoveOperands_ptr),
            ZoneVector_MoveOperands_ptr::end_const(range_1 as *const ZoneVector_MoveOperands_ptr),
        ) {
            if MoveOperands::IsEliminated(move_) || MoveOperands::IsRedundant(move_) {
                continue;
            }
            let it = map_b801::find(&raw mut (*this).map_.base, MoveOperands::source(move_));
            rt::check!(
                op_ne___map_iterator_4a0f_ref(it, map_b801::end(&raw mut (*this).map_.base)),
                V8_Fatal,
                c"it != map_.end()"
            );
            // The LHS of a parallel move should not have been assigned in this
            // parallel move, nor interfere with any other destination in this parallel
            // move.
            let dest: *const InstructionOperand = MoveOperands::destination(move_);
            rt::check!(
                op_eq___map_iterator_4a0f_ref(
                    map_b801::find(&raw mut (*this).map_for_moves_.base, dest),
                    map_b801::end(&raw mut (*this).map_for_moves_.base)
                ),
                V8_Fatal,
                c"map_for_moves_.find(dest) == map_for_moves_.end()"
            );
            has_complex_dest = has_complex_dest || InstructionOperand::HasComplexAliasing(dest);
            if has_complex_dest {
                let mut begin_2 = map_b801::begin(&raw mut (*this).map_for_moves_.base);
                let end_2 = map_b801::end(&raw mut (*this).map_for_moves_.base);
                while op_ne___map_iterator_4a0f_ref(begin_2, end_2) {
                    let prev: *const pair_1e97 = __map_iterator_4a0f::op_deref(&raw const begin_2);
                    rt::check!(
                        !InstructionOperand::InterferesWith(&raw const (*prev).first, dest),
                        V8_Fatal,
                        c"!prev.first.InterferesWith(dest)"
                    );
                    __map_iterator_4a0f::op_inc(&raw mut begin_2);
                }
            }
            rt::check!(
                !Self::IsStaleReferenceStackSlot(
                    this,
                    *MoveOperands::source(move_),
                    optional_i32::__Cr_new_nullopt_t_c84d6(nullopt)
                ),
                V8_Fatal,
                c"!IsStaleReferenceStackSlot(move->source())"
            );
            // Copy the assessment to the destination.
            *map_b801::op_index(&raw mut (*this).map_for_moves_.base, dest) =
                (*__map_iterator_4a0f::op_arrow(&raw const it)).second;
        }
        let mut begin_3 = map_b801::begin(&raw mut (*this).map_for_moves_.base);
        let end_3 = map_b801::end(&raw mut (*this).map_for_moves_.base);
        while op_ne___map_iterator_4a0f_ref(begin_3, end_3) {
            let pair: *const pair_1e97 = __map_iterator_4a0f::op_deref(&raw const begin_3);
            Self::Drop_(this, (*pair).first);
            __map_iterator_4a0f::op_inc(&raw mut begin_3);
        }
        let mut begin_4 = map_b801::begin(&raw mut (*this).map_for_moves_.base);
        let end_4 = map_b801::end(&raw mut (*this).map_for_moves_.base);
        while op_ne___map_iterator_4a0f_ref(begin_4, end_4) {
            let pair: *const pair_1e97 = __map_iterator_4a0f::op_deref(&raw const begin_4);
            // Re-insert the existing key for the new assignment so that it has the
            // correct representation (which is ignored by the canonicalizing map
            // comparator).
            map_b801::insert(&raw mut (*this).map_.base, pair);
            __map_iterator_4a0f::op_inc(&raw mut begin_4);
        }
        map_b801::clear(&raw mut (*this).map_for_moves_.base);
    }

    pub unsafe fn DropRegisters(this: *mut Self) {
        let mut iterator = map_b801::begin(Self::map(this) as *mut map_b801);
        let end = map_b801::end(Self::map(this) as *mut map_b801);
        while op_ne___map_iterator_4a0f_ref(iterator, end) {
            let current = iterator;
            __map_iterator_4a0f::op_inc(&raw mut iterator);
            let op = (*__map_iterator_4a0f::op_arrow(&raw const current)).first;
            if InstructionOperand::IsAnyRegister(&raw const op) {
                map_b801::erase(Self::map(this) as *mut map_b801, current);
            }
        }
    }

    pub unsafe fn CheckReferenceMap(this: *mut Self, reference_map: *const ReferenceMap) {
        // First mark all existing reference stack spill slots as stale.
        let range_1: *mut ZoneMap_a9e2 = Self::map(this);
        let mut begin_1 = map_b801::begin(range_1 as *mut map_b801);
        let end_1 = map_b801::end(range_1 as *mut map_b801);
        while op_ne___map_iterator_4a0f_ref(begin_1, end_1) {
            let pair = *__map_iterator_4a0f::op_deref(&raw const begin_1);
            let mut op = pair.first;
            if InstructionOperand::IsStackSlot(&raw const op) {
                let loc_op =
                    LocationOperand::compiler_cast_InstructionOperand_ptr_5f266(&raw mut op) as *const LocationOperand;
                // Only mark arguments that are spill slots as stale, the reference map
                // doesn't track arguments or fixed stack slots, which are implicitly
                // tracked by the GC.
                if CanBeTaggedOrCompressedPointer((*loc_op).representation())
                    && (*loc_op).index() >= Self::spill_slot_delta(this)
                {
                    set_84e0::insert(Self::stale_ref_stack_slots(this) as *mut set_84e0, &raw const op);
                }
            }
            __map_iterator_4a0f::op_inc(&raw mut begin_1);
        }
        // Now remove any stack spill slots in the reference map from the list of
        // stale slots.
        let range_2: *const InstructionOperandVector = ReferenceMap::reference_operands(reference_map);
        for ref_map_operand in
            rt::values(InstructionOperandVector::begin_const(range_2), InstructionOperandVector::end_const(range_2))
        {
            if InstructionOperand::IsStackSlot(&raw const ref_map_operand) {
                let pair = map_b801::find(Self::map(this) as *mut map_b801, &raw const ref_map_operand);
                rt::check!(
                    op_ne___map_iterator_4a0f_ref(pair, map_b801::end(Self::map(this) as *mut map_b801)),
                    V8_Fatal,
                    c"pair != map().end()"
                );
                set_84e0::erase(
                    Self::stale_ref_stack_slots(this) as *mut set_84e0,
                    &raw const (*__map_iterator_4a0f::op_arrow(&raw const pair)).first,
                );
            }
        }
    }

    pub unsafe fn IsStaleReferenceStackSlot(
        this: *mut Self,
        mut op: InstructionOperand,
        mut vreg: optional_i32,
    ) -> bool {
        if !InstructionOperand::IsStackSlot(&raw const op) {
            return false;
        }
        if vreg.base.base.base.base.base.__Cr_has_value_const_aec2f()
            && !InstructionSequence::IsReference((*this).sequence_, *optional_i32::__Cr_op_deref_ddeea(&raw mut vreg))
        {
            return false;
        }
        let loc_op = LocationOperand::compiler_cast_InstructionOperand_ptr_5f266(&raw mut op) as *const LocationOperand;
        CanBeTaggedOrCompressedPointer((*loc_op).representation())
            && op_ne___tree_const_iterator_a023_ref(
                set_84e0::find(Self::stale_ref_stack_slots(this) as *mut set_84e0, &raw const op),
                set_84e0::end(Self::stale_ref_stack_slots(this) as *mut set_84e0),
            )
    }

    pub unsafe fn Print(this: *const Self) {
        rt::large!(os, StdoutStream);
        StdoutStream::ctor(os);
        let _os = rt::guard(os);
        let range_1: *const ZoneMap_a9e2 = Self::map_const(this);
        let mut begin_1 = map_b801::begin_const(range_1 as *const map_b801);
        let end_1 = map_b801::end_const(range_1 as *const map_b801);
        while op_ne___map_const_iterator_7a7e_ref(begin_1, end_1) {
            let pair: *const pair_1e97 = __map_const_iterator_7a7e::op_deref(&raw const begin_1);
            let op = (*pair).first;
            let assessment = (*pair).second as *const Assessment;
            // Use operator<< so we can write the assessment on the same
            // line.
            op_shl_char_traits_i8_i8_ptr(
                op_shl_InstructionOperand_ref(os as *mut ostream, &raw const op),
                c" : ".as_ptr(),
            );
            if Assessment::kind(assessment) as i32 == Final as i32 {
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"v".as_ptr()),
                    FinalAssessment::virtual_register(FinalAssessment::cast(assessment)),
                );
            } else {
                op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"P".as_ptr());
            }
            if op_ne___tree_const_iterator_a023_ref(
                set_84e0::find_const(Self::stale_ref_stack_slots_const(this) as *const set_84e0, &raw const op),
                set_84e0::end_const(Self::stale_ref_stack_slots_const(this) as *const set_84e0),
            ) {
                op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c" (stale reference)".as_ptr());
            }
            ostream::__Cr_op_shl_fn_54236(os as *mut ostream, Some(endl_i8_char_traits_i8));
            __map_const_iterator_7a7e::op_inc(&raw mut begin_1);
        }
        ostream::__Cr_op_shl_fn_54236(os as *mut ostream, Some(endl_i8_char_traits_i8));
    }
}

impl RegisterAllocatorVerifier {
    pub unsafe fn CreateForBlock(this: *mut Self, mut block: *const InstructionBlock) -> *mut BlockAssessments {
        let current_block_id = InstructionBlock::rpo_number(block);
        let ret_ = Zone::New_BlockAssessments_c362(
            Self::zone(this),
            &mut Self::zone(this),
            &mut Self::spill_slot_delta(this),
            &raw const (*this).sequence_,
        );
        if InstructionBlock::PredecessorCount(block) != 0 {
            if InstructionBlock::PredecessorCount(block) == 1
                && ZoneVector_PhiInstruction_ptr::empty(InstructionBlock::phis(block))
            {
                let prev_block = *map_RpoNumber_b94b::__Cr_op_index_RpoNumber_ref_d9301(
                    &raw mut (*this).assessments_.base,
                    ZoneVector_RpoNumber::op_index_const(InstructionBlock::predecessors_const(block), 0),
                ) as *const BlockAssessments;
                BlockAssessments::CopyFrom(ret_, prev_block);
            } else {
                let range_1: *const ZoneVector_RpoNumber = InstructionBlock::predecessors_const(block);
                for pred_id in
                    rt::values(ZoneVector_RpoNumber::begin_const(range_1), ZoneVector_RpoNumber::end_const(range_1))
                {
                    // For every operand coming from any of the predecessors, create an
                    // Unfinalized assessment.
                    let iterator = map_RpoNumber_b94b::find(&raw mut (*this).assessments_.base, &raw const pred_id);
                    if op_eq___map_iterator_8809_ref(
                        iterator,
                        map_RpoNumber_b94b::end(&raw mut (*this).assessments_.base),
                    ) {
                        rt::check!(pred_id.op_ge(current_block_id), V8_Fatal, c"pred_id >= current_block_id");
                        rt::check!(InstructionBlock::IsLoopHeader(block), V8_Fatal, c"block->IsLoopHeader()");
                        continue;
                    }
                    let pred_assessments =
                        (*__map_iterator_8809::op_arrow(&raw const iterator)).second as *const BlockAssessments;
                    rt::check!(!pred_assessments.is_null(), V8_Fatal, c"(pred_assessments) != nullptr");
                    BlockAssessments::UpdateMaxStackSlotWidth(
                        ret_,
                        BlockAssessments::max_stack_slot_width(pred_assessments),
                    );
                    let range_2: *const ZoneMap_a9e2 = BlockAssessments::map_const(pred_assessments);
                    let mut begin_2 = map_b801::begin_const(range_2 as *const map_b801);
                    let end_2 = map_b801::end_const(range_2 as *const map_b801);
                    while op_ne___map_const_iterator_7a7e_ref(begin_2, end_2) {
                        let pair = *__map_const_iterator_7a7e::op_deref(&raw const begin_2);
                        let mut operand = pair.first;
                        let existing = map_b801::find(BlockAssessments::map(ret_) as *mut map_b801, &raw const operand);
                        if op_eq___map_iterator_4a0f_ref(
                            existing,
                            map_b801::end(BlockAssessments::map(ret_) as *mut map_b801),
                        ) {
                            {
                                let mut t_3 = rt::room!(*mut Zone);
                                map_b801::insert_c6d9(BlockAssessments::map(ret_) as *mut map_b801, &mut {
                                    let a_2 = Zone::New_bd1c(
                                        Self::zone(this),
                                        {
                                            t_3 = Self::zone(this);
                                            &raw mut t_3
                                        },
                                        &raw mut block,
                                        &raw mut operand,
                                    );
                                    make_pair_b603(operand, a_2)
                                })
                            };
                        } else if InstructionOperand::IsAnyStackSlot(&raw const operand)
                            && LocationOperand::cast_InstructionOperand_ref(&raw const operand).NumStackSlots()
                                > LocationOperand::cast_InstructionOperand_ref(
                                    &raw const (*__map_iterator_4a0f::op_arrow(&raw const existing)).first,
                                )
                                .NumStackSlots()
                        {
                            let assessment = (*__map_iterator_4a0f::op_arrow(&raw const existing)).second;
                            map_b801::erase(BlockAssessments::map(ret_) as *mut map_b801, existing);
                            map_b801::insert_e72f(
                                BlockAssessments::map(ret_) as *mut map_b801,
                                &mut make_pair_8db0(operand, assessment),
                            );
                        }
                        __map_const_iterator_7a7e::op_inc(&raw mut begin_2);
                    }
                    // Any references stack slots that became stale in predecessors will be
                    // stale here.
                    set_84e0::insert_69cd(
                        BlockAssessments::stale_ref_stack_slots(ret_) as *mut set_84e0,
                        set_84e0::begin(
                            BlockAssessments::stale_ref_stack_slots_const(pred_assessments) as *const set_84e0
                        ),
                        set_84e0::end_const(
                            BlockAssessments::stale_ref_stack_slots_const(pred_assessments) as *const set_84e0
                        ),
                    );
                }
            }
        }
        ret_
    }

    pub unsafe fn ValidatePendingAssessment(
        this: *mut Self,
        block_id: RpoNumber,
        assessment: *mut PendingAssessment,
        virtual_register: i32,
    ) {
        if PendingAssessment::IsAliasOf(assessment, virtual_register) {
            return;
        }
        // When validating a pending assessment, it is possible some of the
        // assessments for the original operand (the one where the assessment was
        // created for first) are also pending. To avoid recursion, we use a work
        // list. To deal with cycles, we keep a set of seen nodes.
        let mut local_zone = rt::room!(Zone);
        Zone::ctor(&raw mut local_zone, Zone::allocator(Self::zone(this)), c"ValidatePendingAssessment".as_ptr());
        let _local_zone = rt::guard(&raw mut local_zone);
        let mut worklist = ZoneQueue_dbb9::new(&raw mut local_zone);
        let _worklist = rt::guard(&raw mut worklist);
        let mut seen = rt::room!(ZoneSet_RpoNumber);
        ZoneSet_RpoNumber::ctor(&raw mut seen, &raw mut local_zone);
        let _seen = rt::guard(&raw mut seen);
        queue_b848::push(
            &raw mut worklist.base,
            &mut pair_const_PendingAssessment_ptr_i32::new_PendingAssessment_ptr_i32_0(make_pair_337a(
                assessment,
                virtual_register,
            )),
        );
        set_RpoNumber_271b::insert(&raw mut seen.base, &raw const block_id);
        while !queue_b848::empty(&raw const worklist.base) {
            let work = *queue_b848::front(&raw mut worklist.base);
            let current_assessment = work.first;
            let current_virtual_register = work.second;
            let current_operand = PendingAssessment::operand(current_assessment);
            queue_b848::pop(&raw mut worklist.base);
            let origin = PendingAssessment::origin(current_assessment);
            rt::check!(
                InstructionBlock::PredecessorCount(origin) > 1
                    || !ZoneVector_PhiInstruction_ptr::empty(InstructionBlock::phis(origin)),
                V8_Fatal,
                c"origin->PredecessorCount() > 1 || !origin->phis().empty()"
            );
            // Check if the virtual register is a phi first, instead of relying on
            // the incoming assessments. In particular, this handles the case
            // v1 = phi v0 v0, which structurally is identical to v0 having been
            // defined at the top of a diamond, and arriving at the node joining the
            // diamond's branches.
            let mut phi: *const PhiInstruction = std::ptr::null::<PhiInstruction>();
            let range_1: *const ZoneVector_PhiInstruction_ptr = InstructionBlock::phis(origin);
            for at_1 in
                rt::each(ZoneVector_PhiInstruction_ptr::begin(range_1), ZoneVector_PhiInstruction_ptr::end(range_1))
            {
                let candidate = *at_1 as *const PhiInstruction;
                if PhiInstruction::virtual_register(candidate) == current_virtual_register {
                    phi = candidate;
                    break;
                }
            }
            let mut op_index: i32 = 0;
            let range_2: *const ZoneVector_RpoNumber = InstructionBlock::predecessors_const(origin);
            for pred in rt::values(ZoneVector_RpoNumber::begin_const(range_2), ZoneVector_RpoNumber::end_const(range_2))
            {
                let expected: i32 = if !phi.is_null() {
                    *IntVector::op_index_const(PhiInstruction::operands(phi), op_index as usize)
                } else {
                    current_virtual_register
                };
                op_index = op_index.wrapping_add(1);
                let pred_assignment = map_RpoNumber_b94b::find(&raw mut (*this).assessments_.base, &raw const pred);
                if op_eq___map_iterator_8809_ref(
                    pred_assignment,
                    map_RpoNumber_b94b::end(&raw mut (*this).assessments_.base),
                ) {
                    rt::check!(InstructionBlock::IsLoopHeader(origin), V8_Fatal, c"origin->IsLoopHeader()");
                    let mut parts = map_RpoNumber_a069::try_emplace(
                        &raw mut (*this).outstanding_assessments_.base,
                        &raw const pred,
                    );
                    let todo_iter: *mut __map_iterator_13f5 = get_0_3554(&raw mut parts);
                    let inserted: *mut bool = get_1_3c4c(&raw mut parts);
                    let set: *mut *mut RegisterAllocatorVerifier_DelayedAssessments =
                        &raw mut (*__map_iterator_13f5::op_arrow(todo_iter)).second;
                    if *inserted {
                        *set = Zone::New_DelayedAssessments_Zone_ptr(Self::zone(this), &mut Self::zone(this));
                    }
                    RegisterAllocatorVerifier_DelayedAssessments::AddDelayedAssessment(*set, current_operand, expected);
                    continue;
                }
                let pred_assessments =
                    (*__map_iterator_8809::op_arrow(&raw const pred_assignment)).second as *const BlockAssessments;
                let found_contribution = map_b801::find_const(
                    BlockAssessments::map_const(pred_assessments) as *const map_b801,
                    &raw const current_operand,
                );
                rt::check!(
                    op_ne___map_const_iterator_7a7e_ref(
                        found_contribution,
                        map_b801::end_const(BlockAssessments::map_const(pred_assessments) as *const map_b801)
                    ),
                    V8_Fatal,
                    c"found_contribution != pred_assessments->map().end()"
                );
                let contribution = (*__map_const_iterator_7a7e::op_arrow(&raw const found_contribution)).second;
                match Assessment::kind(contribution) {
                    Final => {
                        let _cmp = CmpEQImpl_i32_i32(
                            FinalAssessment::virtual_register(FinalAssessment::cast(contribution)),
                            expected,
                        );
                        rt::check!(
                            _cmp,
                            V8_Fatal,
                            c"FinalAssessment::cast(contribution)->virtual_register() == expected"
                        );
                    }
                    Pending => {
                        // This happens if we have a diamond feeding into another one, and
                        // the inner one never being used - other than for carrying the value.
                        let next = PendingAssessment::cast(contribution) as *const PendingAssessment;
                        let mut parts_2 = set_RpoNumber_271b::insert(&raw mut seen.base, &raw const pred);
                        let it: *mut __tree_const_iterator_RpoNumber_8633 = get_0_bde3(&raw mut parts_2);
                        let inserted: *mut bool = get_1_6ef1(&raw mut parts_2);
                        if *inserted {
                            queue_b848::push(
                                &raw mut worklist.base,
                                &mut pair_const_PendingAssessment_ptr_i32::new_f582(next, expected),
                            );
                        }
                        // Note that we do not want to finalize pending assessments at the
                        // beginning of a block - which is the information we'd have
                        // available here. This is because this operand may be reused to
                        // define duplicate phis.
                    }
                    _ => {}
                }
            }
        }
        PendingAssessment::AddAlias(assessment, virtual_register);
    }

    pub unsafe fn ValidateUse(
        this: *mut Self,
        block_id: RpoNumber,
        current_assessments: *mut BlockAssessments,
        op: InstructionOperand,
        virtual_register: i32,
    ) {
        let iterator = map_b801::find(BlockAssessments::map(current_assessments) as *mut map_b801, &raw const op);
        rt::check!(
            op_ne___map_iterator_4a0f_ref(
                iterator,
                map_b801::end(BlockAssessments::map(current_assessments) as *mut map_b801)
            ),
            V8_Fatal,
            c"iterator != current_assessments->map().end()"
        );
        let assessment = (*__map_iterator_4a0f::op_arrow(&raw const iterator)).second;
        rt::check!(
            !BlockAssessments::IsStaleReferenceStackSlot(
                current_assessments,
                op,
                optional_i32::__Cr_new_i32_ref_0_i32_ref_389_b1f9e(virtual_register)
            ),
            V8_Fatal,
            c"!current_assessments->IsStaleReferenceStackSlot(op, virtual_register)"
        );
        match Assessment::kind(assessment) {
            Final => {
                let _cmp = CmpEQImpl_i32_i32(
                    FinalAssessment::virtual_register(FinalAssessment::cast(assessment)),
                    virtual_register,
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"FinalAssessment::cast(assessment)->virtual_register() == virtual_register"
                );
            }
            Pending => {
                let pending = PendingAssessment::cast(assessment);
                Self::ValidatePendingAssessment(this, block_id, pending, virtual_register);
            }
            _ => {}
        }
    }

    pub unsafe fn VerifyGapMoves(this: *mut Self) {
        rt::check!(map_RpoNumber_b94b::empty(&raw const (*this).assessments_.base), V8_Fatal, c"assessments_.empty()");
        rt::check!(
            map_RpoNumber_a069::empty(&raw const (*this).outstanding_assessments_.base),
            V8_Fatal,
            c"outstanding_assessments_.empty()"
        );
        let block_count =
            ZoneVector_InstructionBlock_ptr::size(InstructionSequence::instruction_blocks(Self::sequence(this)));
        for block_index in 0..block_count {
            let block = *ZoneVector_InstructionBlock_ptr::op_index_const(
                InstructionSequence::instruction_blocks(Self::sequence(this)),
                block_index,
            ) as *const InstructionBlock;
            let block_assessments = Self::CreateForBlock(this, block);
            let mut instr_index = InstructionBlock::code_start(block);
            while instr_index < InstructionBlock::code_end(block) {
                let instr_constraint: *const RegisterAllocatorVerifier_InstructionConstraint =
                    ZoneVector_InstructionConstraint::op_index(&raw mut (*this).constraints_, instr_index as usize);
                let instr = (*instr_constraint).instruction_;
                BlockAssessments::PerformMoves(block_assessments, instr);
                let op_constraints =
                    (*instr_constraint).operand_constraints_ as *const RegisterAllocatorVerifier_OperandConstraint;
                let mut count: usize = 0;
                let mut i: usize = 0;
                while i < Instruction::InputCount(instr) {
                    'next: {
                        if (*op_constraints.add(count)).type_ as i32 == Self::kImmediate as i32 {
                            break 'next;
                        }
                        let virtual_register = (*op_constraints.add(count)).virtual_register_;
                        let op = *Instruction::InputAt_const(instr, i);
                        Self::ValidateUse(
                            this,
                            InstructionBlock::rpo_number(block),
                            block_assessments,
                            op,
                            virtual_register,
                        );
                    }
                    i = i.wrapping_add(1);
                    count = count.wrapping_add(1);
                }
                let mut i: usize = 0;
                while i < Instruction::TempCount(instr) {
                    BlockAssessments::Drop_(block_assessments, *Instruction::TempAt_const(instr, i));
                    i = i.wrapping_add(1);
                    count = count.wrapping_add(1);
                }
                if Instruction::IsCall(instr) {
                    BlockAssessments::DropRegisters(block_assessments);
                }
                if Instruction::HasReferenceMap(instr) {
                    BlockAssessments::CheckReferenceMap(block_assessments, Instruction::reference_map(instr));
                }
                let mut i: usize = 0;
                while i < Instruction::OutputCount(instr) {
                    let virtual_register = (*op_constraints.add(count)).virtual_register_;
                    BlockAssessments::AddDefinition(
                        block_assessments,
                        *Instruction::OutputAt_const(instr, i),
                        virtual_register,
                    );
                    if (*op_constraints.add(count)).type_ as i32 == Self::kRegisterAndSlot as i32 {
                        let reg_op = AllocatedOperand::compiler_cast_InstructionOperand_ptr_fcd24(
                            Instruction::OutputAt_const(instr, i),
                        );
                        let rep: MachineRepresentation = (*reg_op).base.representation();
                        let stack_op = AllocatedOperand::New(
                            Self::zone(this),
                            LocationOperand::STACK_SLOT,
                            rep,
                            (*op_constraints.add(i)).spilled_slot_,
                        ) as *const AllocatedOperand;
                        BlockAssessments::AddDefinition(block_assessments, (*stack_op).base.base, virtual_register);
                    }
                    i = i.wrapping_add(1);
                    count = count.wrapping_add(1);
                }
                instr_index = instr_index.wrapping_add(1);
            }
            // Now commit the assessments for this block. If there are any delayed
            // assessments, ValidatePendingAssessment should see this block, too.
            *map_RpoNumber_b94b::__Cr_op_index_RpoNumber_ref_69cb5(
                &raw mut (*this).assessments_.base,
                &mut InstructionBlock::rpo_number(block),
            ) = block_assessments;
            let todo_iter = map_RpoNumber_a069::find(
                &raw mut (*this).outstanding_assessments_.base,
                &InstructionBlock::rpo_number(block),
            );
            if op_eq___map_iterator_13f5_ref(
                todo_iter,
                map_RpoNumber_a069::end(&raw mut (*this).outstanding_assessments_.base),
            ) {
                continue;
            }
            let todo = (*__map_iterator_13f5::op_arrow(&raw const todo_iter)).second;
            let range_1: *const ZoneMap_a1d5 = RegisterAllocatorVerifier_DelayedAssessments::map(todo);
            let mut begin_1 = map_8042::begin(range_1 as *const map_8042);
            let end_1 = map_8042::end_const(range_1 as *const map_8042);
            while op_ne___map_const_iterator_cb7d_ref(begin_1, end_1) {
                let pair = *__map_const_iterator_cb7d::op_deref(&raw const begin_1);
                let op = pair.first;
                let vreg = pair.second;
                let found_op = map_b801::find(BlockAssessments::map(block_assessments) as *mut map_b801, &raw const op);
                rt::check!(
                    op_ne___map_iterator_4a0f_ref(
                        found_op,
                        map_b801::end(BlockAssessments::map(block_assessments) as *mut map_b801)
                    ),
                    V8_Fatal,
                    c"found_op != block_assessments->map().end()"
                );
                rt::check!(
                    !BlockAssessments::IsStaleReferenceStackSlot(
                        block_assessments,
                        op,
                        optional_i32::__Cr_new_i32_ref_0_i32_ref_389_b1f9e(vreg)
                    ),
                    V8_Fatal,
                    c"!block_assessments->IsStaleReferenceStackSlot(op, vreg)"
                );
                match Assessment::kind((*__map_iterator_4a0f::op_arrow(&raw const found_op)).second) {
                    Final => {
                        let _cmp = CmpEQImpl_i32_i32(
                            FinalAssessment::virtual_register(FinalAssessment::cast(
                                (*__map_iterator_4a0f::op_arrow(&raw const found_op)).second,
                            )),
                            vreg,
                        );
                        rt::check!(
                            _cmp,
                            V8_Fatal,
                            c"FinalAssessment::cast(found_op->second)->virtual_register() == vreg"
                        );
                    }
                    Pending => {
                        Self::ValidatePendingAssessment(
                            this,
                            InstructionBlock::rpo_number(block),
                            PendingAssessment::cast((*__map_iterator_4a0f::op_arrow(&raw const found_op)).second),
                            vreg,
                        );
                    }
                    _ => {}
                }
                __map_const_iterator_cb7d::op_inc(&raw mut begin_1);
            }
        }
    }
}

pub type AssessmentKind = u32;
pub const Final: AssessmentKind = 0;
pub const Pending: AssessmentKind = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Assessment {
    pub kind_: AssessmentKind,
}

impl Assessment {
    #[inline]
    pub unsafe fn kind(this: *const Self) -> AssessmentKind { (*this).kind_ }

    #[inline]
    pub unsafe fn new(kind: AssessmentKind) -> Self { Self { kind_: kind } }
}

// PendingAssessments are associated to operands coming from the multiple
// predecessors of a block. We only record the operand and the block, and
// will determine if the way the operand is defined (from the predecessors)
// matches a particular use. We allow more than one vreg association with
// an operand - this handles scenarios where multiple phis are
// defined with identical operands, and the move optimizer moved down the moves
// separating the 2 phis in the block defining them.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PendingAssessment {
    pub base: Assessment,
    pub origin_: *const InstructionBlock,
    pub operand_: InstructionOperand,
    pub aliases_: ZoneSet_i32,
}

impl PendingAssessment {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, origin: *const InstructionBlock, operand: InstructionOperand) {
        *(this as *mut Assessment) = Assessment::new(Pending);
        (*this).origin_ = origin;
        (*this).operand_ = operand;
        ZoneSet_i32::ctor(&raw mut (*this).aliases_, zone);
    }

    #[inline]
    pub unsafe fn cast(assessment: *mut Assessment) -> *mut Self {
        rt::check!(Assessment::kind(assessment) as i32 == Pending as i32, V8_Fatal, c"assessment->kind() == Pending");
        assessment as *mut Self
    }

    #[inline]
    pub unsafe fn origin(this: *const Self) -> *const InstructionBlock { (*this).origin_ }

    #[inline]
    pub unsafe fn operand(this: *const Self) -> InstructionOperand { (*this).operand_ }

    #[inline]
    pub unsafe fn IsAliasOf(this: *const Self, vreg: i32) -> bool {
        set_i32_less_i32_ZoneIntAllocator::count(&raw const (*this).aliases_.base, &raw const vreg) > 0
    }

    #[inline]
    pub unsafe fn AddAlias(this: *mut Self, vreg: i32) {
        set_i32_less_i32_ZoneIntAllocator::insert(&raw mut (*this).aliases_.base, &raw const vreg);
    }
}

// FinalAssessments are associated to operands that we know to be a certain
// virtual register.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalAssessment {
    pub base: Assessment,
    pub virtual_register_: i32,
}

impl FinalAssessment {
    #[inline]
    pub unsafe fn new(virtual_register: i32) -> Self {
        Self { base: Assessment::new(Final), virtual_register_: virtual_register }
    }

    #[inline]
    pub unsafe fn virtual_register(this: *const Self) -> i32 { (*this).virtual_register_ }

    #[inline]
    pub unsafe fn cast(assessment: *const Assessment) -> *const Self {
        rt::check!(Assessment::kind(assessment) as i32 == Final as i32, V8_Fatal, c"assessment->kind() == Final");
        assessment as *const Self
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandAsKeyLess {
    pub _empty: u8,
}

impl OperandAsKeyLess {
    #[inline]
    pub unsafe fn call(self, a: *const InstructionOperand, b: *const InstructionOperand) -> bool {
        InstructionOperand::CompareCanonicalized(a, b)
    }
}

// Assessments associated with a basic block.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockAssessments {
    pub map_: ZoneMap_a9e2,
    pub map_for_moves_: ZoneMap_a9e2,
    // TODOC(dmercadier): how do stack slots become stale exactly? What are the
    // implications of a stack slot being stale?
    pub stale_ref_stack_slots_: ZoneSet_9b87,
    pub spill_slot_delta_: i32,
    pub max_stack_slot_width_: i32,
    pub zone_: *mut Zone,
    pub sequence_: *const InstructionSequence,
}

#[cfg(feature = "unittests")]
impl rt::Destroy for BlockAssessments {
    #[inline(always)]
    unsafe fn destroy(this: *mut BlockAssessments) { BlockAssessments::dtor(this) }
}

impl BlockAssessments {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneSet_9b87::dtor(&raw mut (*this).stale_ref_stack_slots_);
        ZoneMap_a9e2::dtor(&raw mut (*this).map_for_moves_);
        ZoneMap_a9e2::dtor(&raw mut (*this).map_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, spill_slot_delta: i32, sequence: *const InstructionSequence) {
        ZoneMap_a9e2::ctor(&raw mut (*this).map_, zone);
        ZoneMap_a9e2::ctor(&raw mut (*this).map_for_moves_, zone);
        ZoneSet_9b87::ctor(&raw mut (*this).stale_ref_stack_slots_, zone);
        (*this).spill_slot_delta_ = spill_slot_delta;
        (*this).max_stack_slot_width_ = 1;
        (*this).zone_ = zone;
        (*this).sequence_ = sequence;
    }

    #[inline]
    pub unsafe fn Drop_(this: *mut Self, operand: InstructionOperand) {
        if InstructionOperand::IsAnyStackSlot(&raw const operand) {
            Self::DropInterferingStackSlots(this, operand);
            return;
        }
        map_b801::erase_InstructionOperand_ref(&raw mut (*this).map_.base, &raw const operand);
        set_84e0::erase(&raw mut (*this).stale_ref_stack_slots_.base, &raw const operand);
    }

    #[inline]
    pub unsafe fn AddDefinition(this: *mut Self, operand: InstructionOperand, mut virtual_register: i32) {
        if InstructionOperand::IsAnyStackSlot(&raw const operand) {
            Self::DropInterferingStackSlots(this, operand);
        } else {
            let existent = map_b801::find(&raw mut (*this).map_.base, &raw const operand);
            if op_ne___map_iterator_4a0f_ref(existent, map_b801::end(&raw mut (*this).map_.base)) {
                // Drop the assignment
                map_b801::erase(&raw mut (*this).map_.base, existent);
                // Destination operand is no longer a stale reference.
                set_84e0::erase(&raw mut (*this).stale_ref_stack_slots_.base, &raw const operand);
            }
        }
        let a_2 = Zone::New_FinalAssessment_i32_ref((*this).zone_, &raw mut virtual_register);
        map_b801::insert_6f00(&raw mut (*this).map_.base, &mut make_pair_8c7a(operand, a_2));
    }

    #[inline]
    pub unsafe fn CopyFrom(this: *mut Self, other: *const Self) {
        rt::check!(map_b801::empty(&raw const (*this).map_.base), V8_Fatal, c"map_.empty()");
        rt::check!(
            set_84e0::empty(&raw const (*this).stale_ref_stack_slots_.base),
            V8_Fatal,
            c"stale_ref_stack_slots_.empty()"
        );
        rt::check!(!other.is_null(), V8_Fatal, c"(other) != nullptr");
        map_b801::insert_c046(
            &raw mut (*this).map_.base,
            map_b801::begin_const(&raw const (*other).map_.base),
            map_b801::end_const(&raw const (*other).map_.base),
        );
        set_84e0::insert_69cd(
            &raw mut (*this).stale_ref_stack_slots_.base,
            set_84e0::begin(&raw const (*other).stale_ref_stack_slots_.base),
            set_84e0::end_const(&raw const (*other).stale_ref_stack_slots_.base),
        );
        (*this).max_stack_slot_width_ = (*other).max_stack_slot_width_;
    }

    #[inline]
    pub unsafe fn max_stack_slot_width(this: *const Self) -> i32 { (*this).max_stack_slot_width_ }

    #[inline]
    pub unsafe fn UpdateMaxStackSlotWidth(this: *mut Self, width: i32) {
        (*this).max_stack_slot_width_ = (*this).max_stack_slot_width_.max(width);
    }

    #[inline]
    pub unsafe fn map(this: *mut Self) -> *mut ZoneMap_a9e2 { &raw mut (*this).map_ }

    #[inline]
    pub unsafe fn map_const(this: *const Self) -> *const ZoneMap_a9e2 { &raw const (*this).map_ }

    #[inline]
    pub unsafe fn stale_ref_stack_slots(this: *mut Self) -> *mut ZoneSet_9b87 {
        &raw mut (*this).stale_ref_stack_slots_
    }

    #[inline]
    pub unsafe fn stale_ref_stack_slots_const(this: *const Self) -> *const ZoneSet_9b87 {
        &raw const (*this).stale_ref_stack_slots_
    }

    #[inline]
    pub unsafe fn spill_slot_delta(this: *const Self) -> i32 { (*this).spill_slot_delta_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorVerifier {
    pub zone_: *mut Zone,
    pub sequence_: *const InstructionSequence,
    pub constraints_: ZoneVector_InstructionConstraint,
    pub assessments_: ZoneMap_RpoNumber_BlockAssessments_ptr,
    pub outstanding_assessments_: ZoneMap_RpoNumber_DelayedAssessments_ptr,
    pub spill_slot_delta_: i32,
    // TODO(chromium:725559): remove after we understand this bug's root cause.
    pub caller_info_: *const i8,
}

pub type RegisterAllocatorVerifier_ConstraintType = u32;
impl RegisterAllocatorVerifier {
    pub const kConstant: RegisterAllocatorVerifier_ConstraintType = 0;
    pub const kImmediate: RegisterAllocatorVerifier_ConstraintType = 1;
    pub const kRegister: RegisterAllocatorVerifier_ConstraintType = 2;
    pub const kFixedRegister: RegisterAllocatorVerifier_ConstraintType = 3;
    pub const kFPRegister: RegisterAllocatorVerifier_ConstraintType = 4;
    pub const kFixedFPRegister: RegisterAllocatorVerifier_ConstraintType = 5;
    pub const kSlot: RegisterAllocatorVerifier_ConstraintType = 6;
    pub const kFixedSlot: RegisterAllocatorVerifier_ConstraintType = 7;
    pub const kRegisterOrSlot: RegisterAllocatorVerifier_ConstraintType = 8;
    pub const kRegisterOrSlotFP: RegisterAllocatorVerifier_ConstraintType = 9;
    pub const kRegisterOrSlotOrConstant: RegisterAllocatorVerifier_ConstraintType = 10;
    pub const kSameAsInput: RegisterAllocatorVerifier_ConstraintType = 11;
    pub const kRegisterAndSlot: RegisterAllocatorVerifier_ConstraintType = 12;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorVerifier_OperandConstraint {
    pub type_: RegisterAllocatorVerifier_ConstraintType,
    // Constant or immediate value, register code, slot index, or slot size
    // when relevant.
    pub value_: i32,
    pub spilled_slot_: i32,
    pub virtual_register_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorVerifier_InstructionConstraint {
    pub instruction_: *const Instruction,
    pub operand_constaints_size_: usize,
    pub operand_constraints_: *mut RegisterAllocatorVerifier_OperandConstraint,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorVerifier_DelayedAssessments {
    pub map_: ZoneMap_a1d5,
}

impl RegisterAllocatorVerifier_DelayedAssessments {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) { ZoneMap_a1d5::ctor(&raw mut (*this).map_, zone); }

    #[inline]
    pub unsafe fn map(this: *const Self) -> *const ZoneMap_a1d5 { &raw const (*this).map_ }

    #[inline]
    pub unsafe fn AddDelayedAssessment(this: *mut Self, op: InstructionOperand, vreg: i32) {
        let it = map_8042::find(&raw mut (*this).map_.base, &raw const op);
        if op_eq___map_iterator_6b02_ref(it, map_8042::end(&raw mut (*this).map_.base)) {
            map_8042::insert_pair_InstructionOperand_i32_0(
                &raw mut (*this).map_.base,
                &mut make_pair_InstructionOperand_ref_i32_ref(op, vreg),
            );
        } else {
            let _cmp = CmpEQImpl_i32_i32((*__map_iterator_6b02::op_arrow(&raw const it)).second, vreg);
            rt::check!(_cmp, V8_Fatal, c"it->second == vreg");
        }
    }
}

impl RegisterAllocatorVerifier {
    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }

    #[inline]
    pub unsafe fn sequence(this: *const Self) -> *const InstructionSequence { (*this).sequence_ }

    #[inline]
    pub unsafe fn constraints(this: *mut Self) -> *mut ZoneVector_InstructionConstraint {
        &raw mut (*this).constraints_
    }

    #[inline]
    pub unsafe fn spill_slot_delta(this: *const Self) -> i32 { (*this).spill_slot_delta_ }
}

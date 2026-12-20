// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/register-allocator-verifier.cc, src/compiler/backend/register-allocator-verifier.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_const_iterator_93dc, __tree_const_iterator_RpoNumber_8633,
    __tree_const_iterator_ad51, __tree_iterator_02cb, __tree_iterator_0e90, __tree_iterator_8fbc, __tree_iterator_a274,
    __tree_node_084e, __tree_node_2cbb, __tree_node_d317, __tree_node_d506,
};
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, __Cr_make_pair_T_T_525_9be21, pair};
use crate::lib::map::{
    __Cr_op_eq_T_T_414b9, __Cr_op_ne_T_T_02a41, __Cr_op_ne_T_T_c0603, __map_const_iterator, __map_iterator, map_8042,
    map_RpoNumber_a069, map_RpoNumber_b94b, map_b801,
};
use crate::lib::queue::queue_b848;
use crate::lib::set::{set_84e0, set_RpoNumber_271b, set_i32_less_i32_ZoneIntAllocator};
use crate::src::base::logging::{
    V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_904f3, base_CmpNEImpl_T_T_425_f2b8f,
};
use crate::src::codegen::machine_type::{CanBeTaggedOrCompressedPointer, ElementSizeLog2Of, machine_representation};
use crate::src::common::globals::kMinInt;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, ConstantOperand, ImmediateOperand, Instruction, InstructionBlock, InstructionOperand,
    InstructionSequence, Instruction_GapPosition, LocationOperand, MoveOperands, ParallelMove, PhiInstruction,
    ReferenceMap, RpoNumber, UnallocatedOperand, op_shl_InstructionOperand_ref,
};
use crate::src::compiler::frame::Frame;
use crate::src::copies::base::logging::{CmpLTImpl_i32_usize, CmpNEImpl_i32_i32};
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneMap_RpoNumber_BlockAssessments_ptr, ZoneMap_RpoNumber_DelayedAssessments_ptr, ZoneMap_a1d5, ZoneMap_a9e2,
    ZoneQueue_dbb9, ZoneSet_9b87, ZoneSet_RpoNumber, ZoneSet_i32, ZoneVector,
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
            for at_1 in rt::each(
                ZoneVector::<*mut MoveOperands>::begin_const(moves as *const ZoneVector<*mut MoveOperands>),
                ZoneVector::<*mut MoveOperands>::end_const(moves as *const ZoneVector<*mut MoveOperands>),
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
        (*this).constraints_ = ZoneVector::<RegisterAllocatorVerifier_InstructionConstraint>::new(zone);
        ZoneMap_RpoNumber_BlockAssessments_ptr::ctor(&raw mut (*this).assessments_, zone);
        ZoneMap_RpoNumber_DelayedAssessments_ptr::ctor(&raw mut (*this).outstanding_assessments_, zone);
        (*this).spill_slot_delta_ = Frame::GetTotalFrameSlotCount(frame).wrapping_sub(Frame::GetSpillSlotCount(frame));
        (*this).caller_info_ = std::ptr::null::<i8>();
        ZoneVector::<RegisterAllocatorVerifier_InstructionConstraint>::internal_reserve_usize_5e1d3(
            &raw mut (*this).constraints_,
            ZoneVector::<*mut Instruction>::size(InstructionSequence::instructions(sequence)),
        );
        // TODO(dcarney): model unique constraints.
        // Construct OperandConstraints for all InstructionOperands, eliminating
        // kSameAsInput along the way.
        let range_1 = InstructionSequence::instructions(sequence);
        for at_1 in rt::each(
            ZoneVector::<*mut Instruction>::begin_const(range_1),
            ZoneVector::<*mut Instruction>::end_const(range_1),
        ) {
            let instr = *at_1 as *const Instruction;
            // All gaps should be totally unallocated at this point.
            VerifyEmptyGaps(instr);
            let operand_count = OperandCount(instr);
            let op_constraints =
                Zone::AllocateArray::<RegisterAllocatorVerifier_OperandConstraint>(zone, operand_count);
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
                if (*op_constraints.add(count)).type_ == Self::kSameAsInput {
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
            ZoneVector::<RegisterAllocatorVerifier_InstructionConstraint>::internal_push_back_T_8c5cf(
                Self::constraints(this),
                &raw const instr_constraint,
            );
        }
    }

    pub unsafe fn VerifyInput(constraint: *const RegisterAllocatorVerifier_OperandConstraint) {
        let _cmp = base_CmpNEImpl_T_T_425_f2b8f(Self::kSameAsInput, (*constraint).type_);
        rt::check!(_cmp, V8_Fatal, c"kSameAsInput != constraint.type_");
        if (*constraint).type_ != Self::kImmediate {
            let _cmp = CmpNEImpl_i32_i32(InstructionOperand::kInvalidVirtualRegister, (*constraint).virtual_register_);
            rt::check!(_cmp, V8_Fatal, c"InstructionOperand::kInvalidVirtualRegister != constraint.virtual_register_");
        }
    }

    pub unsafe fn VerifyTemp(constraint: *const RegisterAllocatorVerifier_OperandConstraint) {
        let _cmp = base_CmpNEImpl_T_T_425_f2b8f(Self::kSameAsInput, (*constraint).type_);
        rt::check!(_cmp, V8_Fatal, c"kSameAsInput != constraint.type_");
        let _cmp = base_CmpNEImpl_T_T_425_f2b8f(Self::kImmediate, (*constraint).type_);
        rt::check!(_cmp, V8_Fatal, c"kImmediate != constraint.type_");
        let _cmp = base_CmpNEImpl_T_T_425_f2b8f(Self::kConstant, (*constraint).type_);
        rt::check!(_cmp, V8_Fatal, c"kConstant != constraint.type_");
    }

    pub unsafe fn VerifyOutput(constraint: *const RegisterAllocatorVerifier_OperandConstraint) {
        let _cmp = base_CmpNEImpl_T_T_425_f2b8f(Self::kImmediate, (*constraint).type_);
        rt::check!(_cmp, V8_Fatal, c"kImmediate != constraint.type_");
        let _cmp = CmpNEImpl_i32_i32(InstructionOperand::kInvalidVirtualRegister, (*constraint).virtual_register_);
        rt::check!(_cmp, V8_Fatal, c"InstructionOperand::kInvalidVirtualRegister != constraint.virtual_register_");
    }

    pub unsafe fn VerifyAssignment(this: *mut Self, caller_info: *const i8) {
        (*this).caller_info_ = caller_info;
        rt::check!(
            ZoneVector::<*mut Instruction>::size(InstructionSequence::instructions(Self::sequence(this)))
                == ZoneVector::<RegisterAllocatorVerifier_InstructionConstraint>::size(Self::constraints(this)),
            V8_Fatal,
            c"sequence()->instructions().size() == constraints()->size()"
        );
        let mut instr_it = InstructionSequence::begin(Self::sequence(this));
        let range_1 = Self::constraints(this);
        for instr_constraint in rt::each(
            ZoneVector::<RegisterAllocatorVerifier_InstructionConstraint>::begin(range_1),
            ZoneVector::<RegisterAllocatorVerifier_InstructionConstraint>::end(range_1),
        ) {
            let instr = (*instr_constraint).instruction_;
            // All gaps should be totally allocated at this point.
            VerifyAllocatedGaps(instr, (*this).caller_info_);
            let operand_count = (*instr_constraint).operand_constaints_size_;
            let op_constraints =
                (*instr_constraint).operand_constraints_ as *const RegisterAllocatorVerifier_OperandConstraint;
            let _cmp = base_CmpEQImpl_T_T_424_904f3::<Instruction>(instr, *instr_it);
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
            let vreg = (*unallocated).virtual_register();
            (*constraint).virtual_register_ = vreg;
            if (*unallocated).basic_policy() == UnallocatedOperand::FIXED_SLOT {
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
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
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
                let _cmp = base_CmpEQImpl_T_T_424_52daf(value, (*constraint).value_);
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
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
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
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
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
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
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
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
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
        let num_slots = loc.NumStackSlots();
        (*this).max_stack_slot_width_ = (*this).max_stack_slot_width_.max(num_slots);
        let index = loc.index();
        map_b801::erase_InstructionOperand_ref(&raw mut (*this).map_.base, &raw const op);
        set_84e0::erase_InstructionOperand_ref(&raw mut (*this).stale_ref_stack_slots_.base, &raw const op);
        // Erase any stack slots at lower indices covered by `op`.
        for i in index.wrapping_sub(num_slots).wrapping_add(1)..index {
            let probe = AllocatedOperand::new(LocationOperand::STACK_SLOT, machine_representation::kWord32, i);
            map_b801::erase_InstructionOperand_ref(&raw mut (*this).map_.base, &raw const probe.base.base);
            set_84e0::erase_InstructionOperand_ref(
                &raw mut (*this).stale_ref_stack_slots_.base,
                &raw const probe.base.base,
            );
        }
        // Erase any wider stack slots anchored at higher indices that overlap `op`.
        let mut i = index.wrapping_add(1);
        while i < index.wrapping_add((*this).max_stack_slot_width_) {
            let probe = AllocatedOperand::new(LocationOperand::STACK_SLOT, machine_representation::kWord32, i);
            let it = map_b801::find_InstructionOperand_ref(&raw mut (*this).map_.base, &raw const probe.base.base);
            if __Cr_op_ne_T_T_c0603::<InstructionOperand, *mut Assessment, __tree_node_084e>(
                it,
                map_b801::end(&raw mut (*this).map_.base),
            ) && InstructionOperand::InterferesWith(
                &raw const (*__map_iterator::<__tree_iterator_02cb>::__Cr_op_arrow_const_f7497(&raw const it)).first,
                &raw const op,
            ) {
                set_84e0::erase_InstructionOperand_ref(
                    &raw mut (*this).stale_ref_stack_slots_.base,
                    &raw const (*__map_iterator::<__tree_iterator_02cb>::__Cr_op_arrow_const_f7497(&raw const it))
                        .first,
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
        let mut has_complex_dest = false;
        for move_ in rt::values(
            ZoneVector::<*mut MoveOperands>::begin_const(moves as *const ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end_const(moves as *const ZoneVector<*mut MoveOperands>),
        ) {
            if MoveOperands::IsEliminated(move_) || MoveOperands::IsRedundant(move_) {
                continue;
            }
            let it = map_b801::find_InstructionOperand_ref(&raw mut (*this).map_.base, MoveOperands::source(move_));
            // The RHS of a parallel move should have been already assessed.
            rt::check!(
                __Cr_op_ne_T_T_c0603::<InstructionOperand, *mut Assessment, __tree_node_084e>(
                    it,
                    map_b801::end(&raw mut (*this).map_.base)
                ),
                V8_Fatal,
                c"it != map_.end()"
            );
            // The LHS of a parallel move should not have been assigned in this
            // parallel move, nor interfere with any other destination in this parallel
            // move.
            let dest = MoveOperands::destination(move_) as *const InstructionOperand;
            rt::check!(
                __Cr_op_eq_T_T_414b9::<InstructionOperand, *mut Assessment, __tree_node_084e>(
                    map_b801::find_InstructionOperand_ref(&raw mut (*this).map_for_moves_.base, dest),
                    map_b801::end(&raw mut (*this).map_for_moves_.base)
                ),
                V8_Fatal,
                c"map_for_moves_.find(dest) == map_for_moves_.end()"
            );
            has_complex_dest = has_complex_dest || InstructionOperand::HasComplexAliasing(dest);
            if has_complex_dest {
                let mut begin_2 = map_b801::begin(&raw mut (*this).map_for_moves_.base);
                let end_2 = map_b801::end(&raw mut (*this).map_for_moves_.base);
                while __Cr_op_ne_T_T_c0603::<InstructionOperand, *mut Assessment, __tree_node_084e>(begin_2, end_2) {
                    let prev = __map_iterator::<__tree_iterator_02cb>::__Cr_op_deref_const_c8ca7(&raw const begin_2)
                        as *const pair<InstructionOperand, *mut Assessment>;
                    rt::check!(
                        !InstructionOperand::InterferesWith(&raw const (*prev).first, dest),
                        V8_Fatal,
                        c"!prev.first.InterferesWith(dest)"
                    );
                    __map_iterator::<__tree_iterator_02cb>::op_inc(&raw mut begin_2);
                }
            }
            // The RHS of a parallel move should not be a stale reference.
            rt::check!(
                !Self::IsStaleReferenceStackSlot(
                    this,
                    *MoveOperands::source(move_),
                    __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt)
                ),
                V8_Fatal,
                c"!IsStaleReferenceStackSlot(move->source())"
            );
            // Copy the assessment to the destination.
            *map_b801::op_index_InstructionOperand_ref(&raw mut (*this).map_for_moves_.base, dest) =
                (*__map_iterator::<__tree_iterator_02cb>::__Cr_op_arrow_const_f7497(&raw const it)).second;
        }
        let mut begin_3 = map_b801::begin(&raw mut (*this).map_for_moves_.base);
        let end_3 = map_b801::end(&raw mut (*this).map_for_moves_.base);
        while __Cr_op_ne_T_T_c0603::<InstructionOperand, *mut Assessment, __tree_node_084e>(begin_3, end_3) {
            let pair = __map_iterator::<__tree_iterator_02cb>::__Cr_op_deref_const_c8ca7(&raw const begin_3)
                as *const pair<InstructionOperand, *mut Assessment>;
            Self::Drop_(this, (*pair).first);
            __map_iterator::<__tree_iterator_02cb>::op_inc(&raw mut begin_3);
        }
        let mut begin_4 = map_b801::begin(&raw mut (*this).map_for_moves_.base);
        let end_4 = map_b801::end(&raw mut (*this).map_for_moves_.base);
        while __Cr_op_ne_T_T_c0603::<InstructionOperand, *mut Assessment, __tree_node_084e>(begin_4, end_4) {
            let pair = __map_iterator::<__tree_iterator_02cb>::__Cr_op_deref_const_c8ca7(&raw const begin_4)
                as *const pair<InstructionOperand, *mut Assessment>;
            // Re-insert the existing key for the new assignment so that it has the
            // correct representation (which is ignored by the canonicalizing map
            // comparator).
            map_b801::insert_pair_1e97_ref(&raw mut (*this).map_.base, pair);
            __map_iterator::<__tree_iterator_02cb>::op_inc(&raw mut begin_4);
        }
        map_b801::clear(&raw mut (*this).map_for_moves_.base);
    }

    pub unsafe fn DropRegisters(this: *mut Self) {
        let mut iterator = map_b801::begin(Self::map(this) as *mut map_b801);
        let end = map_b801::end(Self::map(this) as *mut map_b801);
        while __Cr_op_ne_T_T_c0603::<InstructionOperand, *mut Assessment, __tree_node_084e>(iterator, end) {
            let current = iterator;
            __map_iterator::<__tree_iterator_02cb>::op_inc(&raw mut iterator);
            let op = (*__map_iterator::<__tree_iterator_02cb>::__Cr_op_arrow_const_f7497(&raw const current)).first;
            if InstructionOperand::IsAnyRegister(&raw const op) {
                map_b801::erase(Self::map(this) as *mut map_b801, current);
            }
        }
    }

    pub unsafe fn CheckReferenceMap(this: *mut Self, reference_map: *const ReferenceMap) {
        // First mark all existing reference stack spill slots as stale.
        let range_1 = Self::map(this);
        let mut begin_1 = map_b801::begin(range_1 as *mut map_b801);
        let end_1 = map_b801::end(range_1 as *mut map_b801);
        while __Cr_op_ne_T_T_c0603::<InstructionOperand, *mut Assessment, __tree_node_084e>(begin_1, end_1) {
            let pair = *__map_iterator::<__tree_iterator_02cb>::__Cr_op_deref_const_c8ca7(&raw const begin_1);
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
                    set_84e0::__Cr_insert_InstructionOperand_ref_de166(
                        Self::stale_ref_stack_slots(this) as *mut set_84e0,
                        &raw const op,
                    );
                }
            }
            __map_iterator::<__tree_iterator_02cb>::op_inc(&raw mut begin_1);
        }
        // Now remove any stack spill slots in the reference map from the list of
        // stale slots.
        let range_2 = ReferenceMap::reference_operands(reference_map);
        for ref_map_operand in rt::values(
            ZoneVector::<InstructionOperand>::begin_const(range_2),
            ZoneVector::<InstructionOperand>::end_const(range_2),
        ) {
            if InstructionOperand::IsStackSlot(&raw const ref_map_operand) {
                let pair =
                    map_b801::find_InstructionOperand_ref(Self::map(this) as *mut map_b801, &raw const ref_map_operand);
                rt::check!(
                    __Cr_op_ne_T_T_c0603::<InstructionOperand, *mut Assessment, __tree_node_084e>(
                        pair,
                        map_b801::end(Self::map(this) as *mut map_b801)
                    ),
                    V8_Fatal,
                    c"pair != map().end()"
                );
                set_84e0::erase_InstructionOperand_ref(
                    Self::stale_ref_stack_slots(this) as *mut set_84e0,
                    &raw const (*__map_iterator::<__tree_iterator_02cb>::__Cr_op_arrow_const_f7497(&raw const pair))
                        .first,
                );
            }
        }
    }

    pub unsafe fn IsStaleReferenceStackSlot(
        this: *mut Self,
        mut op: InstructionOperand,
        mut vreg: __Cr_optional_15d95<i32>,
    ) -> bool {
        if !InstructionOperand::IsStackSlot(&raw const op) {
            return false;
        }
        if vreg.base.base.base.base.base.__Cr_has_value_const_bef97()
            && !InstructionSequence::IsReference(
                (*this).sequence_,
                *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut vreg),
            )
        {
            return false;
        }
        let loc_op = LocationOperand::compiler_cast_InstructionOperand_ptr_5f266(&raw mut op) as *const LocationOperand;
        CanBeTaggedOrCompressedPointer((*loc_op).representation())
            && __Cr_op_ne_T_T_76893::<InstructionOperand, __Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>>(
                set_84e0::__Cr_find_InstructionOperand_ref_b0586(
                    Self::stale_ref_stack_slots(this) as *mut set_84e0,
                    &raw const op,
                ),
                set_84e0::__Cr_end_fab3b::<__Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>>(
                    Self::stale_ref_stack_slots(this) as *mut set_84e0,
                ),
            )
    }

    pub unsafe fn Print(this: *const Self) {
        rt::local!(os, StdoutStream);
        StdoutStream::ctor(os);
        let _os = rt::guard(os);
        let range_1 = Self::map_const(this);
        let mut begin_1 = map_b801::begin_const(range_1 as *const map_b801);
        let end_1 = map_b801::end_const(range_1 as *const map_b801);
        while __Cr_op_ne_T_T_02a41::<InstructionOperand, *mut Assessment, __tree_node_084e>(begin_1, end_1) {
            let pair =
                __map_const_iterator::<__tree_const_iterator_ad51>::__Cr_op_deref_const_ff0ab(&raw const begin_1);
            let op = (*pair).first;
            let assessment = (*pair).second as *const Assessment;
            // Use operator<< so we can write the assessment on the same
            // line.
            op_shl_char_traits_i8_i8_ptr(
                op_shl_InstructionOperand_ref(os as *mut ostream, &raw const op),
                c" : ".as_ptr(),
            );
            if Assessment::kind(assessment) == Final {
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"v".as_ptr()),
                    FinalAssessment::virtual_register(FinalAssessment::cast(assessment)),
                );
            } else {
                op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"P".as_ptr());
            }
            if __Cr_op_ne_T_T_76893::<InstructionOperand, __Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>>(
                set_84e0::find_InstructionOperand_ref_const(
                    Self::stale_ref_stack_slots_const(this) as *const set_84e0,
                    &raw const op,
                ),
                set_84e0::__Cr_end_const_c1a97(Self::stale_ref_stack_slots_const(this) as *const set_84e0),
            ) {
                op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c" (stale reference)".as_ptr());
            }
            ostream::__Cr_op_shl_fn_54236(os as *mut ostream, Some(endl_i8_char_traits_i8));
            __map_const_iterator::<__tree_const_iterator_ad51>::op_inc(&raw mut begin_1);
        }
        ostream::__Cr_op_shl_fn_54236(os as *mut ostream, Some(endl_i8_char_traits_i8));
    }
}

impl RegisterAllocatorVerifier {
    pub unsafe fn CreateForBlock(this: *mut Self, block: *const InstructionBlock) -> *mut BlockAssessments {
        let current_block_id = InstructionBlock::rpo_number(block);
        let ret_ = Zone::New_BlockAssessments(
            Self::zone(this),
            Self::zone(this),
            Self::spill_slot_delta(this),
            (*this).sequence_,
        );
        if InstructionBlock::PredecessorCount(block) == 0 {
            // TODO(mtrofin): the following check should hold, however, in certain
            // unit tests it is invalidated by the last block. Investigate and
            // normalize the CFG.
            // CHECK_EQ(0, current_block_id.ToInt());
            // The phi size test below is because we can, technically, have phi
            // instructions with one argument. Some tests expose that, too.
        } else if InstructionBlock::PredecessorCount(block) == 1
            && ZoneVector::<*mut PhiInstruction>::empty(InstructionBlock::phis(block))
        {
            let prev_block = *map_RpoNumber_b94b::__Cr_op_index_RpoNumber_ref_d9301(
                &raw mut (*this).assessments_.base,
                ZoneVector::<RpoNumber>::op_index_const(InstructionBlock::predecessors_const(block), 0),
            ) as *const BlockAssessments;
            BlockAssessments::CopyFrom(ret_, prev_block);
        } else {
            let range_1 = InstructionBlock::predecessors_const(block);
            for pred_id in
                rt::values(ZoneVector::<RpoNumber>::begin_const(range_1), ZoneVector::<RpoNumber>::end_const(range_1))
            {
                // For every operand coming from any of the predecessors, create an
                // Unfinalized assessment.
                let iterator =
                    map_RpoNumber_b94b::find_RpoNumber_ref(&raw mut (*this).assessments_.base, &raw const pred_id);
                if __Cr_op_eq_T_T_414b9::<RpoNumber, *mut BlockAssessments, __tree_node_d317>(
                    iterator,
                    map_RpoNumber_b94b::end(&raw mut (*this).assessments_.base),
                ) {
                    // This block is the head of a loop, and this predecessor is the
                    // loopback
                    // arc.
                    // Validate this is a loop case, otherwise the CFG is malformed.
                    rt::check!(pred_id.op_ge(current_block_id), V8_Fatal, c"pred_id >= current_block_id");
                    rt::check!(InstructionBlock::IsLoopHeader(block), V8_Fatal, c"block->IsLoopHeader()");
                    continue;
                }
                let pred_assessments =
                    (*__map_iterator::<__tree_iterator_0e90>::__Cr_op_arrow_const_f7497(&raw const iterator)).second
                        as *const BlockAssessments;
                rt::check!(!pred_assessments.is_null(), V8_Fatal, c"(pred_assessments) != nullptr");
                BlockAssessments::UpdateMaxStackSlotWidth(
                    ret_,
                    BlockAssessments::max_stack_slot_width(pred_assessments),
                );
                let range_2 = BlockAssessments::map_const(pred_assessments);
                let mut begin_2 = map_b801::begin_const(range_2 as *const map_b801);
                let end_2 = map_b801::end_const(range_2 as *const map_b801);
                while __Cr_op_ne_T_T_02a41::<InstructionOperand, *mut Assessment, __tree_node_084e>(begin_2, end_2) {
                    let pair = *__map_const_iterator::<__tree_const_iterator_ad51>::__Cr_op_deref_const_ff0ab(
                        &raw const begin_2,
                    );
                    let operand = pair.first;
                    let existing = map_b801::find_InstructionOperand_ref(
                        BlockAssessments::map(ret_) as *mut map_b801,
                        &raw const operand,
                    );
                    if __Cr_op_eq_T_T_414b9::<InstructionOperand, *mut Assessment, __tree_node_084e>(
                        existing,
                        map_b801::end(BlockAssessments::map(ret_) as *mut map_b801),
                    ) {
                        map_b801::__Cr_insert_T_1195_76947::<PendingAssessment>(
                            BlockAssessments::map(ret_) as *mut map_b801,
                            &mut {
                                let a_2 =
                                    Zone::New_PendingAssessment(Self::zone(this), Self::zone(this), block, operand);
                                __Cr_make_pair_T_T_525_9be21::<InstructionOperand, *mut PendingAssessment>(operand, a_2)
                            },
                        );
                    } else if InstructionOperand::IsAnyStackSlot(&raw const operand)
                        && LocationOperand::cast_InstructionOperand_ref(&raw const operand).NumStackSlots()
                            > LocationOperand::cast_InstructionOperand_ref(
                                &raw const (*__map_iterator::<__tree_iterator_02cb>::__Cr_op_arrow_const_f7497(
                                    &raw const existing,
                                ))
                                .first,
                            )
                            .NumStackSlots()
                    {
                        let assessment =
                            (*__map_iterator::<__tree_iterator_02cb>::__Cr_op_arrow_const_f7497(&raw const existing))
                                .second;
                        map_b801::erase(BlockAssessments::map(ret_) as *mut map_b801, existing);
                        map_b801::__Cr_insert_T_1195_81057(
                            BlockAssessments::map(ret_) as *mut map_b801,
                            &mut __Cr_make_pair_T_T_525_9be21::<InstructionOperand, *mut Assessment>(
                                operand, assessment,
                            ),
                        );
                    }
                    __map_const_iterator::<__tree_const_iterator_ad51>::op_inc(&raw mut begin_2);
                }
                // Any references stack slots that became stale in predecessors will be
                // stale here.
                set_84e0::insert_69cd(
                    BlockAssessments::stale_ref_stack_slots(ret_) as *mut set_84e0,
                    set_84e0::__Cr_begin_const_02dad(
                        BlockAssessments::stale_ref_stack_slots_const(pred_assessments) as *const set_84e0
                    ),
                    set_84e0::__Cr_end_const_c1a97(
                        BlockAssessments::stale_ref_stack_slots_const(pred_assessments) as *const set_84e0
                    ),
                );
            }
        }
        ret_
    }

    /// Prove that this operand is an alias of this virtual register in the given
    /// block. Update the assessment if that's the case.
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
        rt::local!(local_zone, Zone);
        Zone::ctor(local_zone, Zone::allocator(Self::zone(this)), c"ValidatePendingAssessment".as_ptr());
        let _local_zone = rt::guard(local_zone);
        let mut worklist = ZoneQueue_dbb9::new(local_zone);
        let _worklist = rt::guard(&raw mut worklist);
        rt::local!(seen, ZoneSet_RpoNumber);
        ZoneSet_RpoNumber::ctor(seen, local_zone);
        let _seen = rt::guard(seen);
        queue_b848::__Cr_push_T_69f69::<32>(
            &raw mut worklist.base,
            &mut pair::<*const PendingAssessment, i32>::new_PendingAssessment_ptr_i32_0(
                __Cr_make_pair_T_T_525_9be21::<*mut PendingAssessment, i32>(assessment, virtual_register),
            ),
        );
        set_RpoNumber_271b::__Cr_insert_RpoNumber_ref_6a5ab(seen as *mut set_RpoNumber_271b, &raw const block_id);
        while !queue_b848::__Cr_empty_const_58325(&raw const worklist.base) {
            let work = *queue_b848::__Cr_front_c336d::<32>(&raw mut worklist.base);
            let current_assessment = work.first;
            let current_virtual_register = work.second;
            let current_operand = PendingAssessment::operand(current_assessment);
            queue_b848::__Cr_pop_d05ad::<32>(&raw mut worklist.base);
            let origin = PendingAssessment::origin(current_assessment);
            rt::check!(
                InstructionBlock::PredecessorCount(origin) > 1
                    || !ZoneVector::<*mut PhiInstruction>::empty(InstructionBlock::phis(origin)),
                V8_Fatal,
                c"origin->PredecessorCount() > 1 || !origin->phis().empty()"
            );
            // Check if the virtual register is a phi first, instead of relying on
            // the incoming assessments. In particular, this handles the case
            // v1 = phi v0 v0, which structurally is identical to v0 having been
            // defined at the top of a diamond, and arriving at the node joining the
            // diamond's branches.
            let mut phi: *const PhiInstruction = std::ptr::null::<PhiInstruction>();
            let range_1 = InstructionBlock::phis(origin);
            for at_1 in rt::each(
                ZoneVector::<*mut PhiInstruction>::begin_const(range_1),
                ZoneVector::<*mut PhiInstruction>::end_const(range_1),
            ) {
                let candidate = *at_1 as *const PhiInstruction;
                if PhiInstruction::virtual_register(candidate) == current_virtual_register {
                    phi = candidate;
                    break;
                }
            }
            let mut op_index: i32 = 0;
            let range_2 = InstructionBlock::predecessors_const(origin);
            for pred in
                rt::values(ZoneVector::<RpoNumber>::begin_const(range_2), ZoneVector::<RpoNumber>::end_const(range_2))
            {
                let expected: i32 = if !phi.is_null() {
                    *ZoneVector::<i32>::op_index_const(PhiInstruction::operands(phi), op_index as usize)
                } else {
                    current_virtual_register
                };
                op_index = op_index.wrapping_add(1);
                let pred_assignment =
                    map_RpoNumber_b94b::find_RpoNumber_ref(&raw mut (*this).assessments_.base, &raw const pred);
                if __Cr_op_eq_T_T_414b9::<RpoNumber, *mut BlockAssessments, __tree_node_d317>(
                    pred_assignment,
                    map_RpoNumber_b94b::end(&raw mut (*this).assessments_.base),
                ) {
                    rt::check!(InstructionBlock::IsLoopHeader(origin), V8_Fatal, c"origin->IsLoopHeader()");
                    let mut parts = map_RpoNumber_a069::try_emplace(
                        &raw mut (*this).outstanding_assessments_.base,
                        &raw const pred,
                    );
                    let todo_iter = __Cr_get_T_610_8d36b::<__map_iterator<__tree_iterator_a274>, bool>(&raw mut parts);
                    let inserted = __Cr_get_T_610_04e97::<__map_iterator<__tree_iterator_a274>, bool>(&raw mut parts);
                    let set =
                        &raw mut (*__map_iterator::<__tree_iterator_a274>::__Cr_op_arrow_const_f7497(todo_iter)).second;
                    if *inserted {
                        *set = Zone::New_DelayedAssessments(Self::zone(this), Self::zone(this));
                    }
                    RegisterAllocatorVerifier_DelayedAssessments::AddDelayedAssessment(*set, current_operand, expected);
                    continue;
                }
                let pred_assessments =
                    (*__map_iterator::<__tree_iterator_0e90>::__Cr_op_arrow_const_f7497(&raw const pred_assignment))
                        .second as *const BlockAssessments;
                let found_contribution = map_b801::find_InstructionOperand_ref_const(
                    BlockAssessments::map_const(pred_assessments) as *const map_b801,
                    &raw const current_operand,
                );
                rt::check!(
                    __Cr_op_ne_T_T_02a41::<InstructionOperand, *mut Assessment, __tree_node_084e>(
                        found_contribution,
                        map_b801::end_const(BlockAssessments::map_const(pred_assessments) as *const map_b801)
                    ),
                    V8_Fatal,
                    c"found_contribution != pred_assessments->map().end()"
                );
                let contribution = (*__map_const_iterator::<__tree_const_iterator_ad51>::__Cr_op_arrow_const_d574b(
                    &raw const found_contribution,
                ))
                .second;
                match Assessment::kind(contribution) {
                    Final => {
                        let _cmp = base_CmpEQImpl_T_T_424_52daf(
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
                        let mut parts_2 = set_RpoNumber_271b::__Cr_insert_RpoNumber_ref_6a5ab(
                            seen as *mut set_RpoNumber_271b,
                            &raw const pred,
                        );
                        let inserted =
                            __Cr_get_T_610_04e97::<__tree_const_iterator_RpoNumber_8633, bool>(&raw mut parts_2);
                        if *inserted {
                            queue_b848::__Cr_push_T_69f69::<32>(
                                &raw mut worklist.base,
                                &mut pair::<*const PendingAssessment, i32>::__Cr_new_T_T_155_a811d(next, expected),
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
        let iterator = map_b801::find_InstructionOperand_ref(
            BlockAssessments::map(current_assessments) as *mut map_b801,
            &raw const op,
        );
        // We should have seen this operand before.
        rt::check!(
            __Cr_op_ne_T_T_c0603::<InstructionOperand, *mut Assessment, __tree_node_084e>(
                iterator,
                map_b801::end(BlockAssessments::map(current_assessments) as *mut map_b801)
            ),
            V8_Fatal,
            c"iterator != current_assessments->map().end()"
        );
        let assessment =
            (*__map_iterator::<__tree_iterator_02cb>::__Cr_op_arrow_const_f7497(&raw const iterator)).second;
        // The operand shouldn't be a stale reference stack slot.
        rt::check!(
            !BlockAssessments::IsStaleReferenceStackSlot(
                current_assessments,
                op,
                __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(virtual_register)
            ),
            V8_Fatal,
            c"!current_assessments->IsStaleReferenceStackSlot(op, virtual_register)"
        );
        match Assessment::kind(assessment) {
            Final => {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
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

    /// Disable coverage tracing for `VerifyGapMoves` and methods called from this.
    /// This speeds up many large fuzzer test cases, and coverage of these
    /// verification methods is not helpful for covering the code better.
    pub unsafe fn VerifyGapMoves(this: *mut Self) {
        rt::check!(map_RpoNumber_b94b::empty(&raw const (*this).assessments_.base), V8_Fatal, c"assessments_.empty()");
        rt::check!(
            map_RpoNumber_a069::empty(&raw const (*this).outstanding_assessments_.base),
            V8_Fatal,
            c"outstanding_assessments_.empty()"
        );
        let block_count =
            ZoneVector::<*mut InstructionBlock>::size(InstructionSequence::instruction_blocks(Self::sequence(this)));
        for block_index in 0..block_count {
            let block = *ZoneVector::<*mut InstructionBlock>::op_index_const(
                InstructionSequence::instruction_blocks(Self::sequence(this)),
                block_index,
            ) as *const InstructionBlock;
            let block_assessments = Self::CreateForBlock(this, block);
            let mut instr_index = InstructionBlock::code_start(block);
            while instr_index < InstructionBlock::code_end(block) {
                let instr_constraint = ZoneVector::<RegisterAllocatorVerifier_InstructionConstraint>::op_index(
                    &raw mut (*this).constraints_,
                    instr_index as usize,
                ) as *const RegisterAllocatorVerifier_InstructionConstraint;
                let instr = (*instr_constraint).instruction_;
                BlockAssessments::PerformMoves(block_assessments, instr);
                let op_constraints =
                    (*instr_constraint).operand_constraints_ as *const RegisterAllocatorVerifier_OperandConstraint;
                let mut count: usize = 0;
                let mut i: usize = 0;
                while i < Instruction::InputCount(instr) {
                    'next: {
                        if (*op_constraints.add(count)).type_ == Self::kImmediate {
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
                    if (*op_constraints.add(count)).type_ == Self::kRegisterAndSlot {
                        let reg_op = AllocatedOperand::compiler_cast_InstructionOperand_ptr_fcd24(
                            Instruction::OutputAt_const(instr, i),
                        );
                        let rep = (*reg_op).base.representation();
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
            let todo_iter = map_RpoNumber_a069::find_RpoNumber_ref(
                &raw mut (*this).outstanding_assessments_.base,
                &InstructionBlock::rpo_number(block),
            );
            if __Cr_op_eq_T_T_414b9::<RpoNumber, *mut RegisterAllocatorVerifier_DelayedAssessments, __tree_node_d506>(
                todo_iter,
                map_RpoNumber_a069::end(&raw mut (*this).outstanding_assessments_.base),
            ) {
                continue;
            }
            let todo =
                (*__map_iterator::<__tree_iterator_a274>::__Cr_op_arrow_const_f7497(&raw const todo_iter)).second;
            let range_1 = RegisterAllocatorVerifier_DelayedAssessments::map(todo);
            let mut begin_1 = map_8042::begin_const(range_1 as *const map_8042);
            let end_1 = map_8042::end_const(range_1 as *const map_8042);
            while __Cr_op_ne_T_T_02a41::<InstructionOperand, i32, __tree_node_2cbb>(begin_1, end_1) {
                let pair =
                    *__map_const_iterator::<__tree_const_iterator_93dc>::__Cr_op_deref_const_ff0ab(&raw const begin_1);
                let op = pair.first;
                let vreg = pair.second;
                let found_op = map_b801::find_InstructionOperand_ref(
                    BlockAssessments::map(block_assessments) as *mut map_b801,
                    &raw const op,
                );
                rt::check!(
                    __Cr_op_ne_T_T_c0603::<InstructionOperand, *mut Assessment, __tree_node_084e>(
                        found_op,
                        map_b801::end(BlockAssessments::map(block_assessments) as *mut map_b801)
                    ),
                    V8_Fatal,
                    c"found_op != block_assessments->map().end()"
                );
                // This block is a jump back to the loop header, ensure that the op hasn't
                // become a stale reference during the blocks in the loop.
                rt::check!(
                    !BlockAssessments::IsStaleReferenceStackSlot(
                        block_assessments,
                        op,
                        __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(vreg)
                    ),
                    V8_Fatal,
                    c"!block_assessments->IsStaleReferenceStackSlot(op, vreg)"
                );
                match Assessment::kind(
                    (*__map_iterator::<__tree_iterator_02cb>::__Cr_op_arrow_const_f7497(&raw const found_op)).second,
                ) {
                    Final => {
                        let _cmp = base_CmpEQImpl_T_T_424_52daf(
                            FinalAssessment::virtual_register(FinalAssessment::cast(
                                (*__map_iterator::<__tree_iterator_02cb>::__Cr_op_arrow_const_f7497(
                                    &raw const found_op,
                                ))
                                .second,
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
                            PendingAssessment::cast(
                                (*__map_iterator::<__tree_iterator_02cb>::__Cr_op_arrow_const_f7497(
                                    &raw const found_op,
                                ))
                                .second,
                            ),
                            vreg,
                        );
                    }
                    _ => {}
                }
                __map_const_iterator::<__tree_const_iterator_93dc>::op_inc(&raw mut begin_1);
            }
        }
    }
}

// The register allocator validator traverses instructions in the instruction
// sequence, and verifies the correctness of machine operand substitutions of
// virtual registers. It collects the virtual register instruction signatures
// before register allocation. Then, after the register allocation pipeline
// completes, it compares the operand substitutions against the pre-allocation
// data.
// At a high level, validation works as follows: we iterate through each block,
// and, in a block, through each instruction; then:
// - when an operand is the output of an instruction, we associate it to the
// virtual register that the instruction sequence declares as its output. We
// use the concept of "FinalAssessment" to model this.
// - when an operand is used in an instruction, we check that the assessment
// matches the expectation of the instruction
// - moves simply copy the assessment over to the new operand
// - blocks with more than one predecessor associate to each operand a "Pending"
// assessment. The pending assessment remembers the operand and block where it
// was created. Then, when the value is used (which may be as a different
// operand, because of moves), we check that the virtual register at the use
// site matches the definition of this pending operand: either the phi inputs
// match, or, if it's not a phi, all the predecessors at the point the pending
// assessment was defined have that operand assigned to the given virtual
// register. If all checks out, we record in the assessment that the virtual
// register is aliased by the specific operand.
// If a block is a loop header - so one or more of its predecessors are it or
// below - we still treat uses of operands as above, but we record which operand
// assessments haven't been made yet, and what virtual register they must
// correspond to, and verify that when we are done with the respective
// predecessor blocks.
// This way, the algorithm always makes a final decision about the operands
// in an instruction, ensuring convergence.
// Operand assessments are recorded per block, as the result at the exit from
// the block. When moving to a new block, we copy assessments from its single
// predecessor, or, if the block has multiple predecessors, the mechanism was
// described already.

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

/// PendingAssessments are associated to operands coming from the multiple
/// predecessors of a block. We only record the operand and the block, and
/// will determine if the way the operand is defined (from the predecessors)
/// matches a particular use. We allow more than one vreg association with
/// an operand - this handles scenarios where multiple phis are
/// defined with identical operands, and the move optimizer moved down the moves
/// separating the 2 phis in the block defining them.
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
        rt::check!(Assessment::kind(assessment) == Pending, V8_Fatal, c"assessment->kind() == Pending");
        assessment as *mut Self
    }

    #[inline]
    pub unsafe fn origin(this: *const Self) -> *const InstructionBlock { (*this).origin_ }

    #[inline]
    pub unsafe fn operand(this: *const Self) -> InstructionOperand { (*this).operand_ }

    #[inline]
    pub unsafe fn IsAliasOf(this: *const Self, vreg: i32) -> bool {
        set_i32_less_i32_ZoneIntAllocator::__Cr_count_i32_ref_const_32c43(
            &raw const (*this).aliases_.base,
            &raw const vreg,
        ) > 0
    }

    #[inline]
    pub unsafe fn AddAlias(this: *mut Self, vreg: i32) {
        set_i32_less_i32_ZoneIntAllocator::__Cr_insert_i32_ref_c7de8(&raw mut (*this).aliases_.base, &raw const vreg);
    }
}

/// FinalAssessments are associated to operands that we know to be a certain
/// virtual register.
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
        rt::check!(Assessment::kind(assessment) == Final, V8_Fatal, c"assessment->kind() == Final");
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

/// Assessments associated with a basic block.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockAssessments {
    pub map_: ZoneMap_a9e2,
    pub map_for_moves_: ZoneMap_a9e2,
    /// TODOC(dmercadier): how do stack slots become stale exactly? What are the
    /// implications of a stack slot being stale?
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
        ZoneSet_9b87::internal_dtor_bd1c5(&raw mut (*this).stale_ref_stack_slots_);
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
        set_84e0::erase_InstructionOperand_ref(&raw mut (*this).stale_ref_stack_slots_.base, &raw const operand);
    }

    #[inline]
    pub unsafe fn AddDefinition(this: *mut Self, operand: InstructionOperand, virtual_register: i32) {
        if InstructionOperand::IsAnyStackSlot(&raw const operand) {
            Self::DropInterferingStackSlots(this, operand);
        } else {
            let existent = map_b801::find_InstructionOperand_ref(&raw mut (*this).map_.base, &raw const operand);
            if __Cr_op_ne_T_T_c0603::<InstructionOperand, *mut Assessment, __tree_node_084e>(
                existent,
                map_b801::end(&raw mut (*this).map_.base),
            ) {
                // Drop the assignment
                map_b801::erase(&raw mut (*this).map_.base, existent);
                // Destination operand is no longer a stale reference.
                set_84e0::erase_InstructionOperand_ref(
                    &raw mut (*this).stale_ref_stack_slots_.base,
                    &raw const operand,
                );
            }
        }
        let a_2 =
            Zone::internal_New_T_102_41a51::<FinalAssessment>((*this).zone_, FinalAssessment::new(virtual_register));
        map_b801::__Cr_insert_T_1195_76947::<FinalAssessment>(
            &raw mut (*this).map_.base,
            &mut __Cr_make_pair_T_T_525_9be21::<InstructionOperand, *mut FinalAssessment>(operand, a_2),
        );
    }

    #[inline]
    pub unsafe fn CopyFrom(this: *mut Self, other: *const Self) {
        rt::check!(map_b801::empty(&raw const (*this).map_.base), V8_Fatal, c"map_.empty()");
        rt::check!(
            set_84e0::__Cr_empty_const_455a9(&raw const (*this).stale_ref_stack_slots_.base),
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
            set_84e0::__Cr_begin_const_02dad(&raw const (*other).stale_ref_stack_slots_.base),
            set_84e0::__Cr_end_const_c1a97(&raw const (*other).stale_ref_stack_slots_.base),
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
    pub constraints_: ZoneVector<RegisterAllocatorVerifier_InstructionConstraint>,
    pub assessments_: ZoneMap_RpoNumber_BlockAssessments_ptr,
    pub outstanding_assessments_: ZoneMap_RpoNumber_DelayedAssessments_ptr,
    pub spill_slot_delta_: i32,
    /// TODO(chromium:725559): remove after we understand this bug's root cause.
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
    /// Constant or immediate value, register code, slot index, or slot size
    /// when relevant.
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
        let it = map_8042::find_InstructionOperand_ref(&raw mut (*this).map_.base, &raw const op);
        if __Cr_op_eq_T_T_414b9::<InstructionOperand, i32, __tree_node_2cbb>(
            it,
            map_8042::end(&raw mut (*this).map_.base),
        ) {
            map_8042::__Cr_insert_T_1195_81057(
                &raw mut (*this).map_.base,
                &mut __Cr_make_pair_T_T_525_9be21::<InstructionOperand, i32>(op, vreg),
            );
        } else {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                (*__map_iterator::<__tree_iterator_8fbc>::__Cr_op_arrow_const_f7497(&raw const it)).second,
                vreg,
            );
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
    pub unsafe fn constraints(this: *mut Self) -> *mut ZoneVector<RegisterAllocatorVerifier_InstructionConstraint> {
        &raw mut (*this).constraints_
    }

    #[inline]
    pub unsafe fn spill_slot_delta(this: *const Self) -> i32 { (*this).spill_slot_delta_ }
}

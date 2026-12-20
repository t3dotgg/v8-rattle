// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/register-allocator-verifier.cc, src/compiler/backend/register-allocator-verifier.h

use crate::lib::map;
use crate::lib::map::{
    LazySynthThreeWayComparatorAssessment, LazySynthThreeWayComparatorI32InstructionOperand, MapAssessment,
    MapBlockAssessments, MapDelayedAssessments, MapI32InstructionOperand, __map_const_iterator, __map_iterator, eq, ne,
};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::queue::QueuePendingAssessment;
use crate::lib::set::{SetInstructionOperandZoneAllocator, SetRpoNumberZoneAllocator, SetZoneIntAllocator};
use crate::lib::tree::{
    TreeConstIteratorInstructionOperand, TreeConstIteratorInstructionOperandValueTypeAssessment,
    TreeConstIteratorInstructionOperandValueTypeI32, TreeIteratorAssessment, TreeIteratorBlockAssessments,
    TreeIteratorDelayedAssessments, TreeIteratorI32InstructionOperand, TreeNodeAssessment, TreeNodeBlockAssessments,
    TreeNodeDelayedAssessments, TreeNodeI32InstructionOperand, __tree_node, __tree_node_2, ne_tree_const_iterator,
};
use crate::lib::utility::{
    PairRpoNumberValueTypeTreeIteratorMapIterator, __lazy_synth_three_way_comparator, make_pair, pair,
};
use crate::src::ast::ast_source_ranges::Construct;
use crate::src::base::logging::{
    check, check_eq, check_lt_4, check_not_null, check_null, check_with_msg_2, cmp_eq_impl_ptr_7, v8_fatal,
};
use crate::src::codegen::machine_type::{MachineRepresentation, can_be_tagged_or_compressed_pointer, element_size_log2_of};
use crate::src::common::globals::MIN_INT;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, BasicPolicy, ConstantOperand, ExtendedPolicy, GapPosition, ImmediateOperand, ImmediateType,
    Instruction, InstructionBlock, InstructionOperand, InstructionSequence, LocationKind, LocationOperand,
    MoveOperands, ParallelMove, PhiInstruction, ReferenceMap, RpoNumber, UnallocatedOperand, print_instruction_operand,
};
use crate::src::compiler::frame::Frame;
use crate::src::copies::base::logging::{cmp_ne_impl_constraint_type, cmp_ne_impl_i32};
use crate::src::copies::lib::ostream::endl;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneMapAssessment, ZoneMapBlockAssessments, ZoneMapDelayedAssessments, ZoneMapI32InstructionOperand,
    ZoneQueuePendingAssessment, ZoneSetI32, ZoneSetInstructionOperand, ZoneSetRpoNumber, ZoneVector,
};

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

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AssessmentKind {
    Final,
    Pending,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Assessment {
    pub kind: AssessmentKind,
}

impl Assessment {
    #[inline]
    pub unsafe fn kind(this: *const Self) -> AssessmentKind { (*this).kind }

    #[inline]
    pub unsafe fn new(kind: AssessmentKind) -> Self { Self { kind } }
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
    pub origin: *const InstructionBlock,
    pub operand: InstructionOperand,
    pub aliases: ZoneSetI32,
}

impl PendingAssessment {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        origin: *const InstructionBlock,
        operand: InstructionOperand,
    ) {
        *(this as *mut Assessment) = Assessment::new(AssessmentKind::Pending);
        (*this).origin = origin;
        (*this).operand = operand;
        ZoneSetI32::construct(&raw mut (*this).aliases, zone);
    }

    #[inline]
    pub unsafe fn cast(assessment: *mut Assessment) -> *mut Self {
        check!(matches!(Assessment::kind(assessment), AssessmentKind::Pending), c"assessment->kind() == Pending");
        assessment as *mut Self
    }

    #[inline]
    pub unsafe fn origin(this: *const Self) -> *const InstructionBlock { (*this).origin }

    #[inline]
    pub unsafe fn operand(this: *const Self) -> InstructionOperand { (*this).operand }

    #[inline]
    pub unsafe fn is_alias_of(this: *const Self, vreg: i32) -> bool {
        SetZoneIntAllocator::count::<()>(&raw const (*this).aliases.base, &raw const vreg) > 0
    }

    #[inline]
    pub unsafe fn add_alias(this: *mut Self, vreg: i32) {
        SetZoneIntAllocator::insert::<__tree_node_2<i32>, (), (), ()>(&raw mut (*this).aliases.base, &raw const vreg);
    }
}

/// FinalAssessments are associated to operands that we know to be a certain
/// virtual register.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalAssessment {
    pub base: Assessment,
    pub virtual_register: i32,
}

impl FinalAssessment {
    #[inline]
    pub unsafe fn new(virtual_register: i32) -> Self {
        Self { base: Assessment::new(AssessmentKind::Final), virtual_register }
    }

    #[inline]
    pub unsafe fn virtual_register(this: *const Self) -> i32 { (*this).virtual_register }

    #[inline]
    pub unsafe fn cast(assessment: *const Assessment) -> *const Self {
        check!(matches!(Assessment::kind(assessment), AssessmentKind::Final), c"assessment->kind() == Final");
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
        InstructionOperand::compare_canonicalized(a, b)
    }
}

/// Assessments associated with a basic block.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockAssessments {
    pub map: ZoneMapAssessment,
    pub map_for_moves: ZoneMapAssessment,
    /// TODOC(dmercadier): how do stack slots become stale exactly? What are the
    /// implications of a stack slot being stale?
    pub stale_ref_stack_slots: ZoneSetInstructionOperand,
    pub spill_slot_delta: i32,
    pub max_stack_slot_width: i32,
    pub zone: *mut Zone,
    pub sequence: *const InstructionSequence,
}

impl BlockAssessments {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneSetInstructionOperand::destroy(&raw mut (*this).stale_ref_stack_slots);
        ZoneMapAssessment::destroy(&raw mut (*this).map_for_moves);
        ZoneMapAssessment::destroy(&raw mut (*this).map);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        spill_slot_delta: i32,
        sequence: *const InstructionSequence,
    ) {
        ZoneMapAssessment::construct(&raw mut (*this).map, zone);
        ZoneMapAssessment::construct(&raw mut (*this).map_for_moves, zone);
        ZoneSetInstructionOperand::construct(&raw mut (*this).stale_ref_stack_slots, zone);
        (*this).spill_slot_delta = spill_slot_delta;
        (*this).max_stack_slot_width = 1;
        (*this).zone = zone;
        (*this).sequence = sequence;
    }

    #[inline]
    pub unsafe fn drop(this: *mut Self, operand: InstructionOperand) {
        if InstructionOperand::is_any_stack_slot(&raw const operand) {
            Self::drop_interfering_stack_slots(this, operand);
            return;
        }
        MapAssessment::erase_k::<LazySynthThreeWayComparatorAssessment, ()>(
            &raw mut (*this).map.base,
            &raw const operand,
        );
        SetInstructionOperandZoneAllocator::erase_k::<
            __lazy_synth_three_way_comparator<OperandAsKeyLess, InstructionOperand>,
            (),
        >(&raw mut (*this).stale_ref_stack_slots.base, &raw const operand);
    }

    #[inline]
    pub unsafe fn add_definition(this: *mut Self, operand: InstructionOperand, virtual_register: i32) {
        if InstructionOperand::is_any_stack_slot(&raw const operand) {
            Self::drop_interfering_stack_slots(this, operand);
        } else {
            let existent = MapAssessment::find_instruction_operand(&raw mut (*this).map.base, &raw const operand);
            if ne::<InstructionOperand, *mut Assessment, TreeNodeAssessment>(
                existent,
                MapAssessment::end(&raw mut (*this).map.base),
            ) {
                // Drop the assignment
                MapAssessment::erase(&raw mut (*this).map.base, existent);
                // Destination operand is no longer a stale reference.
                SetInstructionOperandZoneAllocator::erase_k::<
                    __lazy_synth_three_way_comparator<OperandAsKeyLess, InstructionOperand>,
                    (),
                >(&raw mut (*this).stale_ref_stack_slots.base, &raw const operand);
            }
        }
        let a = Zone::make::<FinalAssessment>((*this).zone, FinalAssessment::new(virtual_register));
        MapAssessment::insert_2::<*mut FinalAssessment, pair<InstructionOperand, *mut FinalAssessment>, (), ()>(
            &raw mut (*this).map.base,
            &mut make_pair::<InstructionOperand, *mut FinalAssessment>(operand, a),
        );
    }

    #[inline]
    pub unsafe fn copy_from(this: *mut Self, other: *const Self) {
        check!(MapAssessment::empty(&raw const (*this).map.base), c"map_.empty()");
        check!(
            SetInstructionOperandZoneAllocator::empty(&raw const (*this).stale_ref_stack_slots.base),
            c"stale_ref_stack_slots_.empty()"
        );
        check_not_null!(other, c"(other) != nullptr");
        MapAssessment::insert_with_last::<__map_const_iterator<TreeConstIteratorInstructionOperandValueTypeAssessment>>(
            &raw mut (*this).map.base,
            MapAssessment::begin_const(&raw const (*other).map.base),
            MapAssessment::end_const(&raw const (*other).map.base),
        );
        SetInstructionOperandZoneAllocator::insert_with_last::<TreeConstIteratorInstructionOperand, (), ()>(
            &raw mut (*this).stale_ref_stack_slots.base,
            SetInstructionOperandZoneAllocator::begin_const(&raw const (*other).stale_ref_stack_slots.base),
            SetInstructionOperandZoneAllocator::end_const(&raw const (*other).stale_ref_stack_slots.base),
        );
        (*this).max_stack_slot_width = (*other).max_stack_slot_width;
    }

    #[inline]
    pub unsafe fn max_stack_slot_width(this: *const Self) -> i32 { (*this).max_stack_slot_width }

    #[inline]
    pub unsafe fn update_max_stack_slot_width(this: *mut Self, width: i32) {
        (*this).max_stack_slot_width = (*this).max_stack_slot_width.max(width);
    }

    #[inline]
    pub unsafe fn map(this: *mut Self) -> *mut ZoneMapAssessment { &raw mut (*this).map }

    #[inline]
    pub unsafe fn map_const(this: *const Self) -> *const ZoneMapAssessment { &raw const (*this).map }

    #[inline]
    pub unsafe fn stale_ref_stack_slots(this: *mut Self) -> *mut ZoneSetInstructionOperand {
        &raw mut (*this).stale_ref_stack_slots
    }

    #[inline]
    pub unsafe fn stale_ref_stack_slots_const(this: *const Self) -> *const ZoneSetInstructionOperand {
        &raw const (*this).stale_ref_stack_slots
    }

    #[inline]
    pub unsafe fn spill_slot_delta(this: *const Self) -> i32 { (*this).spill_slot_delta }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for BlockAssessments {
    #[inline(always)]
    unsafe fn destroy(this: *mut BlockAssessments) { BlockAssessments::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorVerifier {
    pub zone: *mut Zone,
    pub sequence: *const InstructionSequence,
    pub constraints: ZoneVector<InstructionConstraint>,
    pub assessments: ZoneMapBlockAssessments,
    pub outstanding_assessments: ZoneMapDelayedAssessments,
    pub spill_slot_delta: i32,
    /// TODO(chromium:725559): remove after we understand this bug's root cause.
    pub caller_info: *const i8,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConstraintType {
    Constant,
    Immediate,
    Register,
    FixedRegister,
    FPRegister,
    FixedFPRegister,
    Slot,
    FixedSlot,
    RegisterOrSlot,
    RegisterOrSlotFP,
    RegisterOrSlotOrConstant,
    SameAsInput,
    RegisterAndSlot,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorVerifierOperandConstraint {
    pub type_: ConstraintType,
    /// Constant or immediate value, register code, slot index, or slot size
    /// when relevant.
    pub value: i32,
    pub spilled_slot: i32,
    pub virtual_register: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionConstraint {
    pub instruction: *const Instruction,
    pub operand_constaints_size: usize,
    pub operand_constraints: *mut RegisterAllocatorVerifierOperandConstraint,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedAssessments {
    pub map: ZoneMapI32InstructionOperand,
}

impl DelayedAssessments {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        ZoneMapI32InstructionOperand::construct(&raw mut (*this).map, zone);
    }

    #[inline]
    pub unsafe fn map(this: *const Self) -> *const ZoneMapI32InstructionOperand { &raw const (*this).map }

    #[inline]
    pub unsafe fn add_delayed_assessment(this: *mut Self, op: InstructionOperand, vreg: i32) {
        let it = MapI32InstructionOperand::find_instruction_operand(&raw mut (*this).map.base, &raw const op);
        if eq::<InstructionOperand, i32, TreeNodeI32InstructionOperand>(
            it,
            MapI32InstructionOperand::end(&raw mut (*this).map.base),
        ) {
            MapI32InstructionOperand::insert_pair::<LazySynthThreeWayComparatorI32InstructionOperand, ()>(
                &raw mut (*this).map.base,
                &mut make_pair::<InstructionOperand, i32>(op, vreg),
            );
        } else {
            check_eq!(
                (*__map_iterator::<TreeIteratorI32InstructionOperand>::arrow(&raw const it)).second,
                vreg,
                c"it->second == vreg"
            );
        }
    }
}

impl RegisterAllocatorVerifier {
    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }

    #[inline]
    pub unsafe fn sequence(this: *const Self) -> *const InstructionSequence { (*this).sequence }

    #[inline]
    pub unsafe fn constraints(this: *mut Self) -> *mut ZoneVector<InstructionConstraint> {
        &raw mut (*this).constraints
    }

    #[inline]
    pub unsafe fn spill_slot_delta(this: *const Self) -> i32 { (*this).spill_slot_delta }
}

impl Construct for DelayedAssessments {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, zone: *mut Zone) { DelayedAssessments::construct(this, zone) }
}

pub unsafe fn operand_count(instr: *const Instruction) -> usize {
    Instruction::input_count(instr)
        .wrapping_add(Instruction::output_count(instr))
        .wrapping_add(Instruction::temp_count(instr))
}

pub unsafe fn verify_empty_gaps(instr: *const Instruction) {
    let mut i = GapPosition::FIRST_GAP_POSITION as i32;
    while i <= GapPosition::LAST_GAP_POSITION as i32 {
        let inner_pos = GapPosition::gap_position(i as u32);
        check_null!(
            Instruction::get_parallel_move_const(instr, inner_pos),
            c"(instr->GetParallelMove(inner_pos)) == nullptr"
        );
        i += 1;
    }
}

pub unsafe fn verify_allocated_gaps(instr: *const Instruction, caller_info: *const i8) {
    let mut i = GapPosition::FIRST_GAP_POSITION as i32;
    while i <= GapPosition::LAST_GAP_POSITION as i32 {
        'next: {
            let inner_pos = GapPosition::gap_position(i as u32);
            let moves = Instruction::get_parallel_move_const(instr, inner_pos);
            if moves.is_null() {
                break 'next;
            }
            for at_1 in rt::each(
                ZoneVector::<*mut MoveOperands>::begin_const(moves as *const ZoneVector<*mut MoveOperands>),
                ZoneVector::<*mut MoveOperands>::end_const(moves as *const ZoneVector<*mut MoveOperands>),
            ) {
                let move_ = *at_1 as *const MoveOperands;
                if MoveOperands::is_redundant(move_) {
                    continue;
                }
                check_with_msg_2!(
                    (*MoveOperands::source(move_)).is_allocated() || (*MoveOperands::source(move_)).is_constant(),
                    caller_info
                );
                check_with_msg_2!((*MoveOperands::destination(move_)).is_allocated(), caller_info);
            }
        }
        i += 1;
    }
}

pub unsafe fn get_value(imm: *const ImmediateOperand) -> i32 {
    match (*imm).type_() {
        ImmediateType::INLINE_INT32 => (*imm).inline_int32_value(),
        ImmediateType::INLINE_INT64 => (*imm).inline_int64_value() as i32,
        ImmediateType::INDEXED_RPO | ImmediateType::INDEXED_IMM => (*imm).indexed_value(),
    }
}

impl RegisterAllocatorVerifier {
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        sequence: *const InstructionSequence,
        frame: *const Frame,
    ) {
        (*this).zone = zone;
        (*this).sequence = sequence;
        (*this).constraints = ZoneVector::<InstructionConstraint>::new(zone);
        ZoneMapBlockAssessments::construct(&raw mut (*this).assessments, zone);
        ZoneMapDelayedAssessments::construct(&raw mut (*this).outstanding_assessments, zone);
        (*this).spill_slot_delta =
            Frame::get_total_frame_slot_count(frame).wrapping_sub(Frame::get_spill_slot_count(frame));
        (*this).caller_info = std::ptr::null::<i8>();
        ZoneVector::<InstructionConstraint>::reserve(
            &raw mut (*this).constraints,
            ZoneVector::<*mut Instruction>::size(InstructionSequence::instructions(sequence)),
        );
        // TODO(dcarney): model unique constraints.
        // Construct OperandConstraints for all InstructionOperands, eliminating
        // SameAsInput along the way.
        let range = InstructionSequence::instructions(sequence);
        for at_1 in rt::each(
            ZoneVector::<*mut Instruction>::begin_const(range),
            ZoneVector::<*mut Instruction>::end_const(range),
        ) {
            let instr = *at_1 as *const Instruction;
            // All gaps should be totally unallocated at this point.
            verify_empty_gaps(instr);
            let operand_count = self::operand_count(instr);
            let op_constraints =
                Zone::allocate_array::<RegisterAllocatorVerifierOperandConstraint>(zone, operand_count);
            let mut count: usize = 0;
            let mut i: usize = 0;
            while i < Instruction::input_count(instr) {
                Self::build_constraint(this, Instruction::input_at(instr, i), op_constraints.add(count));
                Self::verify_input(op_constraints.add(count));
                i += 1;
                count = count.wrapping_add(1);
            }
            let mut i: usize = 0;
            while i < Instruction::temp_count(instr) {
                Self::build_constraint(this, Instruction::temp_at(instr, i), op_constraints.add(count));
                Self::verify_temp(op_constraints.add(count));
                i += 1;
                count = count.wrapping_add(1);
            }
            let mut i: usize = 0;
            while i < Instruction::output_count(instr) {
                Self::build_constraint(this, Instruction::output_at(instr, i), op_constraints.add(count));
                if matches!((*op_constraints.add(count)).type_, ConstraintType::SameAsInput) {
                    let input_index = (*op_constraints.add(count)).value;
                    check_lt_4!(input_index, Instruction::input_count(instr), c"input_index < instr->InputCount()");
                    (*op_constraints.add(count)).type_ = (*op_constraints.offset(input_index as isize)).type_;
                    (*op_constraints.add(count)).value = (*op_constraints.offset(input_index as isize)).value;
                }
                Self::verify_output(op_constraints.add(count));
                i += 1;
                count = count.wrapping_add(1);
            }
            let instr_constraint = InstructionConstraint {
                instruction: instr,
                operand_constaints_size: operand_count,
                operand_constraints: op_constraints,
            };
            ZoneVector::<InstructionConstraint>::push_back(Self::constraints(this), &raw const instr_constraint);
        }
    }

    pub unsafe fn verify_input(constraint: *const RegisterAllocatorVerifierOperandConstraint) {
        let _cmp = cmp_ne_impl_constraint_type(ConstraintType::SameAsInput, (*constraint).type_);
        rt::check!(_cmp, v8_fatal, c"kSameAsInput != constraint.type_");
        if !matches!((*constraint).type_, ConstraintType::Immediate) {
            let _cmp = cmp_ne_impl_i32(InstructionOperand::INVALID_VIRTUAL_REGISTER, (*constraint).virtual_register);
            rt::check!(_cmp, v8_fatal, c"InstructionOperand::kInvalidVirtualRegister != constraint.virtual_register_");
        }
    }

    pub unsafe fn verify_temp(constraint: *const RegisterAllocatorVerifierOperandConstraint) {
        let _cmp = cmp_ne_impl_constraint_type(ConstraintType::SameAsInput, (*constraint).type_);
        rt::check!(_cmp, v8_fatal, c"kSameAsInput != constraint.type_");
        let _cmp = cmp_ne_impl_constraint_type(ConstraintType::Immediate, (*constraint).type_);
        rt::check!(_cmp, v8_fatal, c"kImmediate != constraint.type_");
        let _cmp = cmp_ne_impl_constraint_type(ConstraintType::Constant, (*constraint).type_);
        rt::check!(_cmp, v8_fatal, c"kConstant != constraint.type_");
    }

    pub unsafe fn verify_output(constraint: *const RegisterAllocatorVerifierOperandConstraint) {
        let _cmp = cmp_ne_impl_constraint_type(ConstraintType::Immediate, (*constraint).type_);
        rt::check!(_cmp, v8_fatal, c"kImmediate != constraint.type_");
        let _cmp = cmp_ne_impl_i32(InstructionOperand::INVALID_VIRTUAL_REGISTER, (*constraint).virtual_register);
        rt::check!(_cmp, v8_fatal, c"InstructionOperand::kInvalidVirtualRegister != constraint.virtual_register_");
    }

    pub unsafe fn verify_assignment(this: *mut Self, caller_info: *const i8) {
        (*this).caller_info = caller_info;
        check!(
            ZoneVector::<*mut Instruction>::size(InstructionSequence::instructions(Self::sequence(this)))
                == ZoneVector::<InstructionConstraint>::size(Self::constraints(this)),
            c"sequence()->instructions().size() == constraints()->size()"
        );
        let mut instr_it = InstructionSequence::begin(Self::sequence(this));
        let range = Self::constraints(this);
        for instr_constraint in
            rt::each(ZoneVector::<InstructionConstraint>::begin(range), ZoneVector::<InstructionConstraint>::end(range))
        {
            let instr = (*instr_constraint).instruction;
            // All gaps should be totally allocated at this point.
            verify_allocated_gaps(instr, (*this).caller_info);
            let operand_count = (*instr_constraint).operand_constaints_size;
            let op_constraints =
                (*instr_constraint).operand_constraints as *const RegisterAllocatorVerifierOperandConstraint;
            let _cmp = cmp_eq_impl_ptr_7::<Instruction>(instr, *instr_it);
            rt::check!(_cmp, v8_fatal, c"instr == *instr_it");
            check!(operand_count == self::operand_count(instr), c"operand_count == OperandCount(instr)");
            let mut count: usize = 0;
            let mut i: usize = 0;
            while i < Instruction::input_count(instr) {
                Self::check_constraint(this, Instruction::input_at(instr, i), op_constraints.add(count));
                i += 1;
                count = count.wrapping_add(1);
            }
            let mut i: usize = 0;
            while i < Instruction::temp_count(instr) {
                Self::check_constraint(this, Instruction::temp_at(instr, i), op_constraints.add(count));
                i += 1;
                count = count.wrapping_add(1);
            }
            let mut i: usize = 0;
            while i < Instruction::output_count(instr) {
                Self::check_constraint(this, Instruction::output_at(instr, i), op_constraints.add(count));
                i += 1;
                count = count.wrapping_add(1);
            }
            instr_it = instr_it.add(1);
        }
    }

    pub unsafe fn build_constraint(
        this: *mut Self,
        op: *const InstructionOperand,
        constraint: *mut RegisterAllocatorVerifierOperandConstraint,
    ) {
        (*constraint).value = MIN_INT;
        (*constraint).virtual_register = InstructionOperand::INVALID_VIRTUAL_REGISTER;
        if (*op).is_constant() {
            (*constraint).type_ = ConstraintType::Constant;
            (*constraint).value = (*ConstantOperand::cast_2(op)).virtual_register();
            (*constraint).virtual_register = (*constraint).value;
        } else if (*op).is_immediate() {
            let imm = ImmediateOperand::cast_2(op);
            (*constraint).type_ = ConstraintType::Immediate;
            (*constraint).value = get_value(imm);
        } else {
            check!((*op).is_unallocated(), c"op->IsUnallocated()");
            let unallocated = UnallocatedOperand::cast_2(op);
            let vreg = (*unallocated).virtual_register();
            (*constraint).virtual_register = vreg;
            if matches!((*unallocated).basic_policy(), BasicPolicy::FIXED_SLOT) {
                (*constraint).type_ = ConstraintType::FixedSlot;
                (*constraint).value = (*unallocated).fixed_slot_index();
            } else {
                match (*unallocated).extended_policy() {
                    ExtendedPolicy::REGISTER_OR_SLOT | ExtendedPolicy::NONE => {
                        if InstructionSequence::is_fp(Self::sequence(this), vreg) {
                            (*constraint).type_ = ConstraintType::RegisterOrSlotFP;
                        } else {
                            (*constraint).type_ = ConstraintType::RegisterOrSlot;
                        }
                    }
                    ExtendedPolicy::REGISTER_OR_SLOT_OR_CONSTANT => {
                        (*constraint).type_ = ConstraintType::RegisterOrSlotOrConstant;
                    }
                    ExtendedPolicy::FIXED_REGISTER => {
                        if (*unallocated).has_secondary_storage() {
                            (*constraint).type_ = ConstraintType::RegisterAndSlot;
                            (*constraint).spilled_slot = (*unallocated).get_secondary_storage();
                        } else {
                            (*constraint).type_ = ConstraintType::FixedRegister;
                        }
                        (*constraint).value = (*unallocated).fixed_register_index();
                    }
                    ExtendedPolicy::FIXED_FP_REGISTER => {
                        (*constraint).type_ = ConstraintType::FixedFPRegister;
                        (*constraint).value = (*unallocated).fixed_register_index();
                    }
                    ExtendedPolicy::MUST_HAVE_REGISTER => {
                        if InstructionSequence::is_fp(Self::sequence(this), vreg) {
                            (*constraint).type_ = ConstraintType::FPRegister;
                        } else {
                            (*constraint).type_ = ConstraintType::Register;
                        }
                    }
                    ExtendedPolicy::MUST_HAVE_SLOT => {
                        (*constraint).type_ = ConstraintType::Slot;
                        (*constraint).value =
                            element_size_log2_of(InstructionSequence::get_representation(Self::sequence(this), vreg));
                    }
                    ExtendedPolicy::SAME_AS_INPUT => {
                        (*constraint).type_ = ConstraintType::SameAsInput;
                        (*constraint).value = (*unallocated).input_index();
                    }
                }
            }
        }
    }

    pub unsafe fn check_constraint(
        this: *mut Self,
        op: *const InstructionOperand,
        constraint: *const RegisterAllocatorVerifierOperandConstraint,
    ) {
        match (*constraint).type_ {
            ConstraintType::Constant => {
                check_with_msg_2!((*op).is_constant(), (*this).caller_info);
                check_eq!(
                    (*ConstantOperand::cast_2(op)).virtual_register(),
                    (*constraint).value,
                    c"ConstantOperand::cast(op)->virtual_register() == constraint->value_"
                );
            }
            ConstraintType::Immediate => {
                check_with_msg_2!((*op).is_immediate(), (*this).caller_info);
                let imm = ImmediateOperand::cast_2(op);
                let value = get_value(imm);
                check_eq!(value, (*constraint).value, c"value == constraint->value_");
            }
            ConstraintType::Register => {
                check_with_msg_2!(InstructionOperand::is_register(op), (*this).caller_info);
            }
            ConstraintType::FPRegister => {
                check_with_msg_2!(InstructionOperand::is_fp_register(op), (*this).caller_info);
            }
            ConstraintType::FixedRegister | ConstraintType::RegisterAndSlot => {
                check_with_msg_2!(InstructionOperand::is_register(op), (*this).caller_info);
                check_eq!(
                    (*LocationOperand::cast_2(op)).register_code(),
                    (*constraint).value,
                    c"LocationOperand::cast(op)->register_code() == constraint->value_"
                );
            }
            ConstraintType::FixedFPRegister => {
                check_with_msg_2!(InstructionOperand::is_fp_register(op), (*this).caller_info);
                check_eq!(
                    (*LocationOperand::cast_2(op)).register_code(),
                    (*constraint).value,
                    c"LocationOperand::cast(op)->register_code() == constraint->value_"
                );
            }
            ConstraintType::FixedSlot => {
                check_with_msg_2!(
                    InstructionOperand::is_stack_slot(op) || InstructionOperand::is_fp_stack_slot(op),
                    (*this).caller_info
                );
                check_eq!(
                    (*LocationOperand::cast_2(op)).index(),
                    (*constraint).value,
                    c"LocationOperand::cast(op)->index() == constraint->value_"
                );
            }
            ConstraintType::Slot => {
                check_with_msg_2!(
                    InstructionOperand::is_stack_slot(op) || InstructionOperand::is_fp_stack_slot(op),
                    (*this).caller_info
                );
                check_eq!(
                    element_size_log2_of((*LocationOperand::cast_2(op)).representation()),
                    (*constraint).value,
                    c"ElementSizeLog2Of(LocationOperand::cast(op)->representation()) == constraint->value_"
                );
            }
            ConstraintType::RegisterOrSlot => {
                check_with_msg_2!(
                    InstructionOperand::is_register(op) || InstructionOperand::is_stack_slot(op),
                    (*this).caller_info
                );
            }
            ConstraintType::RegisterOrSlotFP => {
                check_with_msg_2!(
                    InstructionOperand::is_fp_register(op) || InstructionOperand::is_fp_stack_slot(op),
                    (*this).caller_info
                );
            }
            ConstraintType::RegisterOrSlotOrConstant => {
                check_with_msg_2!(
                    InstructionOperand::is_register(op) || InstructionOperand::is_stack_slot(op) || (*op).is_constant(),
                    (*this).caller_info
                );
            }
            ConstraintType::SameAsInput => {
                check_with_msg_2!(false, (*this).caller_info);
            }
        }
    }
}

impl BlockAssessments {
    pub unsafe fn drop_interfering_stack_slots(this: *mut Self, op: InstructionOperand) {
        let loc = LocationOperand::cast_instruction_operand(&raw const op);
        let num_slots = loc.num_stack_slots();
        (*this).max_stack_slot_width = (*this).max_stack_slot_width.max(num_slots);
        let index = loc.index();
        MapAssessment::erase_k::<LazySynthThreeWayComparatorAssessment, ()>(&raw mut (*this).map.base, &raw const op);
        SetInstructionOperandZoneAllocator::erase_k::<
            __lazy_synth_three_way_comparator<OperandAsKeyLess, InstructionOperand>,
            (),
        >(&raw mut (*this).stale_ref_stack_slots.base, &raw const op);
        // Erase any stack slots at lower indices covered by `op`.
        for i in index.wrapping_sub(num_slots).wrapping_add(1)..index {
            let probe = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Word32, i);
            MapAssessment::erase_k::<LazySynthThreeWayComparatorAssessment, ()>(
                &raw mut (*this).map.base,
                &raw const probe.base.base,
            );
            SetInstructionOperandZoneAllocator::erase_k::<
                __lazy_synth_three_way_comparator<OperandAsKeyLess, InstructionOperand>,
                (),
            >(&raw mut (*this).stale_ref_stack_slots.base, &raw const probe.base.base);
        }
        // Erase any wider stack slots anchored at higher indices that overlap `op`.
        let mut i = index.wrapping_add(1);
        while i < index.wrapping_add((*this).max_stack_slot_width) {
            let probe = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Word32, i);
            let it = MapAssessment::find_instruction_operand(&raw mut (*this).map.base, &raw const probe.base.base);
            if ne::<InstructionOperand, *mut Assessment, TreeNodeAssessment>(
                it,
                MapAssessment::end(&raw mut (*this).map.base),
            ) && InstructionOperand::interferes_with(
                &raw const (*__map_iterator::<TreeIteratorAssessment>::arrow(&raw const it)).first,
                &raw const op,
            ) {
                SetInstructionOperandZoneAllocator::erase_k::<
                    __lazy_synth_three_way_comparator<OperandAsKeyLess, InstructionOperand>,
                    (),
                >(
                    &raw mut (*this).stale_ref_stack_slots.base,
                    &raw const (*__map_iterator::<TreeIteratorAssessment>::arrow(&raw const it)).first,
                );
                MapAssessment::erase(&raw mut (*this).map.base, it);
            }
            i += 1;
        }
    }

    pub unsafe fn perform_moves(this: *mut Self, instruction: *const Instruction) {
        let first = Instruction::get_parallel_move_const(instruction, GapPosition::START);
        Self::perform_parallel_moves(this, first);
        let last = Instruction::get_parallel_move_const(instruction, GapPosition::END);
        Self::perform_parallel_moves(this, last);
    }

    pub unsafe fn perform_parallel_moves(this: *mut Self, moves: *const ParallelMove) {
        if moves.is_null() {
            return;
        }
        check!(MapAssessment::empty(&raw const (*this).map_for_moves.base), c"map_for_moves_.empty()");
        let mut has_complex_dest = false;
        for move_ in rt::values(
            ZoneVector::<*mut MoveOperands>::begin_const(moves as *const ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end_const(moves as *const ZoneVector<*mut MoveOperands>),
        ) {
            if MoveOperands::is_eliminated(move_) || MoveOperands::is_redundant(move_) {
                continue;
            }
            let it =
                MapAssessment::find_instruction_operand(&raw mut (*this).map.base, MoveOperands::source_mut(move_));
            // The RHS of a parallel move should have been already assessed.
            check!(
                ne::<InstructionOperand, *mut Assessment, TreeNodeAssessment>(
                    it,
                    MapAssessment::end(&raw mut (*this).map.base)
                ),
                c"it != map_.end()"
            );
            // The LHS of a parallel move should not have been assigned in this
            // parallel move, nor interfere with any other destination in this parallel
            // move.
            let dest = MoveOperands::destination_mut(move_) as *const InstructionOperand;
            check!(
                eq::<InstructionOperand, *mut Assessment, TreeNodeAssessment>(
                    MapAssessment::find_instruction_operand(&raw mut (*this).map_for_moves.base, dest),
                    MapAssessment::end(&raw mut (*this).map_for_moves.base)
                ),
                c"map_for_moves_.find(dest) == map_for_moves_.end()"
            );
            has_complex_dest = has_complex_dest || InstructionOperand::has_complex_aliasing(dest);
            if has_complex_dest {
                let mut begin = MapAssessment::begin(&raw mut (*this).map_for_moves.base);
                let end = MapAssessment::end(&raw mut (*this).map_for_moves.base);
                while ne::<InstructionOperand, *mut Assessment, TreeNodeAssessment>(begin, end) {
                    let prev = __map_iterator::<TreeIteratorAssessment>::deref(&raw const begin)
                        as *const pair<InstructionOperand, *mut Assessment>;
                    check!(
                        !InstructionOperand::interferes_with(&raw const (*prev).first, dest),
                        c"!prev.first.InterferesWith(dest)"
                    );
                    __map_iterator::<TreeIteratorAssessment>::inc(&raw mut begin);
                }
            }
            // The RHS of a parallel move should not be a stale reference.
            check!(
                !Self::is_stale_reference_stack_slot(
                    this,
                    *MoveOperands::source_mut(move_),
                    optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT)
                ),
                c"!IsStaleReferenceStackSlot(move->source())"
            );
            // Copy the assessment to the destination.
            *MapAssessment::index_instruction_operand(&raw mut (*this).map_for_moves.base, dest) =
                (*__map_iterator::<TreeIteratorAssessment>::arrow(&raw const it)).second;
        }
        let mut begin = MapAssessment::begin(&raw mut (*this).map_for_moves.base);
        let end = MapAssessment::end(&raw mut (*this).map_for_moves.base);
        while ne::<InstructionOperand, *mut Assessment, TreeNodeAssessment>(begin, end) {
            let pair = __map_iterator::<TreeIteratorAssessment>::deref(&raw const begin)
                as *const pair<InstructionOperand, *mut Assessment>;
            Self::drop(this, (*pair).first);
            __map_iterator::<TreeIteratorAssessment>::inc(&raw mut begin);
        }
        let mut begin_2 = MapAssessment::begin(&raw mut (*this).map_for_moves.base);
        let end_2 = MapAssessment::end(&raw mut (*this).map_for_moves.base);
        while ne::<InstructionOperand, *mut Assessment, TreeNodeAssessment>(begin_2, end_2) {
            let pair = __map_iterator::<TreeIteratorAssessment>::deref(&raw const begin_2)
                as *const pair<InstructionOperand, *mut Assessment>;
            // Re-insert the existing key for the new assignment so that it has the
            // correct representation (which is ignored by the canonicalizing map
            // comparator).
            MapAssessment::insert_instruction_operand(&raw mut (*this).map.base, pair);
            __map_iterator::<TreeIteratorAssessment>::inc(&raw mut begin_2);
        }
        MapAssessment::clear(&raw mut (*this).map_for_moves.base);
    }

    pub unsafe fn drop_registers(this: *mut Self) {
        let mut iterator = MapAssessment::begin(Self::map(this) as *mut MapAssessment);
        let end = MapAssessment::end(Self::map(this) as *mut MapAssessment);
        while ne::<InstructionOperand, *mut Assessment, TreeNodeAssessment>(iterator, end) {
            let current = iterator;
            __map_iterator::<TreeIteratorAssessment>::inc(&raw mut iterator);
            let op = (*__map_iterator::<TreeIteratorAssessment>::arrow(&raw const current)).first;
            if InstructionOperand::is_any_register(&raw const op) {
                MapAssessment::erase(Self::map(this) as *mut MapAssessment, current);
            }
        }
    }

    pub unsafe fn check_reference_map(this: *mut Self, reference_map: *const ReferenceMap) {
        // First mark all existing reference stack spill slots as stale.
        let range = Self::map(this);
        let mut begin = MapAssessment::begin(range as *mut MapAssessment);
        let end = MapAssessment::end(range as *mut MapAssessment);
        while ne::<InstructionOperand, *mut Assessment, TreeNodeAssessment>(begin, end) {
            let pair = *__map_iterator::<TreeIteratorAssessment>::deref(&raw const begin);
            let mut op = pair.first;
            if InstructionOperand::is_stack_slot(&raw const op) {
                let loc_op = LocationOperand::cast(&raw mut op) as *const LocationOperand;
                // Only mark arguments that are spill slots as stale, the reference map
                // doesn't track arguments or fixed stack slots, which are implicitly
                // tracked by the GC.
                if can_be_tagged_or_compressed_pointer((*loc_op).representation())
                    && (*loc_op).index() >= Self::spill_slot_delta(this)
                {
                    SetInstructionOperandZoneAllocator::insert::<
                        __tree_node<InstructionOperand, InstructionOperand>,
                        __lazy_synth_three_way_comparator<OperandAsKeyLess, InstructionOperand>,
                        (),
                        (),
                    >(
                        Self::stale_ref_stack_slots(this) as *mut SetInstructionOperandZoneAllocator, &raw const op
                    );
                }
            }
            __map_iterator::<TreeIteratorAssessment>::inc(&raw mut begin);
        }
        // Now remove any stack spill slots in the reference map from the list of
        // stale slots.
        let range_2 = ReferenceMap::reference_operands(reference_map);
        for ref_map_operand in rt::values(
            ZoneVector::<InstructionOperand>::begin_const(range_2),
            ZoneVector::<InstructionOperand>::end_const(range_2),
        ) {
            if InstructionOperand::is_stack_slot(&raw const ref_map_operand) {
                let pair = MapAssessment::find_instruction_operand(
                    Self::map(this) as *mut MapAssessment,
                    &raw const ref_map_operand,
                );
                check!(
                    ne::<InstructionOperand, *mut Assessment, TreeNodeAssessment>(
                        pair,
                        MapAssessment::end(Self::map(this) as *mut MapAssessment)
                    ),
                    c"pair != map().end()"
                );
                SetInstructionOperandZoneAllocator::erase_k::<
                    __lazy_synth_three_way_comparator<OperandAsKeyLess, InstructionOperand>,
                    (),
                >(
                    Self::stale_ref_stack_slots(this) as *mut SetInstructionOperandZoneAllocator,
                    &raw const (*__map_iterator::<TreeIteratorAssessment>::arrow(&raw const pair)).first,
                );
            }
        }
    }

    pub unsafe fn is_stale_reference_stack_slot(
        this: *mut Self,
        mut op: InstructionOperand,
        mut vreg: optional<i32>,
    ) -> bool {
        if !InstructionOperand::is_stack_slot(&raw const op) {
            return false;
        }
        if vreg.base.base.base.base.base.has_value()
            && !InstructionSequence::is_reference((*this).sequence, *optional::<i32>::deref_mut(&raw mut vreg))
        {
            return false;
        }
        let loc_op = LocationOperand::cast(&raw mut op) as *const LocationOperand;
        can_be_tagged_or_compressed_pointer((*loc_op).representation())
            && ne_tree_const_iterator::<InstructionOperand, __tree_node<InstructionOperand, InstructionOperand>>(
                SetInstructionOperandZoneAllocator::find::<
                    __tree_node<InstructionOperand, InstructionOperand>,
                    __lazy_synth_three_way_comparator<OperandAsKeyLess, InstructionOperand>,
                    (),
                >(
                    Self::stale_ref_stack_slots(this) as *mut SetInstructionOperandZoneAllocator, &raw const op
                ),
                SetInstructionOperandZoneAllocator::end(
                    Self::stale_ref_stack_slots(this) as *mut SetInstructionOperandZoneAllocator
                ),
            )
    }

    pub unsafe fn print(this: *const Self) {
        rt::object!(os = StdoutStream::construct());
        let range = Self::map_const(this);
        let mut begin = MapAssessment::begin_const(range as *const MapAssessment);
        let end = MapAssessment::end_const(range as *const MapAssessment);
        while map::ne_tree_const_iterator::<InstructionOperand, *mut Assessment, TreeNodeAssessment>(begin, end) {
            let pair =
                __map_const_iterator::<TreeConstIteratorInstructionOperandValueTypeAssessment>::deref(&raw const begin);
            let op = (*pair).first;
            let assessment = (*pair).second as *const Assessment;
            // Use operator<< so we can write the assessment on the same
            // line.
            print_str(print_instruction_operand(os as *mut basic_ostream, &raw const op), c" : ".as_ptr());
            if matches!(Assessment::kind(assessment), AssessmentKind::Final) {
                basic_ostream::shl_i32(
                    print_str(os as *mut basic_ostream, c"v".as_ptr()),
                    FinalAssessment::virtual_register(FinalAssessment::cast(assessment)),
                );
            } else {
                print_str(os as *mut basic_ostream, c"P".as_ptr());
            }
            if ne_tree_const_iterator::<InstructionOperand, __tree_node<InstructionOperand, InstructionOperand>>(
                SetInstructionOperandZoneAllocator::find_const::<
                    __tree_node<InstructionOperand, InstructionOperand>,
                    __lazy_synth_three_way_comparator<OperandAsKeyLess, InstructionOperand>,
                    (),
                >(
                    Self::stale_ref_stack_slots_const(this) as *const SetInstructionOperandZoneAllocator, &raw const op
                ),
                SetInstructionOperandZoneAllocator::end_const(
                    Self::stale_ref_stack_slots_const(this) as *const SetInstructionOperandZoneAllocator
                ),
            ) {
                print_str(os as *mut basic_ostream, c" (stale reference)".as_ptr());
            }
            basic_ostream::shl(os as *mut basic_ostream, Some(endl));
            __map_const_iterator::<TreeConstIteratorInstructionOperandValueTypeAssessment>::inc(&raw mut begin);
        }
        basic_ostream::shl(os as *mut basic_ostream, Some(endl));
    }
}

impl RegisterAllocatorVerifier {
    pub unsafe fn create_for_block(this: *mut Self, block: *const InstructionBlock) -> *mut BlockAssessments {
        let current_block_id = InstructionBlock::rpo_number(block);
        let ret_ = Zone::make_block_assessments(
            Self::zone(this),
            Self::zone(this),
            Self::spill_slot_delta(this),
            (*this).sequence,
        );
        if InstructionBlock::predecessor_count(block) == 0 {
            // TODO(mtrofin): the following check should hold, however, in certain
            // unit tests it is invalidated by the last block. Investigate and
            // normalize the CFG.
            // CHECK_EQ(0, current_block_id.to_int());
            // The phi size test below is because we can, technically, have phi
            // instructions with one argument. Some tests expose that, too.
        } else if InstructionBlock::predecessor_count(block) == 1
            && ZoneVector::<*mut PhiInstruction>::empty(InstructionBlock::phis(block))
        {
            let prev_block = *MapBlockAssessments::index(
                &raw mut (*this).assessments.base,
                ZoneVector::<RpoNumber>::index_const(InstructionBlock::predecessors_const(block), 0),
            ) as *const BlockAssessments;
            BlockAssessments::copy_from(ret_, prev_block);
        } else {
            let range = InstructionBlock::predecessors_const(block);
            for pred_id in
                rt::values(ZoneVector::<RpoNumber>::begin_const(range), ZoneVector::<RpoNumber>::end_const(range))
            {
                // For every operand coming from any of the predecessors, create an
                // Unfinalized assessment.
                let iterator = MapBlockAssessments::find(&raw mut (*this).assessments.base, &raw const pred_id);
                if eq::<RpoNumber, *mut BlockAssessments, TreeNodeBlockAssessments>(
                    iterator,
                    MapBlockAssessments::end(&raw mut (*this).assessments.base),
                ) {
                    // This block is the head of a loop, and this predecessor is the
                    // loopback
                    // arc.
                    // Validate this is a loop case, otherwise the CFG is malformed.
                    check!(pred_id.ge(current_block_id), c"pred_id >= current_block_id");
                    check!(InstructionBlock::is_loop_header(block), c"block->IsLoopHeader()");
                    continue;
                }
                let pred_assessments = (*__map_iterator::<TreeIteratorBlockAssessments>::arrow(&raw const iterator))
                    .second as *const BlockAssessments;
                check_not_null!(pred_assessments, c"(pred_assessments) != nullptr");
                BlockAssessments::update_max_stack_slot_width(
                    ret_,
                    BlockAssessments::max_stack_slot_width(pred_assessments),
                );
                let range_2 = BlockAssessments::map_const(pred_assessments);
                let mut begin = MapAssessment::begin_const(range_2 as *const MapAssessment);
                let end = MapAssessment::end_const(range_2 as *const MapAssessment);
                while map::ne_tree_const_iterator::<InstructionOperand, *mut Assessment, TreeNodeAssessment>(begin, end)
                {
                    let pair = *__map_const_iterator::<TreeConstIteratorInstructionOperandValueTypeAssessment>::deref(
                        &raw const begin,
                    );
                    let operand = pair.first;
                    let existing = MapAssessment::find_instruction_operand(
                        BlockAssessments::map(ret_) as *mut MapAssessment,
                        &raw const operand,
                    );
                    if eq::<InstructionOperand, *mut Assessment, TreeNodeAssessment>(
                        existing,
                        MapAssessment::end(BlockAssessments::map(ret_) as *mut MapAssessment),
                    ) {
                        MapAssessment::insert_2::<
                            *mut PendingAssessment,
                            pair<InstructionOperand, *mut PendingAssessment>,
                            (),
                            (),
                        >(BlockAssessments::map(ret_) as *mut MapAssessment, &mut {
                            let a = Zone::make_pending_assessment(Self::zone(this), Self::zone(this), block, operand);
                            make_pair::<InstructionOperand, *mut PendingAssessment>(operand, a)
                        });
                    } else if InstructionOperand::is_any_stack_slot(&raw const operand)
                        && LocationOperand::cast_instruction_operand(&raw const operand).num_stack_slots()
                            > LocationOperand::cast_instruction_operand(
                                &raw const (*__map_iterator::<TreeIteratorAssessment>::arrow(&raw const existing))
                                    .first,
                            )
                            .num_stack_slots()
                    {
                        let assessment = (*__map_iterator::<TreeIteratorAssessment>::arrow(&raw const existing)).second;
                        MapAssessment::erase(BlockAssessments::map(ret_) as *mut MapAssessment, existing);
                        MapAssessment::insert_pair::<LazySynthThreeWayComparatorAssessment, ()>(
                            BlockAssessments::map(ret_) as *mut MapAssessment,
                            &mut make_pair::<InstructionOperand, *mut Assessment>(operand, assessment),
                        );
                    }
                    __map_const_iterator::<TreeConstIteratorInstructionOperandValueTypeAssessment>::inc(&raw mut begin);
                }
                // Any references stack slots that became stale in predecessors will be
                // stale here.
                SetInstructionOperandZoneAllocator::insert_with_last::<TreeConstIteratorInstructionOperand, (), ()>(
                    BlockAssessments::stale_ref_stack_slots(ret_) as *mut SetInstructionOperandZoneAllocator,
                    SetInstructionOperandZoneAllocator::begin_const(BlockAssessments::stale_ref_stack_slots_const(
                        pred_assessments,
                    )
                        as *const SetInstructionOperandZoneAllocator),
                    SetInstructionOperandZoneAllocator::end_const(BlockAssessments::stale_ref_stack_slots_const(
                        pred_assessments,
                    )
                        as *const SetInstructionOperandZoneAllocator),
                );
            }
        }
        ret_
    }

    /// Prove that this operand is an alias of this virtual register in the given
    /// block. Update the assessment if that's the case.
    pub unsafe fn validate_pending_assessment(
        this: *mut Self,
        block_id: RpoNumber,
        assessment: *mut PendingAssessment,
        virtual_register: i32,
    ) {
        if PendingAssessment::is_alias_of(assessment, virtual_register) {
            return;
        }
        // When validating a pending assessment, it is possible some of the
        // assessments for the original operand (the one where the assessment was
        // created for first) are also pending. To avoid recursion, we use a work
        // list. To deal with cycles, we keep a set of seen nodes.
        rt::object!(
            local_zone = Zone::construct(Zone::allocator(Self::zone(this)), c"ValidatePendingAssessment".as_ptr())
        );
        rt::scoped!(ZoneQueuePendingAssessment, worklist = ZoneQueuePendingAssessment::new(local_zone));
        rt::object!(seen = ZoneSetRpoNumber::construct(local_zone));
        QueuePendingAssessment::push_move_move::<32>(
            &raw mut worklist.base,
            &mut pair::<*const PendingAssessment, i32>::from_pair_move_i32(make_pair::<*mut PendingAssessment, i32>(
                assessment,
                virtual_register,
            )),
        );
        SetRpoNumberZoneAllocator::insert::<__tree_node_2<RpoNumber>, (), (), ()>(
            seen as *mut SetRpoNumberZoneAllocator,
            &raw const block_id,
        );
        while !QueuePendingAssessment::empty_2(&raw const worklist.base) {
            let work = *QueuePendingAssessment::front_pending_assessment(&raw mut worklist.base);
            let current_assessment = work.first;
            let current_virtual_register = work.second;
            let current_operand = PendingAssessment::operand(current_assessment);
            QueuePendingAssessment::pop::<32>(&raw mut worklist.base);
            let origin = PendingAssessment::origin(current_assessment);
            check!(
                InstructionBlock::predecessor_count(origin) > 1
                    || !ZoneVector::<*mut PhiInstruction>::empty(InstructionBlock::phis(origin)),
                c"origin->PredecessorCount() > 1 || !origin->phis().empty()"
            );
            // Check if the virtual register is a phi first, instead of relying on
            // the incoming assessments. In particular, this handles the case
            // v1 = phi v0 v0, which structurally is identical to v0 having been
            // defined at the top of a diamond, and arriving at the node joining the
            // diamond's branches.
            let mut phi: *const PhiInstruction = std::ptr::null::<PhiInstruction>();
            let range = InstructionBlock::phis(origin);
            for at_1 in rt::each(
                ZoneVector::<*mut PhiInstruction>::begin_const(range),
                ZoneVector::<*mut PhiInstruction>::end_const(range),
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
                    *ZoneVector::<i32>::index_const(PhiInstruction::operands(phi), op_index as usize)
                } else {
                    current_virtual_register
                };
                op_index = op_index.wrapping_add(1);
                let pred_assignment = MapBlockAssessments::find(&raw mut (*this).assessments.base, &raw const pred);
                if eq::<RpoNumber, *mut BlockAssessments, TreeNodeBlockAssessments>(
                    pred_assignment,
                    MapBlockAssessments::end(&raw mut (*this).assessments.base),
                ) {
                    check!(InstructionBlock::is_loop_header(origin), c"origin->IsLoopHeader()");
                    let PairRpoNumberValueTypeTreeIteratorMapIterator { first: todo_iter, second: inserted } =
                        MapDelayedAssessments::try_emplace_rpo_number(
                            &raw mut (*this).outstanding_assessments.base,
                            &raw const pred,
                        );
                    let set = &raw mut (*__map_iterator::<TreeIteratorDelayedAssessments>::arrow(&raw const todo_iter))
                        .second;
                    if inserted {
                        *set = Zone::make_zone::<DelayedAssessments>(Self::zone(this), Self::zone(this));
                    }
                    DelayedAssessments::add_delayed_assessment(*set, current_operand, expected);
                    continue;
                }
                let pred_assessments =
                    (*__map_iterator::<TreeIteratorBlockAssessments>::arrow(&raw const pred_assignment)).second
                        as *const BlockAssessments;
                let found_contribution = MapAssessment::find_const::<LazySynthThreeWayComparatorAssessment, ()>(
                    BlockAssessments::map_const(pred_assessments) as *const MapAssessment,
                    &raw const current_operand,
                );
                check!(
                    map::ne_tree_const_iterator::<InstructionOperand, *mut Assessment, TreeNodeAssessment>(
                        found_contribution,
                        MapAssessment::end_const(BlockAssessments::map_const(pred_assessments) as *const MapAssessment)
                    ),
                    c"found_contribution != pred_assessments->map().end()"
                );
                let contribution =
                    (*__map_const_iterator::<TreeConstIteratorInstructionOperandValueTypeAssessment>::arrow(
                        &raw const found_contribution,
                    ))
                    .second;
                match Assessment::kind(contribution) {
                    AssessmentKind::Final => {
                        check_eq!(
                            FinalAssessment::virtual_register(FinalAssessment::cast(contribution)),
                            expected,
                            c"FinalAssessment::cast(contribution)->virtual_register() == expected"
                        );
                    }
                    AssessmentKind::Pending => {
                        // This happens if we have a diamond feeding into another one, and
                        // the inner one never being used - other than for carrying the value.
                        let next = PendingAssessment::cast(contribution) as *const PendingAssessment;
                        let inserted = SetRpoNumberZoneAllocator::insert::<__tree_node_2<RpoNumber>, (), (), ()>(
                            seen as *mut SetRpoNumberZoneAllocator,
                            &raw const pred,
                        )
                        .second;
                        if inserted {
                            QueuePendingAssessment::push_move_move::<32>(
                                &raw mut worklist.base,
                                &mut pair::<*const PendingAssessment, i32>::with_u1(next, expected),
                            );
                        }
                        // Note that we do not want to finalize pending assessments at the
                        // beginning of a block - which is the information we'd have
                        // available here. This is because this operand may be reused to
                        // define duplicate phis.
                    }
                }
            }
        }
        PendingAssessment::add_alias(assessment, virtual_register);
    }

    pub unsafe fn validate_use(
        this: *mut Self,
        block_id: RpoNumber,
        current_assessments: *mut BlockAssessments,
        op: InstructionOperand,
        virtual_register: i32,
    ) {
        let iterator = MapAssessment::find_instruction_operand(
            BlockAssessments::map(current_assessments) as *mut MapAssessment,
            &raw const op,
        );
        // We should have seen this operand before.
        check!(
            ne::<InstructionOperand, *mut Assessment, TreeNodeAssessment>(
                iterator,
                MapAssessment::end(BlockAssessments::map(current_assessments) as *mut MapAssessment)
            ),
            c"iterator != current_assessments->map().end()"
        );
        let assessment = (*__map_iterator::<TreeIteratorAssessment>::arrow(&raw const iterator)).second;
        // The operand shouldn't be a stale reference stack slot.
        check!(
            !BlockAssessments::is_stale_reference_stack_slot(
                current_assessments,
                op,
                optional::<i32>::from_v_ref(virtual_register)
            ),
            c"!current_assessments->IsStaleReferenceStackSlot(op, virtual_register)"
        );
        match Assessment::kind(assessment) {
            AssessmentKind::Final => {
                check_eq!(
                    FinalAssessment::virtual_register(FinalAssessment::cast(assessment)),
                    virtual_register,
                    c"FinalAssessment::cast(assessment)->virtual_register() == virtual_register"
                );
            }
            AssessmentKind::Pending => {
                let pending = PendingAssessment::cast(assessment);
                Self::validate_pending_assessment(this, block_id, pending, virtual_register);
            }
        }
    }

    /// Disable coverage tracing for `verify_gap_moves` and methods called from this.
    /// This speeds up many large fuzzer test cases, and coverage of these
    /// verification methods is not helpful for covering the code better.
    pub unsafe fn verify_gap_moves(this: *mut Self) {
        check!(MapBlockAssessments::empty(&raw const (*this).assessments.base), c"assessments_.empty()");
        check!(
            MapDelayedAssessments::empty(&raw const (*this).outstanding_assessments.base),
            c"outstanding_assessments_.empty()"
        );
        let block_count =
            ZoneVector::<*mut InstructionBlock>::size(InstructionSequence::instruction_blocks(Self::sequence(this)));
        for block_index in 0..block_count {
            let block = *ZoneVector::<*mut InstructionBlock>::index_const(
                InstructionSequence::instruction_blocks(Self::sequence(this)),
                block_index,
            ) as *const InstructionBlock;
            let block_assessments = Self::create_for_block(this, block);
            let mut instr_index = InstructionBlock::code_start(block);
            while instr_index < InstructionBlock::code_end(block) {
                let instr_constraint =
                    ZoneVector::<InstructionConstraint>::index(&raw mut (*this).constraints, instr_index as usize)
                        as *const InstructionConstraint;
                let instr = (*instr_constraint).instruction;
                BlockAssessments::perform_moves(block_assessments, instr);
                let op_constraints =
                    (*instr_constraint).operand_constraints as *const RegisterAllocatorVerifierOperandConstraint;
                let mut count: usize = 0;
                let mut i: usize = 0;
                while i < Instruction::input_count(instr) {
                    'next: {
                        if matches!((*op_constraints.add(count)).type_, ConstraintType::Immediate) {
                            break 'next;
                        }
                        let virtual_register = (*op_constraints.add(count)).virtual_register;
                        let op = *Instruction::input_at(instr, i);
                        Self::validate_use(
                            this,
                            InstructionBlock::rpo_number(block),
                            block_assessments,
                            op,
                            virtual_register,
                        );
                    }
                    i += 1;
                    count = count.wrapping_add(1);
                }
                let mut i: usize = 0;
                while i < Instruction::temp_count(instr) {
                    BlockAssessments::drop(block_assessments, *Instruction::temp_at(instr, i));
                    i += 1;
                    count = count.wrapping_add(1);
                }
                if Instruction::is_call(instr) {
                    BlockAssessments::drop_registers(block_assessments);
                }
                if Instruction::has_reference_map(instr) {
                    BlockAssessments::check_reference_map(block_assessments, Instruction::reference_map(instr));
                }
                let mut i: usize = 0;
                while i < Instruction::output_count(instr) {
                    let virtual_register = (*op_constraints.add(count)).virtual_register;
                    BlockAssessments::add_definition(
                        block_assessments,
                        *Instruction::output_at(instr, i),
                        virtual_register,
                    );
                    if matches!((*op_constraints.add(count)).type_, ConstraintType::RegisterAndSlot) {
                        let reg_op = AllocatedOperand::cast_2(Instruction::output_at(instr, i));
                        let rep = (*reg_op).base.representation();
                        let stack_op = AllocatedOperand::make(
                            Self::zone(this),
                            LocationKind::STACK_SLOT,
                            rep,
                            (*op_constraints.add(i)).spilled_slot,
                        ) as *const AllocatedOperand;
                        BlockAssessments::add_definition(block_assessments, (*stack_op).base.base, virtual_register);
                    }
                    i += 1;
                    count = count.wrapping_add(1);
                }
                instr_index += 1;
            }
            // Now commit the assessments for this block. If there are any delayed
            // assessments, validate_pending_assessment should see this block, too.
            *MapBlockAssessments::index_move(
                &raw mut (*this).assessments.base,
                &mut InstructionBlock::rpo_number(block),
            ) = block_assessments;
            let todo_iter = MapDelayedAssessments::find(
                &raw mut (*this).outstanding_assessments.base,
                &InstructionBlock::rpo_number(block),
            );
            if eq::<RpoNumber, *mut DelayedAssessments, TreeNodeDelayedAssessments>(
                todo_iter,
                MapDelayedAssessments::end(&raw mut (*this).outstanding_assessments.base),
            ) {
                continue;
            }
            let todo = (*__map_iterator::<TreeIteratorDelayedAssessments>::arrow(&raw const todo_iter)).second;
            let range = DelayedAssessments::map(todo);
            let mut begin = MapI32InstructionOperand::begin_const(range as *const MapI32InstructionOperand);
            let end = MapI32InstructionOperand::end_const(range as *const MapI32InstructionOperand);
            while map::ne_tree_const_iterator::<InstructionOperand, i32, TreeNodeI32InstructionOperand>(begin, end) {
                let pair =
                    *__map_const_iterator::<TreeConstIteratorInstructionOperandValueTypeI32>::deref(&raw const begin);
                let op = pair.first;
                let vreg = pair.second;
                let found_op = MapAssessment::find_instruction_operand(
                    BlockAssessments::map(block_assessments) as *mut MapAssessment,
                    &raw const op,
                );
                check!(
                    ne::<InstructionOperand, *mut Assessment, TreeNodeAssessment>(
                        found_op,
                        MapAssessment::end(BlockAssessments::map(block_assessments) as *mut MapAssessment)
                    ),
                    c"found_op != block_assessments->map().end()"
                );
                // This block is a jump back to the loop header, ensure that the op hasn't
                // become a stale reference during the blocks in the loop.
                check!(
                    !BlockAssessments::is_stale_reference_stack_slot(
                        block_assessments,
                        op,
                        optional::<i32>::from_v_ref(vreg)
                    ),
                    c"!block_assessments->IsStaleReferenceStackSlot(op, vreg)"
                );
                match Assessment::kind((*__map_iterator::<TreeIteratorAssessment>::arrow(&raw const found_op)).second) {
                    AssessmentKind::Final => {
                        check_eq!(
                            FinalAssessment::virtual_register(FinalAssessment::cast(
                                (*__map_iterator::<TreeIteratorAssessment>::arrow(&raw const found_op)).second
                            )),
                            vreg,
                            c"FinalAssessment::cast(found_op->second)->virtual_register() == vreg"
                        );
                    }
                    AssessmentKind::Pending => {
                        Self::validate_pending_assessment(
                            this,
                            InstructionBlock::rpo_number(block),
                            PendingAssessment::cast(
                                (*__map_iterator::<TreeIteratorAssessment>::arrow(&raw const found_op)).second,
                            ),
                            vreg,
                        );
                    }
                }
                __map_const_iterator::<TreeConstIteratorInstructionOperandValueTypeI32>::inc(&raw mut begin);
            }
        }
    }
}

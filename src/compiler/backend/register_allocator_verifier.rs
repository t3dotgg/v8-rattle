// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/register-allocator-verifier.cc, src/compiler/backend/register-allocator-verifier.h

use crate::lib::map;
use crate::lib::functional::less;
use crate::lib::map::{MapConstIteratorAssessment, eq, ne};
use crate::lib::optional::{NULLOPT, optional_2};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::set::{SetInstructionOperandZoneAllocator, SetRpoNumberZoneAllocator, SetZoneIntAllocator};
use crate::lib::tree::ne_tree_const_iterator;
use crate::lib::utility::{make_pair, pair};
use crate::src::base::logging::{check, check_eq, check_lt_2, check_not_null, check_null, check_with_msg_2, v8_fatal};
use crate::src::codegen::machine_type::{MachineRepresentation, can_be_tagged_or_compressed_pointer, element_size_log2_of};
use crate::src::common::globals::MIN_INT;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, BasicPolicy, ConstantOperand, ExtendedPolicy, GapPosition, ImmediateOperand, ImmediateType,
    Instruction, InstructionBlock, InstructionOperand, InstructionSequence, LocationKind, LocationOperand,
    ParallelMove, PhiInstruction, ReferenceMap, RpoNumber, UnallocatedOperand, print_instruction_operand,
};
use crate::src::compiler::frame::Frame;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneMap, ZoneQueue, ZoneSetI32, ZoneSetInstructionOperand, ZoneSetRpoNumber, ZoneVector,
};
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn kind(&self) -> AssessmentKind { self.kind }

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
    pub origin: Ptr<InstructionBlock>,
    pub operand: InstructionOperand,
    pub aliases: ZoneSetI32,
}

rt::derives!(PendingAssessment, base: Assessment);

impl PendingAssessment {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>, origin: Ptr<InstructionBlock>, operand: InstructionOperand) {
        *self.p().cast::<Assessment>().m() = Assessment::new(AssessmentKind::Pending);
        self.m().origin = origin;
        self.m().operand = operand;
        self.aliases.construct(zone);
    }

    #[inline]
    pub unsafe fn cast(assessment: Ptr<Assessment>) -> Ptr<Self> {
        check!(matches!(assessment.kind(), AssessmentKind::Pending), c"assessment->kind() == Pending");
        assessment.cast()
    }

    #[inline]
    pub unsafe fn origin(&self) -> Ptr<InstructionBlock> { self.origin }

    #[inline]
    pub unsafe fn operand(&self) -> InstructionOperand { self.operand }

    #[inline]
    pub unsafe fn is_alias_of(&self, vreg: i32) -> bool { SetZoneIntAllocator::count(&self.aliases, vreg.p()) > 0 }

    #[inline]
    pub unsafe fn add_alias(&self, vreg: i32) { SetZoneIntAllocator::insert_copy_2(&self.aliases, vreg.p()); }
}

/// FinalAssessments are associated to operands that we know to be a certain
/// virtual register.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalAssessment {
    pub base: Assessment,
    pub virtual_register: i32,
}

rt::derives!(FinalAssessment, base: Assessment);

impl FinalAssessment {
    #[inline]
    pub unsafe fn new(virtual_register: i32) -> Self {
        Self { base: Assessment::new(AssessmentKind::Final), virtual_register }
    }

    #[inline]
    pub unsafe fn virtual_register(&self) -> i32 { self.virtual_register }

    #[inline]
    pub unsafe fn cast(assessment: Ptr<Assessment>) -> Ptr<Self> {
        check!(matches!(assessment.kind(), AssessmentKind::Final), c"assessment->kind() == Final");
        assessment.cast()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandAsKeyLess {
    pub _empty: u8,
}

impl OperandAsKeyLess {
    #[inline]
    pub unsafe fn call(self, a: Ptr<InstructionOperand>, b: Ptr<InstructionOperand>) -> bool {
        a.compare_canonicalized(b)
    }
}

/// Assessments associated with a basic block.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockAssessments {
    pub map: ZoneMap<InstructionOperand, Ptr<Assessment>, OperandAsKeyLess>,
    pub map_for_moves: ZoneMap<InstructionOperand, Ptr<Assessment>, OperandAsKeyLess>,
    /// TODOC(dmercadier): how do stack slots become stale exactly? What are the
    /// implications of a stack slot being stale?
    pub stale_ref_stack_slots: ZoneSetInstructionOperand,
    pub spill_slot_delta: i32,
    pub max_stack_slot_width: i32,
    pub zone: Ptr<Zone>,
    pub sequence: Ptr<InstructionSequence>,
}

impl BlockAssessments {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(&self) {
        self.stale_ref_stack_slots.destroy();
        self.map_for_moves.destroy();
        self.map.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>, spill_slot_delta: i32, sequence: Ptr<InstructionSequence>) {
        self.map.construct(zone);
        self.map_for_moves.construct(zone);
        self.stale_ref_stack_slots.construct(zone);
        self.m().spill_slot_delta = spill_slot_delta;
        self.m().max_stack_slot_width = 1;
        self.m().zone = zone;
        self.m().sequence = sequence;
    }

    #[inline]
    pub unsafe fn drop_(&self, operand: InstructionOperand) {
        if operand.is_any_stack_slot() {
            self.drop_interfering_stack_slots(operand);
            return;
        }
        self.map.erase_value(operand.p());
        SetInstructionOperandZoneAllocator::erase_value(&self.stale_ref_stack_slots, operand.p());
    }

    #[inline]
    pub unsafe fn add_definition(&self, operand: InstructionOperand, virtual_register: i32) {
        if operand.is_any_stack_slot() {
            self.drop_interfering_stack_slots(operand);
        } else {
            let existent = self.map.find_mut(operand.p());
            if ne(existent, self.map.end_mut()) {
                // Drop the assignment
                self.map.erase(existent);
                // Destination operand is no longer a stale reference.
                SetInstructionOperandZoneAllocator::erase_value(&self.stale_ref_stack_slots, operand.p());
            }
        }
        self.map.insert_2::<pair<InstructionOperand, Ptr<FinalAssessment>>, Ptr<FinalAssessment>>(Ptr::to(&mut {
            let a = self.zone.make(FinalAssessment::new(virtual_register));
            make_pair::<Ptr<InstructionOperand>, Ptr<FinalAssessment>, _, _, InstructionOperand, Ptr<FinalAssessment>>(
                operand, a,
            )
        }));
    }

    #[inline]
    pub unsafe fn copy_from(&self, other: Ptr<Self>) {
        check!(self.map.empty(), c"map_.empty()");
        check!(
            SetInstructionOperandZoneAllocator::empty(&self.stale_ref_stack_slots),
            c"stale_ref_stack_slots_.empty()"
        );
        check_not_null!(other, c"(other) != nullptr");
        self.map.insert_with_last::<MapConstIteratorAssessment>(other.map.begin(), other.map.end());
        SetInstructionOperandZoneAllocator::insert_copy_with_last(
            &self.stale_ref_stack_slots,
            SetInstructionOperandZoneAllocator::begin(&other.stale_ref_stack_slots),
            SetInstructionOperandZoneAllocator::end(&other.stale_ref_stack_slots),
        );
        self.m().max_stack_slot_width = other.max_stack_slot_width;
    }

    #[inline]
    pub unsafe fn max_stack_slot_width(&self) -> i32 { self.max_stack_slot_width }

    #[inline]
    pub unsafe fn update_max_stack_slot_width(&self, width: i32) {
        self.m().max_stack_slot_width = self.max_stack_slot_width.max(width);
    }

    #[inline]
    pub unsafe fn map_mut(&self) -> Ptr<ZoneMap<InstructionOperand, Ptr<Assessment>, OperandAsKeyLess>> { self.map.p() }

    #[inline]
    pub unsafe fn map(&self) -> Ptr<ZoneMap<InstructionOperand, Ptr<Assessment>, OperandAsKeyLess>> { self.map.p() }

    #[inline]
    pub unsafe fn stale_ref_stack_slots_mut(&self) -> Ptr<ZoneSetInstructionOperand> { self.stale_ref_stack_slots.p() }

    #[inline]
    pub unsafe fn stale_ref_stack_slots(&self) -> Ptr<ZoneSetInstructionOperand> { self.stale_ref_stack_slots.p() }

    #[inline]
    pub unsafe fn spill_slot_delta(&self) -> i32 { self.spill_slot_delta }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for BlockAssessments {
    #[inline(always)]
    unsafe fn destroy(this: *mut BlockAssessments) { BlockAssessments::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorVerifier {
    pub zone: Ptr<Zone>,
    pub sequence: Ptr<InstructionSequence>,
    pub constraints: ZoneVector<InstructionConstraint>,
    pub assessments: ZoneMap<RpoNumber, Ptr<BlockAssessments>, less<RpoNumber>>,
    pub outstanding_assessments: ZoneMap<RpoNumber, Ptr<DelayedAssessments>, less<RpoNumber>>,
    pub spill_slot_delta: i32,
    /// TODO(chromium:725559): remove after we understand this bug's root cause.
    pub caller_info: Ptr<i8>,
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
    pub instruction: Ptr<Instruction>,
    pub operand_constaints_size: usize,
    pub operand_constraints: Ptr<RegisterAllocatorVerifierOperandConstraint>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedAssessments {
    pub map: ZoneMap<InstructionOperand, i32, OperandAsKeyLess>,
}

impl DelayedAssessments {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) { self.map.construct(zone); }

    #[inline]
    pub unsafe fn map(&self) -> Ptr<ZoneMap<InstructionOperand, i32, OperandAsKeyLess>> { self.map.p() }

    #[inline]
    pub unsafe fn add_delayed_assessment(&self, op: InstructionOperand, vreg: i32) {
        let it = self.map.find_mut(op.p());
        if eq(it, self.map.end_mut()) {
            self.map.insert(Ptr::to(
                &mut make_pair::<Ptr<InstructionOperand>, Ptr<i32>, _, _, InstructionOperand, i32>(op, vreg),
            ));
        } else {
            check_eq!(it.arrow().second, vreg, c"it->second == vreg");
        }
    }
}

impl RegisterAllocatorVerifier {
    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }

    #[inline]
    pub unsafe fn sequence(&self) -> Ptr<InstructionSequence> { self.sequence }

    #[inline]
    pub unsafe fn constraints(&self) -> Ptr<ZoneVector<InstructionConstraint>> { self.constraints.p() }

    #[inline]
    pub unsafe fn spill_slot_delta(&self) -> i32 { self.spill_slot_delta }
}

pub unsafe fn operand_count(instr: Ptr<Instruction>) -> usize {
    instr.input_count().wrapping_add(instr.output_count()).wrapping_add(instr.temp_count())
}

pub unsafe fn verify_empty_gaps(instr: Ptr<Instruction>) {
    let mut i = GapPosition::FIRST_GAP_POSITION as i32;
    while i <= GapPosition::LAST_GAP_POSITION as i32 {
        let inner_pos = GapPosition::from_raw(i as u32);
        check_null!(instr.get_parallel_move(inner_pos), c"(instr->GetParallelMove(inner_pos)) == nullptr");
        i += 1;
    }
}

pub unsafe fn verify_allocated_gaps(instr: Ptr<Instruction>, caller_info: Ptr<i8>) {
    let mut i = GapPosition::FIRST_GAP_POSITION as i32;
    while i <= GapPosition::LAST_GAP_POSITION as i32 {
        'next: {
            let inner_pos = GapPosition::from_raw(i as u32);
            let moves = instr.get_parallel_move(inner_pos);
            if moves.is_null() {
                break 'next;
            }
            for at_1 in rt::each(moves.begin(), moves.end()) {
                let move_ = *at_1;
                if move_.is_redundant() {
                    continue;
                }
                check_with_msg_2!(move_.source().is_allocated() || move_.source().is_constant(), caller_info);
                check_with_msg_2!(move_.destination().is_allocated(), caller_info);
            }
        }
        i += 1;
    }
}

pub unsafe fn get_value(imm: Ptr<ImmediateOperand>) -> i32 {
    match imm.type_() {
        ImmediateType::INLINE_INT32 => imm.inline_int32_value(),
        ImmediateType::INLINE_INT64 => imm.inline_int64_value() as i32,
        ImmediateType::INDEXED_RPO | ImmediateType::INDEXED_IMM => imm.indexed_value(),
    }
}

impl RegisterAllocatorVerifier {
    pub unsafe fn construct(&self, zone: Ptr<Zone>, sequence: Ptr<InstructionSequence>, frame: Ptr<Frame>) {
        self.m().zone = zone;
        self.m().sequence = sequence;
        self.m().constraints = ZoneVector::<InstructionConstraint>::new(zone);
        self.assessments.construct(zone);
        self.outstanding_assessments.construct(zone);
        self.m().spill_slot_delta = frame.get_total_frame_slot_count().wrapping_sub(frame.get_spill_slot_count());
        self.m().caller_info = Ptr::null();
        self.constraints.reserve(sequence.instructions().size());
        // TODO(dcarney): model unique constraints.
        // Construct OperandConstraints for all InstructionOperands, eliminating
        // SameAsInput along the way.
        let range = sequence.instructions();
        for at_1 in rt::each(range.begin(), range.end()) {
            let instr = *at_1;
            // All gaps should be totally unallocated at this point.
            verify_empty_gaps(instr);
            let operand_count = self::operand_count(instr);
            let op_constraints = zone.allocate_array::<RegisterAllocatorVerifierOperandConstraint>(operand_count);
            let mut count: usize = 0;
            let mut i: usize = 0;
            while i < instr.input_count() {
                self.build_constraint(instr.input_at(i), op_constraints.add(count));
                Self::verify_input(op_constraints.add(count));
                i += 1;
                count = count.wrapping_add(1);
            }
            let mut i: usize = 0;
            while i < instr.temp_count() {
                self.build_constraint(instr.temp_at(i), op_constraints.add(count));
                Self::verify_temp(op_constraints.add(count));
                i += 1;
                count = count.wrapping_add(1);
            }
            let mut i: usize = 0;
            while i < instr.output_count() {
                self.build_constraint(instr.output_at(i), op_constraints.add(count));
                if matches!(op_constraints.add(count).type_, ConstraintType::SameAsInput) {
                    let input_index = op_constraints.add(count).value;
                    check_lt_2!(input_index, instr.input_count(), c"input_index < instr->InputCount()");
                    op_constraints.add(count).m().type_ = op_constraints.offset(input_index as isize).type_;
                    op_constraints.add(count).m().value = op_constraints.offset(input_index as isize).value;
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
            self.constraints().push_back_copy(instr_constraint.p());
        }
    }

    pub unsafe fn verify_input(constraint: Ptr<RegisterAllocatorVerifierOperandConstraint>) {
        let _cmp = !matches!(constraint.type_, ConstraintType::SameAsInput);
        rt::check!(_cmp, v8_fatal, c"kSameAsInput != constraint.type_");
        if !matches!(constraint.type_, ConstraintType::Immediate) {
            let _cmp = InstructionOperand::INVALID_VIRTUAL_REGISTER != constraint.virtual_register;
            rt::check!(_cmp, v8_fatal, c"InstructionOperand::kInvalidVirtualRegister != constraint.virtual_register_");
        }
    }

    pub unsafe fn verify_temp(constraint: Ptr<RegisterAllocatorVerifierOperandConstraint>) {
        let _cmp = !matches!(constraint.type_, ConstraintType::SameAsInput);
        rt::check!(_cmp, v8_fatal, c"kSameAsInput != constraint.type_");
        let _cmp = !matches!(constraint.type_, ConstraintType::Immediate);
        rt::check!(_cmp, v8_fatal, c"kImmediate != constraint.type_");
        let _cmp = !matches!(constraint.type_, ConstraintType::Constant);
        rt::check!(_cmp, v8_fatal, c"kConstant != constraint.type_");
    }

    pub unsafe fn verify_output(constraint: Ptr<RegisterAllocatorVerifierOperandConstraint>) {
        let _cmp = !matches!(constraint.type_, ConstraintType::Immediate);
        rt::check!(_cmp, v8_fatal, c"kImmediate != constraint.type_");
        let _cmp = InstructionOperand::INVALID_VIRTUAL_REGISTER != constraint.virtual_register;
        rt::check!(_cmp, v8_fatal, c"InstructionOperand::kInvalidVirtualRegister != constraint.virtual_register_");
    }

    pub unsafe fn verify_assignment(&self, caller_info: Ptr<i8>) {
        self.m().caller_info = caller_info;
        check!(
            self.sequence().instructions().size() == self.constraints().size(),
            c"sequence()->instructions().size() == constraints()->size()"
        );
        let mut instr_it = self.sequence().begin();
        let range = self.constraints();
        for instr_constraint in rt::each(range.begin_mut(), range.end_mut()) {
            let instr = instr_constraint.instruction;
            // All gaps should be totally allocated at this point.
            verify_allocated_gaps(instr, self.caller_info);
            let operand_count = instr_constraint.operand_constaints_size;
            let op_constraints = instr_constraint.operand_constraints;
            check_eq!(instr, *instr_it, c"instr == *instr_it");
            check!(operand_count == self::operand_count(instr), c"operand_count == OperandCount(instr)");
            let mut count: usize = 0;
            let mut i: usize = 0;
            while i < instr.input_count() {
                self.check_constraint(instr.input_at(i), op_constraints.add(count));
                i += 1;
                count = count.wrapping_add(1);
            }
            let mut i: usize = 0;
            while i < instr.temp_count() {
                self.check_constraint(instr.temp_at(i), op_constraints.add(count));
                i += 1;
                count = count.wrapping_add(1);
            }
            let mut i: usize = 0;
            while i < instr.output_count() {
                self.check_constraint(instr.output_at(i), op_constraints.add(count));
                i += 1;
                count = count.wrapping_add(1);
            }
            instr_it = instr_it.add(1);
        }
    }

    pub unsafe fn build_constraint(
        &self,
        op: Ptr<InstructionOperand>,
        constraint: Ptr<RegisterAllocatorVerifierOperandConstraint>,
    ) {
        constraint.m().value = MIN_INT;
        constraint.m().virtual_register = InstructionOperand::INVALID_VIRTUAL_REGISTER;
        if op.is_constant() {
            constraint.m().type_ = ConstraintType::Constant;
            constraint.m().value = ConstantOperand::cast(op).virtual_register();
            constraint.m().virtual_register = constraint.value;
        } else if op.is_immediate() {
            let imm = ImmediateOperand::cast(op);
            constraint.m().type_ = ConstraintType::Immediate;
            constraint.m().value = get_value(imm);
        } else {
            check!(op.is_unallocated(), c"op->IsUnallocated()");
            let unallocated = UnallocatedOperand::cast(op);
            let vreg = unallocated.virtual_register();
            constraint.m().virtual_register = vreg;
            if matches!(unallocated.basic_policy(), BasicPolicy::FIXED_SLOT) {
                constraint.m().type_ = ConstraintType::FixedSlot;
                constraint.m().value = unallocated.fixed_slot_index();
            } else {
                match unallocated.extended_policy() {
                    ExtendedPolicy::REGISTER_OR_SLOT | ExtendedPolicy::NONE => {
                        if self.sequence().is_fp(vreg) {
                            constraint.m().type_ = ConstraintType::RegisterOrSlotFP;
                        } else {
                            constraint.m().type_ = ConstraintType::RegisterOrSlot;
                        }
                    }
                    ExtendedPolicy::REGISTER_OR_SLOT_OR_CONSTANT => {
                        rt::dcheck!(!self.sequence().is_fp(vreg));
                        constraint.m().type_ = ConstraintType::RegisterOrSlotOrConstant;
                    }
                    ExtendedPolicy::FIXED_REGISTER => {
                        if unallocated.has_secondary_storage() {
                            constraint.m().type_ = ConstraintType::RegisterAndSlot;
                            constraint.m().spilled_slot = unallocated.get_secondary_storage();
                        } else {
                            constraint.m().type_ = ConstraintType::FixedRegister;
                        }
                        constraint.m().value = unallocated.fixed_register_index();
                    }
                    ExtendedPolicy::FIXED_FP_REGISTER => {
                        constraint.m().type_ = ConstraintType::FixedFPRegister;
                        constraint.m().value = unallocated.fixed_register_index();
                    }
                    ExtendedPolicy::MUST_HAVE_REGISTER => {
                        if self.sequence().is_fp(vreg) {
                            constraint.m().type_ = ConstraintType::FPRegister;
                        } else {
                            constraint.m().type_ = ConstraintType::Register;
                        }
                    }
                    ExtendedPolicy::MUST_HAVE_SLOT => {
                        constraint.m().type_ = ConstraintType::Slot;
                        constraint.m().value = element_size_log2_of(self.sequence().get_representation(vreg));
                    }
                    ExtendedPolicy::SAME_AS_INPUT => {
                        constraint.m().type_ = ConstraintType::SameAsInput;
                        constraint.m().value = unallocated.input_index();
                    }
                }
            }
        }
    }

    pub unsafe fn check_constraint(
        &self,
        op: Ptr<InstructionOperand>,
        constraint: Ptr<RegisterAllocatorVerifierOperandConstraint>,
    ) {
        match constraint.type_ {
            ConstraintType::Constant => {
                check_with_msg_2!(op.is_constant(), self.caller_info);
                check_eq!(
                    ConstantOperand::cast(op).virtual_register(),
                    constraint.value,
                    c"ConstantOperand::cast(op)->virtual_register() == constraint->value_"
                );
            }
            ConstraintType::Immediate => {
                check_with_msg_2!(op.is_immediate(), self.caller_info);
                let imm = ImmediateOperand::cast(op);
                let value = get_value(imm);
                check_eq!(value, constraint.value, c"value == constraint->value_");
            }
            ConstraintType::Register => {
                check_with_msg_2!(op.is_register(), self.caller_info);
            }
            ConstraintType::FPRegister => {
                check_with_msg_2!(op.is_fp_register(), self.caller_info);
            }
            ConstraintType::FixedRegister | ConstraintType::RegisterAndSlot => {
                check_with_msg_2!(op.is_register(), self.caller_info);
                check_eq!(
                    LocationOperand::cast(op).register_code(),
                    constraint.value,
                    c"LocationOperand::cast(op)->register_code() == constraint->value_"
                );
            }
            ConstraintType::FixedFPRegister => {
                check_with_msg_2!(op.is_fp_register(), self.caller_info);
                check_eq!(
                    LocationOperand::cast(op).register_code(),
                    constraint.value,
                    c"LocationOperand::cast(op)->register_code() == constraint->value_"
                );
            }
            ConstraintType::FixedSlot => {
                check_with_msg_2!(op.is_stack_slot() || op.is_fp_stack_slot(), self.caller_info);
                check_eq!(
                    LocationOperand::cast(op).index(),
                    constraint.value,
                    c"LocationOperand::cast(op)->index() == constraint->value_"
                );
            }
            ConstraintType::Slot => {
                check_with_msg_2!(op.is_stack_slot() || op.is_fp_stack_slot(), self.caller_info);
                check_eq!(
                    element_size_log2_of(LocationOperand::cast(op).representation()),
                    constraint.value,
                    c"ElementSizeLog2Of(LocationOperand::cast(op)->representation()) == constraint->value_"
                );
            }
            ConstraintType::RegisterOrSlot => {
                check_with_msg_2!(op.is_register() || op.is_stack_slot(), self.caller_info);
            }
            ConstraintType::RegisterOrSlotFP => {
                check_with_msg_2!(op.is_fp_register() || op.is_fp_stack_slot(), self.caller_info);
            }
            ConstraintType::RegisterOrSlotOrConstant => {
                check_with_msg_2!(op.is_register() || op.is_stack_slot() || op.is_constant(), self.caller_info);
            }
            ConstraintType::SameAsInput => {
                check_with_msg_2!(false, self.caller_info);
            }
        }
    }
}

impl BlockAssessments {
    pub unsafe fn drop_interfering_stack_slots(&self, op: InstructionOperand) {
        rt::dcheck!(op.is_any_stack_slot());
        let loc = LocationOperand::cast_instruction_operand(op.p());
        let num_slots = loc.num_stack_slots();
        self.m().max_stack_slot_width = self.max_stack_slot_width.max(num_slots);
        let index = loc.index();
        self.map.erase_value(op.p());
        SetInstructionOperandZoneAllocator::erase_value(&self.stale_ref_stack_slots, op.p());
        // Erase any stack slots at lower indices covered by `op`.
        for i in index.wrapping_sub(num_slots).wrapping_add(1)..index {
            let probe = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Word32, i);
            self.map.erase_value(probe.base.base.p());
            SetInstructionOperandZoneAllocator::erase_value(&self.stale_ref_stack_slots, probe.base.base.p());
        }
        // Erase any wider stack slots anchored at higher indices that overlap `op`.
        let mut i = index.wrapping_add(1);
        while i < index.wrapping_add(self.max_stack_slot_width) {
            let probe = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Word32, i);
            let it = self.map.find_mut(probe.base.base.p());
            if ne(it, self.map.end_mut()) && it.arrow().first.interferes_with(op.p()) {
                SetInstructionOperandZoneAllocator::erase_value(&self.stale_ref_stack_slots, it.arrow().first.p());
                self.map.erase(it);
            }
            i += 1;
        }
    }

    pub unsafe fn perform_moves(&self, instruction: Ptr<Instruction>) {
        let first = instruction.get_parallel_move(GapPosition::START);
        self.perform_parallel_moves(first);
        let last = instruction.get_parallel_move(GapPosition::END);
        self.perform_parallel_moves(last);
    }

    pub unsafe fn perform_parallel_moves(&self, moves: Ptr<ParallelMove>) {
        if moves.is_null() {
            return;
        }
        check!(self.map_for_moves.empty(), c"map_for_moves_.empty()");
        let mut has_complex_dest = false;
        for move_ in rt::values(moves.begin(), moves.end()) {
            if move_.is_eliminated() || move_.is_redundant() {
                continue;
            }
            let it = self.map.find_mut(move_.source_mut());
            // The RHS of a parallel move should have been already assessed.
            check!(ne(it, self.map.end_mut()), c"it != map_.end()");
            // The LHS of a parallel move should not have been assigned in this
            // parallel move, nor interfere with any other destination in this parallel
            // move.
            let dest = move_.destination_mut();
            check!(
                eq(self.map_for_moves.find_mut(dest), self.map_for_moves.end_mut()),
                c"map_for_moves_.find(dest) == map_for_moves_.end()"
            );
            has_complex_dest = has_complex_dest || dest.has_complex_aliasing();
            if has_complex_dest {
                let begin = self.map_for_moves.begin_mut();
                let end = self.map_for_moves.end_mut();
                while ne(begin, end) {
                    let prev = begin.deref();
                    check!(!prev.first.interferes_with(dest), c"!prev.first.InterferesWith(dest)");
                    begin.inc();
                }
            }
            // The RHS of a parallel move should not be a stale reference.
            check!(
                !self.is_stale_reference_stack_slot(*move_.source_mut(), optional_2::from_nullopt_t(NULLOPT)),
                c"!IsStaleReferenceStackSlot(move->source())"
            );
            // Copy the assessment to the destination.
            *self.map_for_moves.index_copy(dest).m() = it.arrow().second;
        }
        let begin = self.map_for_moves.begin_mut();
        let end = self.map_for_moves.end_mut();
        while ne(begin, end) {
            let pair = begin.deref();
            self.drop_(pair.first);
            begin.inc();
        }
        let begin_2 = self.map_for_moves.begin_mut();
        let end_2 = self.map_for_moves.end_mut();
        while ne(begin_2, end_2) {
            let pair = begin_2.deref();
            // Re-insert the existing key for the new assignment so that it has the
            // correct representation (which is ignored by the canonicalizing map
            // comparator).
            self.map.insert_instruction_operand(pair);
            begin_2.inc();
        }
        self.map_for_moves.clear();
    }

    pub unsafe fn drop_registers(&self) {
        let iterator = self.map_mut().begin_mut();
        let end = self.map_mut().end_mut();
        while ne(iterator, end) {
            let current = iterator;
            iterator.inc();
            let op = current.arrow().first;
            if op.is_any_register() {
                self.map_mut().erase(current);
            }
        }
    }

    pub unsafe fn check_reference_map(&self, reference_map: Ptr<ReferenceMap>) {
        // First mark all existing reference stack spill slots as stale.
        let range = self.map_mut();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while ne(begin, end) {
            let pair = *begin.deref();
            let mut op = pair.first;
            if op.is_stack_slot() {
                let loc_op = LocationOperand::cast_mut(op.p());
                // Only mark arguments that are spill slots as stale, the reference map
                // doesn't track arguments or fixed stack slots, which are implicitly
                // tracked by the GC.
                if can_be_tagged_or_compressed_pointer(loc_op.representation())
                    && loc_op.index() >= self.spill_slot_delta()
                {
                    SetInstructionOperandZoneAllocator::insert_copy(&*self.stale_ref_stack_slots_mut(), op.p());
                }
            }
            begin.inc();
        }
        // Now remove any stack spill slots in the reference map from the list of
        // stale slots.
        let range_2 = reference_map.reference_operands();
        for ref_map_operand in rt::values(range_2.begin(), range_2.end()) {
            if ref_map_operand.is_stack_slot() {
                let pair = self.map_mut().find_mut(ref_map_operand.p());
                check!(ne(pair, self.map_mut().end_mut()), c"pair != map().end()");
                SetInstructionOperandZoneAllocator::erase_value(
                    &*self.stale_ref_stack_slots_mut(),
                    pair.arrow().first.p(),
                );
            }
        }
    }

    pub unsafe fn is_stale_reference_stack_slot(&self, mut op: InstructionOperand, vreg: optional_2<i32>) -> bool {
        if !op.is_stack_slot() {
            return false;
        }
        if vreg.has_value() && !self.sequence.is_reference(*vreg.deref_mut()) {
            return false;
        }
        let loc_op = LocationOperand::cast_mut(op.p());
        can_be_tagged_or_compressed_pointer(loc_op.representation())
            && ne_tree_const_iterator(
                SetInstructionOperandZoneAllocator::find_mut(&*self.stale_ref_stack_slots_mut(), op.p()),
                SetInstructionOperandZoneAllocator::end_mut(&*self.stale_ref_stack_slots_mut()),
            )
    }

    pub unsafe fn print(&self) {
        rt::object!(os = StdoutStream::construct());
        let range = self.map();
        let begin = range.begin();
        let end = range.end();
        while map::ne_tree_const_iterator(begin, end) {
            let pair = begin.deref();
            let op = pair.first;
            let assessment = pair.second;
            // Use operator<< so we can write the assessment on the same
            // line.
            print_str(print_instruction_operand(os.cast(), op.p()), c" : ".p());
            if matches!(assessment.kind(), AssessmentKind::Final) {
                print_str(os.cast(), c"v".p()).shl_i32(FinalAssessment::cast(assessment).virtual_register());
            } else {
                print_str(os.cast(), c"P".p());
            }
            if ne_tree_const_iterator(
                SetInstructionOperandZoneAllocator::find(&*self.stale_ref_stack_slots(), op.p()),
                SetInstructionOperandZoneAllocator::end(&*self.stale_ref_stack_slots()),
            ) {
                print_str(os.cast(), c" (stale reference)".p());
            }
            os.cast::<ostream>().shl(Some(endl_plain));
            begin.inc();
        }
        os.cast::<ostream>().shl(Some(endl_plain));
    }
}

impl RegisterAllocatorVerifier {
    pub unsafe fn create_for_block(&self, block: Ptr<InstructionBlock>) -> Ptr<BlockAssessments> {
        let current_block_id = block.rpo_number();
        let ret_ = self.zone().make_block_assessments(self.zone(), self.spill_slot_delta(), self.sequence);
        if block.predecessor_count() == 0 {
            // TODO(mtrofin): the following check should hold, however, in certain
            // unit tests it is invalidated by the last block. Investigate and
            // normalize the CFG.
            // CHECK_EQ(0, current_block_id.to_int());
            // The phi size test below is because we can, technically, have phi
            // instructions with one argument. Some tests expose that, too.
        } else if block.predecessor_count() == 1 && block.phis().empty() {
            let prev_block = *self.assessments.index_copy(block.predecessors().index(0));
            ret_.copy_from(prev_block);
        } else {
            let range = block.predecessors();
            for pred_id in rt::values(range.begin(), range.end()) {
                // For every operand coming from any of the predecessors, create an
                // Unfinalized assessment.
                let iterator = self.assessments.find_mut(pred_id.p());
                if eq(iterator, self.assessments.end_mut()) {
                    // This block is the head of a loop, and this predecessor is the
                    // loopback
                    // arc.
                    // Validate this is a loop case, otherwise the CFG is malformed.
                    check!(pred_id.ge(current_block_id), c"pred_id >= current_block_id");
                    check!(block.is_loop_header(), c"block->IsLoopHeader()");
                    continue;
                }
                let pred_assessments = iterator.arrow().second;
                check_not_null!(pred_assessments, c"(pred_assessments) != nullptr");
                ret_.update_max_stack_slot_width(pred_assessments.max_stack_slot_width());
                let range_2 = pred_assessments.map();
                let begin = range_2.begin();
                let end = range_2.end();
                while map::ne_tree_const_iterator(begin, end) {
                    let pair = *begin.deref();
                    let operand = pair.first;
                    let existing = ret_.map_mut().find_mut(operand.p());
                    if eq(existing, ret_.map_mut().end_mut()) {
                        ret_.map_mut()
                            .insert_2::<pair<InstructionOperand, Ptr<PendingAssessment>>, Ptr<PendingAssessment>>(
                                Ptr::to(&mut {
                                    let a = self.zone().make_pending_assessment(self.zone(), block, operand);
                                    make_pair::<
                                        Ptr<InstructionOperand>,
                                        Ptr<PendingAssessment>,
                                        _,
                                        _,
                                        InstructionOperand,
                                        Ptr<PendingAssessment>,
                                    >(operand, a)
                                }),
                            );
                    } else if operand.is_any_stack_slot()
                        && LocationOperand::cast_instruction_operand(operand.p()).num_stack_slots()
                            > LocationOperand::cast_instruction_operand(existing.arrow().first.p()).num_stack_slots()
                    {
                        let assessment = existing.arrow().second;
                        ret_.map_mut().erase(existing);
                        ret_.map_mut().insert(Ptr::to(&mut make_pair::<
                            Ptr<InstructionOperand>,
                            Ptr<Ptr<Assessment>>,
                            _,
                            _,
                            InstructionOperand,
                            Ptr<Assessment>,
                        >(operand, assessment)));
                    }
                    begin.inc();
                }
                // Any references stack slots that became stale in predecessors will be
                // stale here.
                SetInstructionOperandZoneAllocator::insert_copy_with_last(
                    &*ret_.stale_ref_stack_slots_mut(),
                    SetInstructionOperandZoneAllocator::begin(&*pred_assessments.stale_ref_stack_slots()),
                    SetInstructionOperandZoneAllocator::end(&*pred_assessments.stale_ref_stack_slots()),
                );
            }
        }
        ret_
    }

    /// Prove that this operand is an alias of this virtual register in the given
    /// block. Update the assessment if that's the case.
    pub unsafe fn validate_pending_assessment(
        &self,
        block_id: RpoNumber,
        assessment: Ptr<PendingAssessment>,
        virtual_register: i32,
    ) {
        if assessment.is_alias_of(virtual_register) {
            return;
        }
        // When validating a pending assessment, it is possible some of the
        // assessments for the original operand (the one where the assessment was
        // created for first) are also pending. To avoid recursion, we use a work
        // list. To deal with cycles, we keep a set of seen nodes.
        rt::object!(local_zone = Zone::construct(self.zone().allocator(), c"ValidatePendingAssessment".p()));
        rt::scoped!(
            ZoneQueue<pair<Ptr<PendingAssessment>, i32>>,
            worklist = ZoneQueue::<pair<Ptr<PendingAssessment>, i32>>::new(local_zone)
        );
        rt::object!(seen = ZoneSetRpoNumber::construct(local_zone));
        worklist.push(Ptr::to(&mut pair::from_pair_2(make_pair::<
            Ptr<Ptr<PendingAssessment>>,
            Ptr<i32>,
            _,
            _,
            Ptr<PendingAssessment>,
            i32,
        >(assessment, virtual_register))));
        SetRpoNumberZoneAllocator::insert_copy_2(&*seen, block_id.p());
        while !worklist.empty() {
            let work = *worklist.front();
            let current_assessment = work.first;
            let current_virtual_register = work.second;
            let current_operand = current_assessment.operand();
            worklist.pop();
            let origin = current_assessment.origin();
            check!(
                origin.predecessor_count() > 1 || !origin.phis().empty(),
                c"origin->PredecessorCount() > 1 || !origin->phis().empty()"
            );
            // Check if the virtual register is a phi first, instead of relying on
            // the incoming assessments. In particular, this handles the case
            // v1 = phi v0 v0, which structurally is identical to v0 having been
            // defined at the top of a diamond, and arriving at the node joining the
            // diamond's branches.
            let mut phi: Ptr<PhiInstruction> = Ptr::null();
            let range = origin.phis();
            for at_1 in rt::each(range.begin(), range.end()) {
                let candidate = *at_1;
                if candidate.virtual_register() == current_virtual_register {
                    phi = candidate;
                    break;
                }
            }
            let mut op_index: i32 = 0;
            let range_2 = origin.predecessors();
            for pred in rt::values(range_2.begin(), range_2.end()) {
                let expected: i32 =
                    if !phi.is_null() { *phi.operands().index(op_index as usize) } else { current_virtual_register };
                op_index = op_index.wrapping_add(1);
                let pred_assignment = self.assessments.find_mut(pred.p());
                if eq(pred_assignment, self.assessments.end_mut()) {
                    check!(origin.is_loop_header(), c"origin->IsLoopHeader()");
                    let pair { first: todo_iter, second: inserted } =
                        self.outstanding_assessments.try_emplace_rpo_number(pred.p());
                    let set = todo_iter.arrow().second.p();
                    if inserted {
                        *set.m() = self.zone().make_delayed_assessments(self.zone());
                    }
                    (*set).add_delayed_assessment(current_operand, expected);
                    continue;
                }
                let pred_assessments = pred_assignment.arrow().second;
                let found_contribution = pred_assessments.map().find(current_operand.p());
                check!(
                    map::ne_tree_const_iterator(found_contribution, pred_assessments.map().end()),
                    c"found_contribution != pred_assessments->map().end()"
                );
                let contribution = found_contribution.arrow().second;
                match contribution.kind() {
                    AssessmentKind::Final => {
                        check_eq!(
                            FinalAssessment::cast(contribution).virtual_register(),
                            expected,
                            c"FinalAssessment::cast(contribution)->virtual_register() == expected"
                        );
                    }
                    AssessmentKind::Pending => {
                        // This happens if we have a diamond feeding into another one, and
                        // the inner one never being used - other than for carrying the value.
                        let next = PendingAssessment::cast(contribution);
                        let inserted = SetRpoNumberZoneAllocator::insert_copy_2(&*seen, pred.p()).second;
                        if inserted {
                            worklist.push(Ptr::to(&mut pair::with_u1(next, expected)));
                        }
                        // Note that we do not want to finalize pending assessments at the
                        // beginning of a block - which is the information we'd have
                        // available here. This is because this operand may be reused to
                        // define duplicate phis.
                    }
                }
            }
        }
        assessment.add_alias(virtual_register);
    }

    pub unsafe fn validate_use(
        &self,
        block_id: RpoNumber,
        current_assessments: Ptr<BlockAssessments>,
        op: InstructionOperand,
        virtual_register: i32,
    ) {
        let iterator = current_assessments.map_mut().find_mut(op.p());
        // We should have seen this operand before.
        check!(ne(iterator, current_assessments.map_mut().end_mut()), c"iterator != current_assessments->map().end()");
        let assessment = iterator.arrow().second;
        // The operand shouldn't be a stale reference stack slot.
        check!(
            !current_assessments.is_stale_reference_stack_slot(op, optional_2::from_value_2(virtual_register)),
            c"!current_assessments->IsStaleReferenceStackSlot(op, virtual_register)"
        );
        match assessment.kind() {
            AssessmentKind::Final => {
                check_eq!(
                    FinalAssessment::cast(assessment).virtual_register(),
                    virtual_register,
                    c"FinalAssessment::cast(assessment)->virtual_register() == virtual_register"
                );
            }
            AssessmentKind::Pending => {
                let pending = PendingAssessment::cast(assessment);
                self.validate_pending_assessment(block_id, pending, virtual_register);
            }
        }
    }

    /// Disable coverage tracing for `verify_gap_moves` and methods called from this.
    /// This speeds up many large fuzzer test cases, and coverage of these
    /// verification methods is not helpful for covering the code better.
    pub unsafe fn verify_gap_moves(&self) {
        check!(self.assessments.empty(), c"assessments_.empty()");
        check!(self.outstanding_assessments.empty(), c"outstanding_assessments_.empty()");
        let block_count = self.sequence().instruction_blocks().size();
        for block_index in 0..block_count {
            let block = *self.sequence().instruction_blocks().index(block_index);
            let block_assessments = self.create_for_block(block);
            let mut instr_index = block.code_start();
            while instr_index < block.code_end() {
                let instr_constraint = self.constraints.index_mut(instr_index as usize);
                let instr = instr_constraint.instruction;
                block_assessments.perform_moves(instr);
                let op_constraints = instr_constraint.operand_constraints;
                let mut count: usize = 0;
                let mut i: usize = 0;
                while i < instr.input_count() {
                    'next: {
                        if matches!(op_constraints.add(count).type_, ConstraintType::Immediate) {
                            break 'next;
                        }
                        let virtual_register = op_constraints.add(count).virtual_register;
                        let op = *instr.input_at(i);
                        self.validate_use(block.rpo_number(), block_assessments, op, virtual_register);
                    }
                    i += 1;
                    count = count.wrapping_add(1);
                }
                let mut i: usize = 0;
                while i < instr.temp_count() {
                    block_assessments.drop_(*instr.temp_at(i));
                    i += 1;
                    count = count.wrapping_add(1);
                }
                if instr.is_call() {
                    block_assessments.drop_registers();
                }
                if instr.has_reference_map() {
                    block_assessments.check_reference_map(instr.reference_map());
                }
                let mut i: usize = 0;
                while i < instr.output_count() {
                    let virtual_register = op_constraints.add(count).virtual_register;
                    block_assessments.add_definition(*instr.output_at(i), virtual_register);
                    if matches!(op_constraints.add(count).type_, ConstraintType::RegisterAndSlot) {
                        let reg_op = AllocatedOperand::cast(instr.output_at(i));
                        let rep = reg_op.representation();
                        let stack_op = AllocatedOperand::make(
                            self.zone(),
                            LocationKind::STACK_SLOT,
                            rep,
                            op_constraints.add(i).spilled_slot,
                        );
                        block_assessments.add_definition(stack_op.base.base, virtual_register);
                    }
                    i += 1;
                    count = count.wrapping_add(1);
                }
                instr_index += 1;
            }
            // Now commit the assessments for this block. If there are any delayed
            // assessments, validate_pending_assessment should see this block, too.
            *self.assessments.index(Ptr::to(&mut block.rpo_number())).m() = block_assessments;
            let todo_iter = self.outstanding_assessments.find_mut(Ptr::to(&mut block.rpo_number()));
            if eq(todo_iter, self.outstanding_assessments.end_mut()) {
                continue;
            }
            let todo = todo_iter.arrow().second;
            let range = todo.map();
            let begin = range.begin();
            let end = range.end();
            while map::ne_tree_const_iterator(begin, end) {
                let pair = *begin.deref();
                let op = pair.first;
                let vreg = pair.second;
                let found_op = block_assessments.map_mut().find_mut(op.p());
                check!(
                    ne(found_op, block_assessments.map_mut().end_mut()),
                    c"found_op != block_assessments->map().end()"
                );
                // This block is a jump back to the loop header, ensure that the op hasn't
                // become a stale reference during the blocks in the loop.
                check!(
                    !block_assessments.is_stale_reference_stack_slot(op, optional_2::from_value_2(vreg)),
                    c"!block_assessments->IsStaleReferenceStackSlot(op, vreg)"
                );
                match found_op.arrow().second.kind() {
                    AssessmentKind::Final => {
                        check_eq!(
                            FinalAssessment::cast(found_op.arrow().second).virtual_register(),
                            vreg,
                            c"FinalAssessment::cast(found_op->second)->virtual_register() == vreg"
                        );
                    }
                    AssessmentKind::Pending => {
                        self.validate_pending_assessment(
                            block.rpo_number(),
                            PendingAssessment::cast(found_op.arrow().second),
                            vreg,
                        );
                    }
                }
                begin.inc();
            }
        }
    }
}

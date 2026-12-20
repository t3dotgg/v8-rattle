// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/backend/instruction-sequence-unittest.cc, test/unittests/compiler/backend/instruction-sequence-unittest.h

use crate::lib::array::array;
use crate::lib::map::MapInstruction;
use crate::lib::memory::{UniquePtrRegisterConfiguration, allocator};
use crate::lib::tree::TreeNodeInstruction;
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::{VectorBlockCompletion, VectorLoopData};
use crate::src::base::bit_field::{BitFieldFlagsCondition, BitFieldFlagsMode};
use crate::src::base::logging::{
    check, check_2, check_eq, check_gt_3, check_lt_4, check_ne, check_not_null, check_null, cmp_eq_impl_i32,
    unreachable, v8_fatal,
};
use crate::src::base::macros::arraysize;
use crate::src::codegen::machine_type::{MachineRepresentation, is_floating_point};
use crate::src::codegen::register_base::NUM_REGISTERS;
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::x64::register_x64::FP_ALIASING;
use crate::src::common::globals::MIN_INT;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, BasicPolicy, Constant, ConstantOperand, ExtendedPolicy, ImmediateOperand, ImmediateType,
    Instruction, InstructionBlock, InstructionOperand, InstructionSequence, LocationKind, PhiInstruction, RpoNumber,
    UnallocatedOperand, UnallocatedOperandLifetime,
};
use crate::src::compiler::backend::instruction_codes::{ArchOpcode, FlagsCondition, FlagsMode};
use crate::src::copies::base::logging::cmp_ne_impl_i32;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::src::base::logging::{cmp_eq_impl_rpo_number, cmp_ge_impl_i8};
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable, WithZoneMixinTestWithIsolate,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestSetupShouldBeSpelledSetUp};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSequenceTest {
    pub base: WithZoneMixinTestWithIsolate,
    pub config: UniquePtrRegisterConfiguration,
    pub sequence: *mut InstructionSequence,
    pub num_general_registers: i32,
    pub num_double_registers: i32,
    pub num_simd128_registers: i32,
    pub num_simd256_registers: i32,
    /// Block building state.
    pub instruction_blocks: ZoneVector<*mut InstructionBlock>,
    pub instructions: MapInstruction,
    pub completions: VectorBlockCompletion,
    pub loop_blocks: VectorLoopData,
    pub current_block: *mut InstructionBlock,
    pub block_returns: bool,
}

impl InstructionSequenceTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const INSTRUCTION_SEQUENCE_TEST_VTABLE.0.0.slots as *const rt::Table;
        VectorLoopData::destroy(&raw mut (*this).loop_blocks);
        VectorBlockCompletion::destroy(&raw mut (*this).completions);
        MapInstruction::destroy_4::<allocator<TreeNodeInstruction>>(&raw mut (*this).instructions);
        UniquePtrRegisterConfiguration::destroy::<(), (), ()>(&raw mut (*this).config);
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VReg {
    pub value: i32,
    pub rep: MachineRepresentation,
}

impl VReg {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { value: InstructionSequenceTest::NO_VALUE, rep: InstructionSequenceTest::NO_REP }
    }

    /// NOLINT
    #[inline]
    pub unsafe fn from_phi_instruction(phi: *mut PhiInstruction) -> Self {
        Self { value: PhiInstruction::virtual_register(phi), rep: InstructionSequenceTest::NO_REP }
    }

    #[inline]
    pub unsafe fn with_value(value: i32, rep: MachineRepresentation) -> Self { Self { value, rep } }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestOperandType {
    Invalid,
    SameAsInput,
    Register,
    FixedRegister,
    Slot,
    FixedSlot,
    Immediate,
    None,
    Constant,
    Unique,
    UniqueRegister,
    DeoptArg,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestOperand {
    pub type_: TestOperandType,
    pub vreg: VReg,
    pub value: i32,
    pub rep: MachineRepresentation,
}

impl TestOperand {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            type_: TestOperandType::Invalid,
            vreg: VReg::new(),
            value: InstructionSequenceTest::NO_VALUE,
            rep: InstructionSequenceTest::NO_REP,
        }
    }

    #[inline]
    pub unsafe fn with_type(type_: TestOperandType) -> Self {
        Self {
            type_,
            vreg: VReg::new(),
            value: InstructionSequenceTest::NO_VALUE,
            rep: InstructionSequenceTest::NO_REP,
        }
    }

    /// For tests that do register allocation.
    #[inline]
    pub unsafe fn with_type_and_vreg(type_: TestOperandType, vreg: VReg, value: i32) -> Self {
        Self { type_, vreg, value, rep: vreg.rep }
    }

    /// For immediates, constants, and tests that don't do register allocation.
    #[inline]
    pub unsafe fn with_type_and_value(type_: TestOperandType, value: i32, rep: MachineRepresentation) -> Self {
        Self { type_, vreg: VReg::new(), value, rep }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BlockCompletionType {
    BlockEnd,
    FallThrough,
    Branch,
    Jump,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockCompletion {
    pub type_: BlockCompletionType,
    pub op: TestOperand,
    pub offset_0: i32,
    pub offset_1: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopData {
    pub loop_header: RpoNumber,
    pub expected_blocks: i32,
}

impl InstructionSequenceTest {
    pub const NO_VALUE: i32 = MIN_INT;

    pub const NO_REP: MachineRepresentation = MachineRepresentation::None;

    pub const FLOAT32: MachineRepresentation = MachineRepresentation::Float32;

    pub const FLOAT64: MachineRepresentation = MachineRepresentation::Float64;

    pub const SIMD128: MachineRepresentation = MachineRepresentation::Simd128;

    #[inline]
    pub unsafe fn same() -> TestOperand { TestOperand::with_type(TestOperandType::SameAsInput) }

    #[inline]
    pub unsafe fn reg(vreg: VReg, index: i32) -> TestOperand {
        let type_: TestOperandType =
            if index == Self::NO_VALUE { TestOperandType::Register } else { TestOperandType::FixedRegister };
        TestOperand::with_type_and_vreg(type_, vreg, index)
    }

    #[inline]
    pub unsafe fn reg_i32(index: i32, rep: MachineRepresentation) -> TestOperand {
        Self::reg(VReg::with_value(Self::NO_VALUE, rep), index)
    }

    #[inline]
    pub unsafe fn fp_reg(index: i32, rep: MachineRepresentation) -> TestOperand { Self::reg_i32(index, rep) }

    #[inline]
    pub unsafe fn slot(vreg: VReg, index: i32) -> TestOperand {
        let type_: TestOperandType =
            if index == Self::NO_VALUE { TestOperandType::Slot } else { TestOperandType::FixedSlot };
        TestOperand::with_type_and_vreg(type_, vreg, index)
    }

    #[inline]
    pub unsafe fn slot_i32(index: i32, rep: MachineRepresentation) -> TestOperand {
        Self::slot(VReg::with_value(Self::NO_VALUE, rep), index)
    }

    #[inline]
    pub unsafe fn const_(index: i32) -> TestOperand {
        let _cmp = cmp_ne_impl_i32(Self::NO_VALUE, index);
        rt::check!(_cmp, v8_fatal, c"kNoValue != index");
        TestOperand::with_type_and_value(TestOperandType::Constant, index, Self::NO_REP)
    }

    #[inline]
    pub unsafe fn use_(vreg: VReg) -> TestOperand {
        TestOperand::with_type_and_vreg(TestOperandType::None, vreg, Self::NO_VALUE)
    }

    #[inline]
    pub unsafe fn unique(vreg: VReg) -> TestOperand {
        TestOperand::with_type_and_vreg(TestOperandType::Unique, vreg, Self::NO_VALUE)
    }

    #[inline]
    pub unsafe fn unique_reg(vreg: VReg) -> TestOperand {
        TestOperand::with_type_and_vreg(TestOperandType::UniqueRegister, vreg, Self::NO_VALUE)
    }

    #[inline]
    pub unsafe fn fall_through() -> BlockCompletion {
        let completion = BlockCompletion {
            type_: BlockCompletionType::FallThrough,
            op: TestOperand::with_type_and_value(TestOperandType::Immediate, 0, Self::NO_REP),
            offset_0: 1,
            offset_1: Self::NO_VALUE,
        };
        completion
    }

    #[inline]
    pub unsafe fn jump(offset: i32, operand: TestOperand) -> BlockCompletion {
        let completion = BlockCompletion {
            type_: BlockCompletionType::Jump,
            op: operand,
            offset_0: offset,
            offset_1: Self::NO_VALUE,
        };
        completion
    }

    #[inline]
    pub unsafe fn branch(op: TestOperand, left_offset: i32, right_offset: i32) -> BlockCompletion {
        let completion =
            BlockCompletion { type_: BlockCompletionType::Branch, op, offset_0: left_offset, offset_1: right_offset };
        completion
    }

    #[inline]
    pub unsafe fn last() -> BlockCompletion {
        let completion = BlockCompletion {
            type_: BlockCompletionType::BlockEnd,
            op: TestOperand::new(),
            offset_0: Self::NO_VALUE,
            offset_1: Self::NO_VALUE,
        };
        completion
    }

    #[inline]
    pub unsafe fn parameter(this: *mut Self, output_op: TestOperand) -> VReg { Self::define(this, output_op) }

    #[inline]
    pub unsafe fn fp_parameter(this: *mut Self, rep: MachineRepresentation) -> VReg {
        Self::parameter(this, Self::fp_reg(Self::NO_VALUE, rep))
    }

    #[inline]
    pub unsafe fn get_canonical_rep(this: *mut Self, op: TestOperand) -> MachineRepresentation {
        if is_floating_point(op.rep) {
            op.rep
        } else {
            Self::sequence(this);
            InstructionSequence::default_representation()
        }
    }

    #[inline]
    pub unsafe fn return_(this: *mut Self, vreg: VReg) -> *mut Instruction {
        Self::return_test_operand(this, Self::reg(vreg, 0))
    }

    #[inline]
    pub unsafe fn current_block(this: *const Self) -> *mut InstructionBlock { (*this).current_block }

    #[inline]
    pub unsafe fn does_register_allocation(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn new_reg(this: *mut Self, op: TestOperand) -> VReg {
        let vreg = InstructionSequence::next_virtual_register(Self::sequence(this));
        if is_floating_point(op.rep) {
            InstructionSequence::mark_as_representation(Self::sequence(this), op.rep, vreg);
        }
        VReg::with_value(vreg, op.rep)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSequenceTestVtable {
    pub destroy: unsafe fn(*mut InstructionSequenceTest),
    pub delete: unsafe fn(*mut InstructionSequenceTest),
    pub set_up: unsafe fn(*mut InstructionSequenceTest),
    pub tear_down: unsafe fn(*mut InstructionSequenceTest),
    pub test_body: unsafe fn(*mut InstructionSequenceTest),
    pub setup: unsafe fn(*mut InstructionSequenceTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const InstructionSequenceTest) -> bool,
}

pub static INSTRUCTION_SEQUENCE_TEST_VTABLE: rt::Const<(rt::VTable<InstructionSequenceTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InstructionSequenceTestVtable {
            destroy: InstructionSequenceTest::destroy,
            delete: |p0| unsafe {
                InstructionSequenceTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            does_register_allocation: InstructionSequenceTest::does_register_allocation,
        },
    },));

pub static ALLOCATABLE_CODES: rt::Global<array<i32, 16>> =
    rt::Global::new(array::<i32, 16> { __elems: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15] });

impl InstructionSequenceTest {
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const INSTRUCTION_SEQUENCE_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).config = UniquePtrRegisterConfiguration::new();
        (*this).sequence = std::ptr::null_mut::<InstructionSequence>();
        (*this).num_general_registers = NUM_REGISTERS as i32;
        (*this).num_double_registers = NUM_REGISTERS as i32;
        (*this).num_simd128_registers = NUM_REGISTERS as i32;
        (*this).num_simd256_registers = NUM_REGISTERS as i32;
        (*this).instruction_blocks = ZoneVector::<*mut InstructionBlock>::new(WithZoneMixinTestWithIsolate::zone(
            this as *mut WithZoneMixinTestWithIsolate,
        ));
        MapInstruction::construct(&raw mut (*this).instructions);
        (*this).completions = VectorBlockCompletion::new();
        (*this).loop_blocks = VectorLoopData::new();
        (*this).current_block = std::ptr::null_mut::<InstructionBlock>();
        (*this).block_returns = false;
    }

    pub unsafe fn set_num_regs(this: *mut Self, num_general_registers: i32, num_double_registers: i32) {
        check!(!(*this).config.to_bool(), c"!config_");
        check!(MapInstruction::empty(&raw const (*this).instructions), c"instructions_.empty()");
        check!(
            ZoneVector::<*mut InstructionBlock>::empty(&raw const (*this).instruction_blocks),
            c"instruction_blocks_.empty()"
        );
        let _cmp = cmp_ge_impl_i8(NUM_REGISTERS, num_general_registers);
        rt::check!(_cmp, v8_fatal, c"Register::kNumRegisters >= num_general_registers");
        let _cmp = cmp_ge_impl_i8(NUM_REGISTERS, num_double_registers);
        rt::check!(_cmp, v8_fatal, c"DoubleRegister::kNumRegisters >= num_double_registers");
        (*this).num_general_registers = num_general_registers;
        (*this).num_double_registers = num_double_registers;
    }

    pub unsafe fn get_num_regs(this: *mut Self, rep: MachineRepresentation) -> i32 {
        match rep {
            MachineRepresentation::Float32 => RegisterConfiguration::num_float_registers(Self::config(this)),
            MachineRepresentation::Float64 => RegisterConfiguration::num_double_registers(Self::config(this)),
            MachineRepresentation::Simd128 => RegisterConfiguration::num_simd128_registers(Self::config(this)),
            MachineRepresentation::Simd256 => RegisterConfiguration::num_simd256_registers(Self::config(this)),
            _ => RegisterConfiguration::num_general_registers(Self::config(this)),
        }
    }

    pub unsafe fn get_allocatable_code(this: *mut Self, index: i32, rep: MachineRepresentation) -> i32 {
        match rep {
            MachineRepresentation::Float32 => {
                RegisterConfiguration::get_allocatable_float_code(Self::config(this), index)
            }
            MachineRepresentation::Float64 => {
                RegisterConfiguration::get_allocatable_double_code(Self::config(this), index)
            }
            MachineRepresentation::Simd128 => {
                RegisterConfiguration::get_allocatable_simd128_code(Self::config(this), index)
            }
            MachineRepresentation::Simd256 => {
                RegisterConfiguration::get_allocatable_simd256_code(Self::config(this), index)
            }
            _ => RegisterConfiguration::get_allocatable_general_code(Self::config(this), index),
        }
    }

    pub unsafe fn config(this: *mut Self) -> *const RegisterConfiguration {
        if !(*this).config.to_bool() {
            let p = rt::operator_new(size_of::<RegisterConfiguration>()) as *mut RegisterConfiguration;
            RegisterConfiguration::construct(
                p,
                FP_ALIASING,
                (*this).num_general_registers,
                (*this).num_double_registers,
                (*this).num_simd128_registers,
                (*this).num_simd256_registers,
                (*this).num_general_registers,
                (*this).num_double_registers,
                (*this).num_simd128_registers,
                (*this).num_simd256_registers,
                array::<i32, 16>::data(ALLOCATABLE_CODES.p()),
                array::<i32, 16>::data(ALLOCATABLE_CODES.p()),
                array::<i32, 16>::data(ALLOCATABLE_CODES.p()),
            );
            UniquePtrRegisterConfiguration::reset_register_configuration(&raw mut (*this).config, p);
        }
        (*this).config.get()
    }

    pub unsafe fn sequence(this: *mut Self) -> *mut InstructionSequence {
        if (*this).sequence.is_null() {
            (*this).sequence = Zone::make_instruction_sequence(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                &raw mut (*this).instruction_blocks,
            );
            InstructionSequence::set_register_configuration_for_testing(Self::config(this));
        }
        (*this).sequence
    }

    pub unsafe fn start_loop(this: *mut Self, loop_blocks: i32) {
        check_null!((*this).current_block, c"(current_block_) == nullptr");
        if !VectorLoopData::empty(&raw const (*this).loop_blocks) {
            check!(
                !(*VectorLoopData::back(&raw mut (*this).loop_blocks)).loop_header.is_valid(),
                c"!loop_blocks_.back().loop_header_.IsValid()"
            );
        }
        let loop_data = LoopData { loop_header: RpoNumber::invalid(), expected_blocks: loop_blocks };
        VectorLoopData::push_back(&raw mut (*this).loop_blocks, loop_data);
    }

    pub unsafe fn end_loop(this: *mut Self) {
        check_null!((*this).current_block, c"(current_block_) == nullptr");
        check!(!VectorLoopData::empty(&raw const (*this).loop_blocks), c"!loop_blocks_.empty()");
        check_eq!(
            0,
            (*VectorLoopData::back(&raw mut (*this).loop_blocks)).expected_blocks,
            c"0 == loop_blocks_.back().expected_blocks_"
        );
        VectorLoopData::pop_back(&raw mut (*this).loop_blocks);
    }

    pub unsafe fn start_block(this: *mut Self, deferred: bool) {
        (*this).block_returns = false;
        Self::new_block(this, deferred);
    }

    pub unsafe fn end_block(this: *mut Self, mut completion: BlockCompletion) -> *mut Instruction {
        let mut result: *mut Instruction = std::ptr::null_mut::<Instruction>();
        if (*this).block_returns {
            check!(
                matches!(completion.type_, BlockCompletionType::BlockEnd | BlockCompletionType::FallThrough),
                c"completion.type_ == kBlockEnd || completion.type_ == kFallThrough"
            );
            completion.type_ = BlockCompletionType::BlockEnd;
        }
        match completion.type_ {
            BlockCompletionType::BlockEnd => {}
            BlockCompletionType::FallThrough => {
                result = Self::emit_jump(this, completion.op);
            }
            BlockCompletionType::Jump => {
                check!(!(*this).block_returns, c"!block_returns_");
                result = Self::emit_jump(this, completion.op);
            }
            BlockCompletionType::Branch => {
                check!(!(*this).block_returns, c"!block_returns_");
                result = Self::emit_branch(this, completion.op);
            }
        }
        VectorBlockCompletion::push_back_5(&raw mut (*this).completions, &raw const completion);
        check_not_null!((*this).current_block, c"(current_block_) != nullptr");
        let end = ZoneVector::<*mut Instruction>::size(InstructionSequence::instructions(Self::sequence(this))) as i32;
        if InstructionBlock::code_start((*this).current_block) == end {
            // Empty block.  Insert a nop.
            InstructionSequence::add_instruction(
                Self::sequence(this),
                Instruction::make(
                    WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                    ArchOpcode::ArchNop as u32,
                ),
            );
        }
        InstructionSequence::end_block(Self::sequence(this), InstructionBlock::rpo_number((*this).current_block));
        (*this).current_block = std::ptr::null_mut::<InstructionBlock>();
        result
    }

    pub unsafe fn imm(this: *mut Self, imm: i32) -> TestOperand {
        TestOperand::with_type_and_value(TestOperandType::Immediate, imm, Self::NO_REP)
    }

    pub unsafe fn define(this: *mut Self, output_op: TestOperand) -> VReg {
        let vreg = Self::new_reg(this, output_op);
        let mut outputs: [InstructionOperand; 1] = [Self::convert_output_op(this, vreg, output_op)];
        Self::emit(
            this,
            ArchOpcode::ArchNop as u32,
            1,
            &raw mut outputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            false,
        );
        vreg
    }

    pub unsafe fn return_test_operand(this: *mut Self, input_op_0: TestOperand) -> *mut Instruction {
        (*this).block_returns = true;
        let mut inputs: [InstructionOperand; 1] = [Self::convert_input_op(this, input_op_0)];
        Self::emit(
            this,
            ArchOpcode::ArchRet as u32,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            1,
            &raw mut inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            false,
        )
    }

    pub unsafe fn phi_v_reg(
        this: *mut Self,
        incoming_vreg_0: VReg,
        incoming_vreg_1: VReg,
        incoming_vreg_2: VReg,
        incoming_vreg_3: VReg,
    ) -> *mut PhiInstruction {
        let mut inputs: [VReg; 4] = [incoming_vreg_0, incoming_vreg_1, incoming_vreg_2, incoming_vreg_3];
        let mut input_count: usize = 0;
        while input_count < arraysize!(inputs) {
            if (*(&raw mut inputs as *mut VReg).add(input_count)).value == Self::NO_VALUE {
                break;
            }
            input_count += 1;
        }
        check_lt_4!(0, input_count, c"0 < input_count");
        let phi = Zone::make_phi_instruction(
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            Self::new_reg(this, TestOperand::new()).value,
            input_count,
        );
        for i in 0..input_count {
            Self::set_input(this, phi, i, *(&raw mut inputs as *mut VReg).add(i));
        }
        InstructionBlock::add_phi((*this).current_block, phi);
        phi
    }

    pub unsafe fn phi(this: *mut Self, incoming_vreg_0: VReg, input_count: usize) -> *mut PhiInstruction {
        let phi = Zone::make_phi_instruction(
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            Self::new_reg(this, TestOperand::new()).value,
            input_count,
        );
        Self::set_input(this, phi, 0, incoming_vreg_0);
        InstructionBlock::add_phi((*this).current_block, phi);
        phi
    }

    pub unsafe fn set_input(this: *mut Self, phi: *mut PhiInstruction, input: usize, vreg: VReg) {
        let _cmp = cmp_ne_impl_i32(Self::NO_VALUE, vreg.value);
        rt::check!(_cmp, v8_fatal, c"kNoValue != vreg.value_");
        PhiInstruction::set_input(phi, input, vreg.value);
    }

    pub unsafe fn define_constant(this: *mut Self, imm: i32) -> VReg {
        let vreg = Self::new_reg(this, TestOperand::new());
        InstructionSequence::add_constant(Self::sequence(this), vreg.value, {
            rt::local!(v = Constant::construct(imm));
            *v
        });
        let mut outputs: [InstructionOperand; 1] = [ConstantOperand::new(vreg.value).base];
        Self::emit(
            this,
            ArchOpcode::ArchNop as u32,
            1,
            &raw mut outputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            false,
        );
        vreg
    }

    pub unsafe fn emit_nop(this: *mut Self) -> *mut Instruction {
        Self::emit(
            this,
            ArchOpcode::ArchNop as u32,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            false,
        )
    }
}

pub unsafe fn count_inputs(size: usize, inputs: *mut TestOperand) -> usize {
    let mut i: usize = 0;
    while i < size {
        if matches!((*inputs.add(i)).type_, TestOperandType::Invalid) {
            break;
        }
        i += 1;
    }
    i
}

impl InstructionSequenceTest {
    pub unsafe fn emit_i(this: *mut Self, input_size: usize, inputs: *mut TestOperand) -> *mut Instruction {
        let mapped_inputs = Self::convert_inputs(this, input_size, inputs);
        Self::emit(
            this,
            ArchOpcode::ArchNop as u32,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            input_size,
            mapped_inputs,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            false,
        )
    }

    pub unsafe fn emit_i_test_operand(
        this: *mut Self,
        input_op_0: TestOperand,
        input_op_1: TestOperand,
        input_op_2: TestOperand,
        input_op_3: TestOperand,
    ) -> *mut Instruction {
        let mut inputs: [TestOperand; 4] = [input_op_0, input_op_1, input_op_2, input_op_3];
        Self::emit_i(
            this,
            count_inputs(arraysize!(inputs), &raw mut inputs as *mut TestOperand),
            &raw mut inputs as *mut TestOperand,
        )
    }

    pub unsafe fn emit_oi(
        this: *mut Self,
        output_op: TestOperand,
        input_size: usize,
        inputs: *mut TestOperand,
    ) -> VReg {
        let output_vreg = Self::new_reg(this, output_op);
        let mut outputs: [InstructionOperand; 1] = [Self::convert_output_op(this, output_vreg, output_op)];
        let mapped_inputs = Self::convert_inputs(this, input_size, inputs);
        Self::emit(
            this,
            ArchOpcode::ArchNop as u32,
            1,
            &raw mut outputs as *mut InstructionOperand,
            input_size,
            mapped_inputs,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            false,
        );
        output_vreg
    }

    pub unsafe fn emit_oi_test_operand(
        this: *mut Self,
        output_op: TestOperand,
        input_op_0: TestOperand,
        input_op_1: TestOperand,
        input_op_2: TestOperand,
        input_op_3: TestOperand,
    ) -> VReg {
        let mut inputs: [TestOperand; 4] = [input_op_0, input_op_1, input_op_2, input_op_3];
        Self::emit_oi(
            this,
            output_op,
            count_inputs(arraysize!(inputs), &raw mut inputs as *mut TestOperand),
            &raw mut inputs as *mut TestOperand,
        )
    }

    pub unsafe fn emit_ooi(
        this: *mut Self,
        output_op_0: TestOperand,
        output_op_1: TestOperand,
        input_size: usize,
        inputs: *mut TestOperand,
    ) -> pair<VReg, VReg> {
        let output_vregs = make_pair::<VReg, VReg>(Self::new_reg(this, output_op_0), Self::new_reg(this, output_op_1));
        let mut outputs: [InstructionOperand; 2] = [
            Self::convert_output_op(this, output_vregs.first, output_op_0),
            Self::convert_output_op(this, output_vregs.second, output_op_1),
        ];
        let mapped_inputs = Self::convert_inputs(this, input_size, inputs);
        Self::emit(
            this,
            ArchOpcode::ArchNop as u32,
            2,
            &raw mut outputs as *mut InstructionOperand,
            input_size,
            mapped_inputs,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            false,
        );
        output_vregs
    }

    pub unsafe fn emit_ooi_test_operand(
        this: *mut Self,
        output_op_0: TestOperand,
        output_op_1: TestOperand,
        input_op_0: TestOperand,
        input_op_1: TestOperand,
        input_op_2: TestOperand,
        input_op_3: TestOperand,
    ) -> pair<VReg, VReg> {
        let mut inputs: [TestOperand; 4] = [input_op_0, input_op_1, input_op_2, input_op_3];
        Self::emit_ooi(
            this,
            output_op_0,
            output_op_1,
            count_inputs(arraysize!(inputs), &raw mut inputs as *mut TestOperand),
            &raw mut inputs as *mut TestOperand,
        )
    }

    pub unsafe fn emit_call(
        this: *mut Self,
        output_op: TestOperand,
        input_size: usize,
        inputs: *mut TestOperand,
    ) -> VReg {
        let output_vreg = Self::new_reg(this, output_op);
        let mut outputs: [InstructionOperand; 1] = [Self::convert_output_op(this, output_vreg, output_op)];
        check!(
            UnallocatedOperand::cast_instruction_operand(&raw const outputs[0]).has_fixed_policy(),
            c"UnallocatedOperand::cast(outputs[0]).HasFixedPolicy()"
        );
        let mapped_inputs = Self::convert_inputs(this, input_size, inputs);
        Self::emit(
            this,
            ArchOpcode::ArchCallCodeObject as u32,
            1,
            &raw mut outputs as *mut InstructionOperand,
            input_size,
            mapped_inputs,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            true,
        );
        output_vreg
    }

    pub unsafe fn emit_call_test_operand(
        this: *mut Self,
        output_op: TestOperand,
        input_op_0: TestOperand,
        input_op_1: TestOperand,
        input_op_2: TestOperand,
        input_op_3: TestOperand,
    ) -> VReg {
        let mut inputs: [TestOperand; 4] = [input_op_0, input_op_1, input_op_2, input_op_3];
        Self::emit_call(
            this,
            output_op,
            count_inputs(arraysize!(inputs), &raw mut inputs as *mut TestOperand),
            &raw mut inputs as *mut TestOperand,
        )
    }

    pub unsafe fn emit_branch(this: *mut Self, input_op: TestOperand) -> *mut Instruction {
        let mut inputs: [InstructionOperand; 4] = [
            Self::convert_input_op(this, input_op),
            Self::convert_input_op(this, Self::imm(this, 0)),
            Self::convert_input_op(this, Self::imm(this, 0)),
            Self::convert_input_op(this, Self::imm(this, 0)),
        ];
        let opcode = ArchOpcode::ArchJmp as u32
            | BitFieldFlagsMode::encode_flags_mode(FlagsMode::Flags_branch)
            | BitFieldFlagsCondition::encode_flags_condition(FlagsCondition::Equal);
        let instruction = Self::new_instruction(
            this,
            opcode,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            4,
            &raw mut inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
        Self::add_instruction(this, instruction)
    }

    pub unsafe fn emit_fall_through(this: *mut Self) -> *mut Instruction {
        let instruction = Self::new_instruction(
            this,
            ArchOpcode::ArchNop as u32,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
        Self::add_instruction(this, instruction)
    }

    pub unsafe fn emit_jump(this: *mut Self, input_op: TestOperand) -> *mut Instruction {
        let mut inputs: [InstructionOperand; 1] = [Self::convert_input_op(this, input_op)];
        let instruction = Self::new_instruction(
            this,
            ArchOpcode::ArchJmp as u32,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            1,
            &raw mut inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
        Self::add_instruction(this, instruction)
    }

    pub unsafe fn new_instruction(
        this: *mut Self,
        code: u32,
        outputs_size: usize,
        outputs: *mut InstructionOperand,
        inputs_size: usize,
        inputs: *mut InstructionOperand,
        temps_size: usize,
        temps: *mut InstructionOperand,
    ) -> *mut Instruction {
        check_2!((*this).current_block, c"current_block_");
        Instruction::make_with_output_count(
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            code,
            outputs_size,
            outputs,
            inputs_size,
            inputs,
            temps_size,
            temps,
        )
    }

    pub unsafe fn unallocated(this: *mut Self, op: TestOperand, policy: ExtendedPolicy) -> InstructionOperand {
        UnallocatedOperand::with_policy(policy, op.vreg.value).base
    }

    pub unsafe fn unallocated_with_lifetime(
        this: *mut Self,
        op: TestOperand,
        policy: ExtendedPolicy,
        lifetime: UnallocatedOperandLifetime,
    ) -> InstructionOperand {
        UnallocatedOperand::with_policy_and_lifetime(policy, lifetime, op.vreg.value).base
    }

    pub unsafe fn unallocated_with_index(
        this: *mut Self,
        op: TestOperand,
        policy: ExtendedPolicy,
        index: i32,
    ) -> InstructionOperand {
        UnallocatedOperand::with_policy_and_virtual_register(policy, index, op.vreg.value).base
    }

    pub unsafe fn unallocated_basic_policy(
        this: *mut Self,
        op: TestOperand,
        policy: BasicPolicy,
        index: i32,
    ) -> InstructionOperand {
        UnallocatedOperand::with_policy_basic_policy(policy, index, op.vreg.value).base
    }

    pub unsafe fn convert_inputs(
        this: *mut Self,
        input_size: usize,
        inputs: *mut TestOperand,
    ) -> *mut InstructionOperand {
        let mapped_inputs = Zone::allocate_array::<InstructionOperand>(
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            input_size as i32 as usize,
        );
        for i in 0..input_size {
            *mapped_inputs.add(i) = Self::convert_input_op(this, *inputs.add(i));
        }
        mapped_inputs
    }

    pub unsafe fn convert_input_op(this: *mut Self, op: TestOperand) -> InstructionOperand {
        if matches!(op.type_, TestOperandType::Immediate) {
            let _cmp = cmp_eq_impl_i32(op.vreg.value, Self::NO_VALUE);
            rt::check!(_cmp, v8_fatal, c"op.vreg_.value_ == kNoValue");
            return ImmediateOperand::new(ImmediateType::INLINE_INT32, op.value).base;
        }
        let _cmp = cmp_ne_impl_i32(op.vreg.value, Self::NO_VALUE);
        rt::check!(_cmp, v8_fatal, c"op.vreg_.value_ != kNoValue");
        match op.type_ {
            TestOperandType::None => {
                return Self::unallocated_with_lifetime(
                    this,
                    op,
                    ExtendedPolicy::NONE,
                    UnallocatedOperandLifetime::USED_AT_START,
                );
            }
            TestOperandType::Unique => return Self::unallocated(this, op, ExtendedPolicy::NONE),
            TestOperandType::UniqueRegister => return Self::unallocated(this, op, ExtendedPolicy::MUST_HAVE_REGISTER),
            TestOperandType::Register => {
                return Self::unallocated_with_lifetime(
                    this,
                    op,
                    ExtendedPolicy::MUST_HAVE_REGISTER,
                    UnallocatedOperandLifetime::USED_AT_START,
                );
            }
            TestOperandType::Slot => {
                return Self::unallocated_with_lifetime(
                    this,
                    op,
                    ExtendedPolicy::MUST_HAVE_SLOT,
                    UnallocatedOperandLifetime::USED_AT_START,
                );
            }
            TestOperandType::DeoptArg => {
                return Self::unallocated_with_lifetime(
                    this,
                    op,
                    ExtendedPolicy::REGISTER_OR_SLOT,
                    UnallocatedOperandLifetime::USED_AT_END,
                );
            }
            TestOperandType::FixedRegister => {
                let rep = Self::get_canonical_rep(this, op);
                check!(
                    0 <= op.value && op.value < Self::get_num_regs(this, rep),
                    c"0 <= op.value_ && op.value_ < GetNumRegs(rep)"
                );
                if ((**(this as *const *const InstructionSequenceTestVtable)).does_register_allocation)(this) {
                    let extended_policy: ExtendedPolicy = if is_floating_point(rep) {
                        ExtendedPolicy::FIXED_FP_REGISTER
                    } else {
                        ExtendedPolicy::FIXED_REGISTER
                    };
                    return Self::unallocated_with_index(this, op, extended_policy, op.value);
                } else {
                    return AllocatedOperand::new(LocationKind::REGISTER, rep, op.value).base.base;
                }
            }
            TestOperandType::FixedSlot => {
                if ((**(this as *const *const InstructionSequenceTestVtable)).does_register_allocation)(this) {
                    return Self::unallocated_basic_policy(this, op, BasicPolicy::FIXED_SLOT, op.value);
                } else {
                    return AllocatedOperand::new(
                        LocationKind::STACK_SLOT,
                        Self::get_canonical_rep(this, op),
                        op.value,
                    )
                    .base
                    .base;
                }
            }
            _ => {}
        }
        unreachable!()
    }

    pub unsafe fn convert_output_op(this: *mut Self, vreg: VReg, mut op: TestOperand) -> InstructionOperand {
        let _cmp = cmp_eq_impl_i32(op.vreg.value, Self::NO_VALUE);
        rt::check!(_cmp, v8_fatal, c"op.vreg_.value_ == kNoValue");
        op.vreg = vreg;
        match op.type_ {
            TestOperandType::SameAsInput => return Self::unallocated(this, op, ExtendedPolicy::SAME_AS_INPUT),
            TestOperandType::Register => return Self::unallocated(this, op, ExtendedPolicy::MUST_HAVE_REGISTER),
            TestOperandType::FixedSlot => {
                if ((**(this as *const *const InstructionSequenceTestVtable)).does_register_allocation)(this) {
                    return Self::unallocated_basic_policy(this, op, BasicPolicy::FIXED_SLOT, op.value);
                } else {
                    return AllocatedOperand::new(
                        LocationKind::STACK_SLOT,
                        Self::get_canonical_rep(this, op),
                        op.value,
                    )
                    .base
                    .base;
                }
            }
            TestOperandType::FixedRegister => {
                let rep = Self::get_canonical_rep(this, op);
                check!(
                    0 <= op.value && op.value < Self::get_num_regs(this, rep),
                    c"0 <= op.value_ && op.value_ < GetNumRegs(rep)"
                );
                if ((**(this as *const *const InstructionSequenceTestVtable)).does_register_allocation)(this) {
                    let extended_policy: ExtendedPolicy = if is_floating_point(rep) {
                        ExtendedPolicy::FIXED_FP_REGISTER
                    } else {
                        ExtendedPolicy::FIXED_REGISTER
                    };
                    return Self::unallocated_with_index(this, op, extended_policy, op.value);
                } else {
                    return AllocatedOperand::new(LocationKind::REGISTER, rep, op.value).base.base;
                }
            }
            _ => {}
        }
        unreachable!()
    }

    pub unsafe fn new_block(this: *mut Self, deferred: bool) -> *mut InstructionBlock {
        check_null!((*this).current_block, c"(current_block_) == nullptr");
        let rpo = RpoNumber::from_int(
            ZoneVector::<*mut InstructionBlock>::size(&raw const (*this).instruction_blocks) as i32
        );
        let mut loop_header = RpoNumber::invalid();
        let mut loop_end = RpoNumber::invalid();
        if !VectorLoopData::empty(&raw const (*this).loop_blocks) {
            let loop_data = VectorLoopData::back(&raw mut (*this).loop_blocks);
            // This is a loop header.
            if !(*loop_data).loop_header.is_valid() {
                loop_end = RpoNumber::from_int(rpo.to_int().wrapping_add((*loop_data).expected_blocks));
                (*loop_data).expected_blocks = (*loop_data).expected_blocks.wrapping_sub(1);
                (*loop_data).loop_header = rpo;
            } else {
                // This is a loop body.
                check_ne!(0, (*loop_data).expected_blocks, c"0 != loop_data.expected_blocks_");
                // TODO(dcarney): handle nested loops.
                (*loop_data).expected_blocks = (*loop_data).expected_blocks.wrapping_sub(1);
                loop_header = (*loop_data).loop_header;
            }
        }
        // Construct instruction block.
        let instruction_block = Zone::make_instruction_block(
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            rpo,
            loop_header,
            loop_end,
            RpoNumber::invalid(),
            deferred,
            false,
        );
        ZoneVector::<*mut InstructionBlock>::push_back(
            &raw mut (*this).instruction_blocks,
            &raw const instruction_block,
        );
        (*this).current_block = instruction_block;
        InstructionSequence::start_block(Self::sequence(this), rpo);
        instruction_block
    }

    /// Called after all instructions have been inserted.
    pub unsafe fn wire_blocks(this: *mut Self) {
        check!(Self::current_block(this).is_null(), c"!current_block()");
        check!(
            ZoneVector::<*mut InstructionBlock>::size(&raw const (*this).instruction_blocks)
                == VectorBlockCompletion::size(&raw const (*this).completions),
            c"instruction_blocks_.size() == completions_.size()"
        );
        check!(VectorLoopData::empty(&raw const (*this).loop_blocks), c"loop_blocks_.empty()");
        // Wire in end block to look like a scheduler produced cfg.
        let end_block = Self::new_block(this, false);
        Self::emit(
            this,
            ArchOpcode::ArchNop as u32,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            false,
        );
        (*this).current_block = std::ptr::null_mut::<InstructionBlock>();
        InstructionSequence::end_block(Self::sequence(this), InstructionBlock::rpo_number(end_block));
        let mut offset: usize = 0;
        for completion in rt::each(
            VectorBlockCompletion::begin(&raw mut (*this).completions).__i,
            VectorBlockCompletion::end(&raw mut (*this).completions).__i,
        ) {
            match (*completion).type_ {
                BlockCompletionType::BlockEnd => {
                    let block =
                        *ZoneVector::<*mut InstructionBlock>::index(&raw mut (*this).instruction_blocks, offset);
                    ZoneVector::<RpoNumber>::push_back_move(
                        InstructionBlock::successors(block),
                        &mut InstructionBlock::rpo_number(end_block),
                    );
                    ZoneVector::<RpoNumber>::push_back_move(
                        InstructionBlock::predecessors(end_block),
                        &mut InstructionBlock::rpo_number(block),
                    );
                }
                // Fallthrough.
                BlockCompletionType::FallThrough | BlockCompletionType::Jump => {
                    Self::wire_block(this, offset, (*completion).offset_0);
                }
                BlockCompletionType::Branch => {
                    Self::wire_block(this, offset, (*completion).offset_0);
                    Self::wire_block(this, offset, (*completion).offset_1);
                }
            }
            offset = offset.wrapping_add(1);
        }
        Self::calculate_dominators(this);
    }

    pub unsafe fn wire_block(this: *mut Self, block_offset: usize, jump_offset: i32) {
        let target_block_offset = block_offset.wrapping_add(jump_offset as usize);
        check!(
            block_offset < ZoneVector::<*mut InstructionBlock>::size(&raw const (*this).instruction_blocks),
            c"block_offset < instruction_blocks_.size()"
        );
        check!(
            target_block_offset < ZoneVector::<*mut InstructionBlock>::size(&raw const (*this).instruction_blocks),
            c"target_block_offset < instruction_blocks_.size()"
        );
        let block = *ZoneVector::<*mut InstructionBlock>::index(&raw mut (*this).instruction_blocks, block_offset);
        let target =
            *ZoneVector::<*mut InstructionBlock>::index(&raw mut (*this).instruction_blocks, target_block_offset);
        ZoneVector::<RpoNumber>::push_back_move(
            InstructionBlock::successors(block),
            &mut InstructionBlock::rpo_number(target),
        );
        ZoneVector::<RpoNumber>::push_back_move(
            InstructionBlock::predecessors(target),
            &mut InstructionBlock::rpo_number(block),
        );
    }

    pub unsafe fn calculate_dominators(this: *mut Self) {
        check_gt_3!(
            ZoneVector::<*mut InstructionBlock>::size(&raw const (*this).instruction_blocks),
            0,
            c"instruction_blocks_.size() > 0"
        );
        let mut dominator_depth = ZoneVector::<i32>::with_size_and_def(
            ZoneVector::<*mut InstructionBlock>::size(&raw const (*this).instruction_blocks),
            -1,
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
        );
        let _cmp = cmp_eq_impl_rpo_number(
            InstructionBlock::rpo_number(*ZoneVector::<*mut InstructionBlock>::index(
                &raw mut (*this).instruction_blocks,
                0,
            )),
            RpoNumber::from_int(0),
        );
        rt::check!(_cmp, v8_fatal, c"instruction_blocks_[0]->rpo_number() == RpoNumber::FromInt(0)");
        *ZoneVector::<i32>::index(&raw mut dominator_depth, 0) = 0;
        InstructionBlock::set_dominator(
            *ZoneVector::<*mut InstructionBlock>::index(&raw mut (*this).instruction_blocks, 0),
            RpoNumber::from_int(0),
        );
        let mut i: usize = 1;
        while i < ZoneVector::<*mut InstructionBlock>::size(&raw const (*this).instruction_blocks) {
            let block = *ZoneVector::<*mut InstructionBlock>::index(&raw mut (*this).instruction_blocks, i);
            let mut pred = ZoneVector::<RpoNumber>::begin(InstructionBlock::predecessors(block));
            let end = ZoneVector::<RpoNumber>::end(InstructionBlock::predecessors(block));
            let mut dominator = *pred;
            // For multiple predecessors, walk up the dominator tree until a common
            // dominator is found. Visitation order guarantees that all predecessors
            // except for backwards edges have been visited.
            pred = pred.add(1);
            while pred != end {
                'next: {
                    // Don't examine backwards edges.
                    if *ZoneVector::<i32>::index(&raw mut dominator_depth, (*pred).to_int() as usize) < 0 {
                        break 'next;
                    }
                    let mut other = *pred;
                    while dominator.ne(other) {
                        if *ZoneVector::<i32>::index(&raw mut dominator_depth, dominator.to_int() as usize)
                            < *ZoneVector::<i32>::index(&raw mut dominator_depth, other.to_int() as usize)
                        {
                            other = InstructionBlock::dominator(*ZoneVector::<*mut InstructionBlock>::index(
                                &raw mut (*this).instruction_blocks,
                                other.to_int() as usize,
                            ));
                        } else {
                            dominator = InstructionBlock::dominator(*ZoneVector::<*mut InstructionBlock>::index(
                                &raw mut (*this).instruction_blocks,
                                dominator.to_int() as usize,
                            ));
                        }
                    }
                }
                pred = pred.add(1);
            }
            InstructionBlock::set_dominator(block, dominator);
            *ZoneVector::<i32>::index(&raw mut dominator_depth, i) =
                (*ZoneVector::<i32>::index(&raw mut dominator_depth, dominator.to_int() as usize)).wrapping_add(1);
            i += 1;
        }
    }

    pub unsafe fn emit(
        this: *mut Self,
        code: u32,
        outputs_size: usize,
        outputs: *mut InstructionOperand,
        inputs_size: usize,
        inputs: *mut InstructionOperand,
        temps_size: usize,
        temps: *mut InstructionOperand,
        is_call: bool,
    ) -> *mut Instruction {
        let instruction =
            Self::new_instruction(this, code, outputs_size, outputs, inputs_size, inputs, temps_size, temps);
        if is_call {
            Instruction::mark_as_call(instruction);
        }
        Self::add_instruction(this, instruction)
    }

    pub unsafe fn add_instruction(this: *mut Self, instruction: *mut Instruction) -> *mut Instruction {
        InstructionSequence::add_instruction(Self::sequence(this), instruction);
        instruction
    }
}

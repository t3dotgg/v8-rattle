// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/backend/instruction-sequence-unittest.cc, test/unittests/compiler/backend/instruction-sequence-unittest.h

use std::ptr;
use crate::lib::array::array;
use crate::lib::map::MapInstruction;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::tree::TreeNodeInstruction;
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::vector;
use crate::src::base::bit_field::{FlagsConditionField, FlagsModeField};
use crate::src::base::logging::{
    check, check_2, check_eq, check_gt_2, check_lt_2, check_ne, check_not_null, check_null, unreachable, v8_fatal,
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
use crate::src::zone::zone_containers::{InstructionBlocks, IntVector};
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_rpo_number;
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolateAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestSetupShouldBeSpelledSetUp};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSequenceTest {
    pub base: TestWithIsolateAndZone,
    pub config: unique_ptr<RegisterConfiguration, default_delete<RegisterConfiguration>>,
    pub sequence: Ptr<InstructionSequence>,
    pub num_general_registers: i32,
    pub num_double_registers: i32,
    pub num_simd128_registers: i32,
    pub num_simd256_registers: i32,
    /// Block building state.
    pub instruction_blocks: InstructionBlocks,
    pub instructions: MapInstruction,
    pub completions: vector<BlockCompletion, allocator<BlockCompletion>>,
    pub loop_blocks: vector<LoopData, allocator<LoopData>>,
    pub current_block: Ptr<InstructionBlock>,
    pub block_returns: bool,
}

rt::derives!(InstructionSequenceTest, base: TestWithIsolateAndZone);

impl InstructionSequenceTest {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INSTRUCTION_SEQUENCE_TEST_VTABLE));
        self.loop_blocks.destroy();
        self.completions.destroy();
        self.instructions.destroy_3::<allocator<TreeNodeInstruction>>();
        self.config.destroy::<(), (), (), ()>();
        TestWithIsolateAndZone::destroy(self);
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
    pub unsafe fn from_phi_instruction(phi: Ptr<PhiInstruction>) -> Self {
        Self { value: phi.virtual_register(), rep: InstructionSequenceTest::NO_REP }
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
        let _cmp = Self::NO_VALUE != index;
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
    pub unsafe fn parameter(&self, output_op: TestOperand) -> VReg { self.define(output_op) }

    #[inline]
    pub unsafe fn fp_parameter(&self, rep: MachineRepresentation) -> VReg {
        self.parameter(Self::fp_reg(Self::NO_VALUE, rep))
    }

    #[inline]
    pub unsafe fn get_canonical_rep(&self, op: TestOperand) -> MachineRepresentation {
        if is_floating_point(op.rep) {
            op.rep
        } else {
            self.sequence();
            InstructionSequence::default_representation()
        }
    }

    #[inline]
    pub unsafe fn return_(&self, vreg: VReg) -> Ptr<Instruction> { self.return_test_operand(Self::reg(vreg, 0)) }

    #[inline]
    pub unsafe fn current_block(&self) -> Ptr<InstructionBlock> { self.current_block }

    #[inline(always)]
    pub unsafe fn dyn_does_register_allocation(&self) -> bool {
        ((*self.p().cast::<Ptr<InstructionSequenceTestVtable>>()).does_register_allocation)(self.p().raw())
    }

    #[inline]
    pub unsafe fn does_register_allocation(&self) -> bool { true }

    #[inline]
    pub unsafe fn new_reg(&self, op: TestOperand) -> VReg {
        let vreg = self.sequence().next_virtual_register();
        if is_floating_point(op.rep) {
            self.sequence().mark_as_representation(op.rep, vreg);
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
        type_info: ptr::null(),
        slots: InstructionSequenceTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            does_register_allocation: |p0| unsafe { (*p0).does_register_allocation() },
        },
    },));

pub static ALLOCATABLE_CODES: rt::Global<array<i32, 16>> =
    rt::Global::new(array::<i32, 16> { __elems: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15] });

impl InstructionSequenceTest {
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INSTRUCTION_SEQUENCE_TEST_VTABLE));
        self.m().config = unique_ptr::<RegisterConfiguration, default_delete<RegisterConfiguration>>::new();
        self.m().sequence = Ptr::null();
        self.m().num_general_registers = NUM_REGISTERS as i32;
        self.m().num_double_registers = NUM_REGISTERS as i32;
        self.m().num_simd128_registers = NUM_REGISTERS as i32;
        self.m().num_simd256_registers = NUM_REGISTERS as i32;
        self.m().instruction_blocks = InstructionBlocks::new(self.zone());
        self.instructions.construct();
        self.m().completions = vector::<BlockCompletion, allocator<BlockCompletion>>::new();
        self.m().loop_blocks = vector::<LoopData, allocator<LoopData>>::new();
        self.m().current_block = Ptr::null();
        self.m().block_returns = false;
    }

    pub unsafe fn set_num_regs(&self, num_general_registers: i32, num_double_registers: i32) {
        check!(!self.config.to_bool(), c"!config_");
        check!(self.instructions.empty(), c"instructions_.empty()");
        check!(self.instruction_blocks.empty(), c"instruction_blocks_.empty()");
        let _cmp = NUM_REGISTERS as i32 >= num_general_registers;
        rt::check!(_cmp, v8_fatal, c"Register::kNumRegisters >= num_general_registers");
        let _cmp = NUM_REGISTERS as i32 >= num_double_registers;
        rt::check!(_cmp, v8_fatal, c"DoubleRegister::kNumRegisters >= num_double_registers");
        self.m().num_general_registers = num_general_registers;
        self.m().num_double_registers = num_double_registers;
    }

    pub unsafe fn get_num_regs(&self, rep: MachineRepresentation) -> i32 {
        match rep {
            MachineRepresentation::Float32 => self.config().num_float_registers(),
            MachineRepresentation::Float64 => self.config().num_double_registers(),
            MachineRepresentation::Simd128 => self.config().num_simd128_registers(),
            MachineRepresentation::Simd256 => self.config().num_simd256_registers(),
            _ => self.config().num_general_registers(),
        }
    }

    pub unsafe fn get_allocatable_code(&self, index: i32, rep: MachineRepresentation) -> i32 {
        match rep {
            MachineRepresentation::Float32 => self.config().get_allocatable_float_code(index),
            MachineRepresentation::Float64 => self.config().get_allocatable_double_code(index),
            MachineRepresentation::Simd128 => self.config().get_allocatable_simd128_code(index),
            MachineRepresentation::Simd256 => self.config().get_allocatable_simd256_code(index),
            _ => self.config().get_allocatable_general_code(index),
        }
    }

    pub unsafe fn config(&self) -> Ptr<RegisterConfiguration> {
        if !self.config.to_bool() {
            self.config.reset::<(), (), (), ()>({
                let p = rt::operator_new(size_of::<RegisterConfiguration>()).cast::<RegisterConfiguration>();
                p.construct(
                    FP_ALIASING,
                    self.num_general_registers,
                    self.num_double_registers,
                    self.num_simd128_registers,
                    self.num_simd256_registers,
                    self.num_general_registers,
                    self.num_double_registers,
                    self.num_simd128_registers,
                    self.num_simd256_registers,
                    ALLOCATABLE_CODES.p().data_mut(),
                    ALLOCATABLE_CODES.p().data_mut(),
                    ALLOCATABLE_CODES.p().data_mut(),
                );
                p
            });
        }
        self.config.get()
    }

    pub unsafe fn sequence(&self) -> Ptr<InstructionSequence> {
        if self.sequence.is_null() {
            self.m().sequence = self.zone().make_instruction_sequence(
                InternalTestWithIsolate::isolate(self),
                self.zone(),
                self.instruction_blocks.p(),
            );
            InstructionSequence::set_register_configuration_for_testing(self.config());
        }
        self.sequence
    }

    pub unsafe fn start_loop(&self, loop_blocks: i32) {
        check_null!(self.current_block, c"(current_block_) == nullptr");
        if !self.loop_blocks.empty() {
            check!(!self.loop_blocks.back_mut().loop_header.is_valid(), c"!loop_blocks_.back().loop_header_.IsValid()");
        }
        let loop_data = LoopData { loop_header: RpoNumber::invalid(), expected_blocks: loop_blocks };
        self.loop_blocks.push_back_copy(loop_data);
    }

    pub unsafe fn end_loop(&self) {
        check_null!(self.current_block, c"(current_block_) == nullptr");
        check!(!self.loop_blocks.empty(), c"!loop_blocks_.empty()");
        check_eq!(0, self.loop_blocks.back_mut().expected_blocks, c"0 == loop_blocks_.back().expected_blocks_");
        self.loop_blocks.pop_back();
    }

    pub unsafe fn start_block(&self, deferred: bool) {
        self.m().block_returns = false;
        self.new_block(deferred);
    }

    pub unsafe fn end_block(&self, mut completion: BlockCompletion) -> Ptr<Instruction> {
        let mut result: Ptr<Instruction> = Ptr::null();
        if self.block_returns {
            check!(
                matches!(completion.type_, BlockCompletionType::BlockEnd | BlockCompletionType::FallThrough),
                c"completion.type_ == kBlockEnd || completion.type_ == kFallThrough"
            );
            completion.type_ = BlockCompletionType::BlockEnd;
        }
        match completion.type_ {
            BlockCompletionType::BlockEnd => {}
            BlockCompletionType::FallThrough => {
                result = self.emit_jump(completion.op);
            }
            BlockCompletionType::Jump => {
                check!(!self.block_returns, c"!block_returns_");
                result = self.emit_jump(completion.op);
            }
            BlockCompletionType::Branch => {
                check!(!self.block_returns, c"!block_returns_");
                result = self.emit_branch(completion.op);
            }
        }
        self.completions.push_back_copy_3(completion.p());
        check_not_null!(self.current_block, c"(current_block_) != nullptr");
        let end = self.sequence().instructions().size() as i32;
        if self.current_block.code_start() == end {
            // Empty block.  Insert a nop.
            self.sequence().add_instruction(Instruction::make(self.zone(), ArchOpcode::ArchNop as u32));
        }
        self.sequence().end_block(self.current_block.rpo_number());
        self.m().current_block = Ptr::null();
        result
    }

    pub unsafe fn imm(&self, imm: i32) -> TestOperand {
        TestOperand::with_type_and_value(TestOperandType::Immediate, imm, Self::NO_REP)
    }

    pub unsafe fn define(&self, output_op: TestOperand) -> VReg {
        let vreg = self.new_reg(output_op);
        let mut outputs: [InstructionOperand; 1] = [self.convert_output_op(vreg, output_op)];
        self.emit(ArchOpcode::ArchNop as u32, 1, outputs.p().cast(), 0, Ptr::null(), 0, Ptr::null(), false);
        vreg
    }

    pub unsafe fn return_test_operand(&self, input_op_0: TestOperand) -> Ptr<Instruction> {
        self.m().block_returns = true;
        let mut inputs: [InstructionOperand; 1] = [self.convert_input_op(input_op_0)];
        self.emit(ArchOpcode::ArchRet as u32, 0, Ptr::null(), 1, inputs.p().cast(), 0, Ptr::null(), false)
    }

    pub unsafe fn phi_v_reg(
        &self,
        incoming_vreg_0: VReg,
        incoming_vreg_1: VReg,
        incoming_vreg_2: VReg,
        incoming_vreg_3: VReg,
    ) -> Ptr<PhiInstruction> {
        let mut inputs: [VReg; 4] = [incoming_vreg_0, incoming_vreg_1, incoming_vreg_2, incoming_vreg_3];
        let mut input_count: usize = 0;
        while input_count < arraysize!(inputs) {
            if inputs.p().cast::<VReg>().add(input_count).value == Self::NO_VALUE {
                break;
            }
            input_count += 1;
        }
        check_lt_2!(0, input_count, c"0 < input_count");
        let phi = self.zone().make_phi_instruction(self.zone(), self.new_reg(TestOperand::new()).value, input_count);
        for i in 0..input_count {
            self.set_input(phi, i, *inputs.p().cast::<VReg>().add(i));
        }
        self.current_block.add_phi(phi);
        phi
    }

    pub unsafe fn phi(&self, incoming_vreg_0: VReg, input_count: usize) -> Ptr<PhiInstruction> {
        let phi = self.zone().make_phi_instruction(self.zone(), self.new_reg(TestOperand::new()).value, input_count);
        self.set_input(phi, 0, incoming_vreg_0);
        self.current_block.add_phi(phi);
        phi
    }

    pub unsafe fn set_input(&self, phi: Ptr<PhiInstruction>, input: usize, vreg: VReg) {
        let _cmp = Self::NO_VALUE != vreg.value;
        rt::check!(_cmp, v8_fatal, c"kNoValue != vreg.value_");
        phi.set_input(input, vreg.value);
    }

    pub unsafe fn define_constant(&self, imm: i32) -> VReg {
        let vreg = self.new_reg(TestOperand::new());
        self.sequence().add_constant(vreg.value, {
            rt::local!(v = Constant::construct(imm));
            *v
        });
        let mut outputs: [InstructionOperand; 1] = [ConstantOperand::new(vreg.value).base];
        self.emit(ArchOpcode::ArchNop as u32, 1, outputs.p().cast(), 0, Ptr::null(), 0, Ptr::null(), false);
        vreg
    }

    pub unsafe fn emit_nop(&self) -> Ptr<Instruction> {
        self.emit(ArchOpcode::ArchNop as u32, 0, Ptr::null(), 0, Ptr::null(), 0, Ptr::null(), false)
    }
}

pub unsafe fn count_inputs(size: usize, inputs: Ptr<TestOperand>) -> usize {
    let mut i: usize = 0;
    while i < size {
        if matches!(inputs.add(i).type_, TestOperandType::Invalid) {
            break;
        }
        i += 1;
    }
    i
}

impl InstructionSequenceTest {
    pub unsafe fn emit_i(&self, input_size: usize, inputs: Ptr<TestOperand>) -> Ptr<Instruction> {
        let mapped_inputs = self.convert_inputs(input_size, inputs);
        self.emit(ArchOpcode::ArchNop as u32, 0, Ptr::null(), input_size, mapped_inputs, 0, Ptr::null(), false)
    }

    pub unsafe fn emit_i_test_operand(
        &self,
        input_op_0: TestOperand,
        input_op_1: TestOperand,
        input_op_2: TestOperand,
        input_op_3: TestOperand,
    ) -> Ptr<Instruction> {
        let mut inputs: [TestOperand; 4] = [input_op_0, input_op_1, input_op_2, input_op_3];
        self.emit_i(count_inputs(arraysize!(inputs), inputs.p().cast()), inputs.p().cast())
    }

    pub unsafe fn emit_oi(&self, output_op: TestOperand, input_size: usize, inputs: Ptr<TestOperand>) -> VReg {
        let output_vreg = self.new_reg(output_op);
        let mut outputs: [InstructionOperand; 1] = [self.convert_output_op(output_vreg, output_op)];
        let mapped_inputs = self.convert_inputs(input_size, inputs);
        self.emit(ArchOpcode::ArchNop as u32, 1, outputs.p().cast(), input_size, mapped_inputs, 0, Ptr::null(), false);
        output_vreg
    }

    pub unsafe fn emit_oi_test_operand(
        &self,
        output_op: TestOperand,
        input_op_0: TestOperand,
        input_op_1: TestOperand,
        input_op_2: TestOperand,
        input_op_3: TestOperand,
    ) -> VReg {
        let mut inputs: [TestOperand; 4] = [input_op_0, input_op_1, input_op_2, input_op_3];
        self.emit_oi(output_op, count_inputs(arraysize!(inputs), inputs.p().cast()), inputs.p().cast())
    }

    pub unsafe fn emit_ooi(
        &self,
        output_op_0: TestOperand,
        output_op_1: TestOperand,
        input_size: usize,
        inputs: Ptr<TestOperand>,
    ) -> pair<VReg, VReg> {
        let output_vregs =
            make_pair::<VReg, VReg, _, _, VReg, VReg>(self.new_reg(output_op_0), self.new_reg(output_op_1));
        let mut outputs: [InstructionOperand; 2] = [
            self.convert_output_op(output_vregs.first, output_op_0),
            self.convert_output_op(output_vregs.second, output_op_1),
        ];
        let mapped_inputs = self.convert_inputs(input_size, inputs);
        self.emit(ArchOpcode::ArchNop as u32, 2, outputs.p().cast(), input_size, mapped_inputs, 0, Ptr::null(), false);
        output_vregs
    }

    pub unsafe fn emit_ooi_test_operand(
        &self,
        output_op_0: TestOperand,
        output_op_1: TestOperand,
        input_op_0: TestOperand,
        input_op_1: TestOperand,
        input_op_2: TestOperand,
        input_op_3: TestOperand,
    ) -> pair<VReg, VReg> {
        let mut inputs: [TestOperand; 4] = [input_op_0, input_op_1, input_op_2, input_op_3];
        self.emit_ooi(output_op_0, output_op_1, count_inputs(arraysize!(inputs), inputs.p().cast()), inputs.p().cast())
    }

    pub unsafe fn emit_call(&self, output_op: TestOperand, input_size: usize, inputs: Ptr<TestOperand>) -> VReg {
        let output_vreg = self.new_reg(output_op);
        let mut outputs: [InstructionOperand; 1] = [self.convert_output_op(output_vreg, output_op)];
        check!(
            UnallocatedOperand::cast_instruction_operand(outputs[0].p()).has_fixed_policy(),
            c"UnallocatedOperand::cast(outputs[0]).HasFixedPolicy()"
        );
        let mapped_inputs = self.convert_inputs(input_size, inputs);
        self.emit(
            ArchOpcode::ArchCallCodeObject as u32,
            1,
            outputs.p().cast(),
            input_size,
            mapped_inputs,
            0,
            Ptr::null(),
            true,
        );
        output_vreg
    }

    pub unsafe fn emit_call_test_operand(
        &self,
        output_op: TestOperand,
        input_op_0: TestOperand,
        input_op_1: TestOperand,
        input_op_2: TestOperand,
        input_op_3: TestOperand,
    ) -> VReg {
        let mut inputs: [TestOperand; 4] = [input_op_0, input_op_1, input_op_2, input_op_3];
        self.emit_call(output_op, count_inputs(arraysize!(inputs), inputs.p().cast()), inputs.p().cast())
    }

    pub unsafe fn emit_branch(&self, input_op: TestOperand) -> Ptr<Instruction> {
        let mut inputs: [InstructionOperand; 4] = [
            self.convert_input_op(input_op),
            self.convert_input_op(self.imm(0)),
            self.convert_input_op(self.imm(0)),
            self.convert_input_op(self.imm(0)),
        ];
        let opcode = ArchOpcode::ArchJmp as u32
            | FlagsModeField::encode(FlagsMode::Flags_branch)
            | FlagsConditionField::encode(FlagsCondition::Equal);
        let instruction = self.new_instruction(opcode, 0, Ptr::null(), 4, inputs.p().cast(), 0, Ptr::null());
        self.add_instruction(instruction)
    }

    pub unsafe fn emit_fall_through(&self) -> Ptr<Instruction> {
        let instruction =
            self.new_instruction(ArchOpcode::ArchNop as u32, 0, Ptr::null(), 0, Ptr::null(), 0, Ptr::null());
        self.add_instruction(instruction)
    }

    pub unsafe fn emit_jump(&self, input_op: TestOperand) -> Ptr<Instruction> {
        let mut inputs: [InstructionOperand; 1] = [self.convert_input_op(input_op)];
        let instruction =
            self.new_instruction(ArchOpcode::ArchJmp as u32, 0, Ptr::null(), 1, inputs.p().cast(), 0, Ptr::null());
        self.add_instruction(instruction)
    }

    pub unsafe fn new_instruction(
        &self,
        code: u32,
        outputs_size: usize,
        outputs: Ptr<InstructionOperand>,
        inputs_size: usize,
        inputs: Ptr<InstructionOperand>,
        temps_size: usize,
        temps: Ptr<InstructionOperand>,
    ) -> Ptr<Instruction> {
        check_2!(self.current_block, c"current_block_");
        Instruction::make_with_output_count(
            self.zone(),
            code,
            outputs_size,
            outputs,
            inputs_size,
            inputs,
            temps_size,
            temps,
        )
    }

    pub unsafe fn unallocated(&self, op: TestOperand, policy: ExtendedPolicy) -> InstructionOperand {
        UnallocatedOperand::with_policy(policy, op.vreg.value).base
    }

    pub unsafe fn unallocated_with_lifetime(
        &self,
        op: TestOperand,
        policy: ExtendedPolicy,
        lifetime: UnallocatedOperandLifetime,
    ) -> InstructionOperand {
        UnallocatedOperand::with_policy_and_lifetime(policy, lifetime, op.vreg.value).base
    }

    pub unsafe fn unallocated_with_index(
        &self,
        op: TestOperand,
        policy: ExtendedPolicy,
        index: i32,
    ) -> InstructionOperand {
        UnallocatedOperand::with_policy_and_virtual_register(policy, index, op.vreg.value).base
    }

    pub unsafe fn unallocated_basic_policy(
        &self,
        op: TestOperand,
        policy: BasicPolicy,
        index: i32,
    ) -> InstructionOperand {
        UnallocatedOperand::with_policy_basic_policy(policy, index, op.vreg.value).base
    }

    pub unsafe fn convert_inputs(&self, input_size: usize, inputs: Ptr<TestOperand>) -> Ptr<InstructionOperand> {
        let mapped_inputs = self.zone().allocate_array::<InstructionOperand>(input_size as i32 as usize);
        for i in 0..input_size {
            *mapped_inputs.add(i).m() = self.convert_input_op(*inputs.add(i));
        }
        mapped_inputs
    }

    pub unsafe fn convert_input_op(&self, op: TestOperand) -> InstructionOperand {
        if matches!(op.type_, TestOperandType::Immediate) {
            let _cmp = op.vreg.value == Self::NO_VALUE;
            rt::check!(_cmp, v8_fatal, c"op.vreg_.value_ == kNoValue");
            return ImmediateOperand::new(ImmediateType::INLINE_INT32, op.value).base;
        }
        let _cmp = op.vreg.value != Self::NO_VALUE;
        rt::check!(_cmp, v8_fatal, c"op.vreg_.value_ != kNoValue");
        match op.type_ {
            TestOperandType::None => {
                return self.unallocated_with_lifetime(
                    op,
                    ExtendedPolicy::NONE,
                    UnallocatedOperandLifetime::USED_AT_START,
                );
            }
            TestOperandType::Unique => return self.unallocated(op, ExtendedPolicy::NONE),
            TestOperandType::UniqueRegister => return self.unallocated(op, ExtendedPolicy::MUST_HAVE_REGISTER),
            TestOperandType::Register => {
                return self.unallocated_with_lifetime(
                    op,
                    ExtendedPolicy::MUST_HAVE_REGISTER,
                    UnallocatedOperandLifetime::USED_AT_START,
                );
            }
            TestOperandType::Slot => {
                return self.unallocated_with_lifetime(
                    op,
                    ExtendedPolicy::MUST_HAVE_SLOT,
                    UnallocatedOperandLifetime::USED_AT_START,
                );
            }
            TestOperandType::DeoptArg => {
                return self.unallocated_with_lifetime(
                    op,
                    ExtendedPolicy::REGISTER_OR_SLOT,
                    UnallocatedOperandLifetime::USED_AT_END,
                );
            }
            TestOperandType::FixedRegister => {
                let rep = self.get_canonical_rep(op);
                check!(
                    0 <= op.value && op.value < self.get_num_regs(rep),
                    c"0 <= op.value_ && op.value_ < GetNumRegs(rep)"
                );
                if self.dyn_does_register_allocation() {
                    let extended_policy: ExtendedPolicy = if is_floating_point(rep) {
                        ExtendedPolicy::FIXED_FP_REGISTER
                    } else {
                        ExtendedPolicy::FIXED_REGISTER
                    };
                    return self.unallocated_with_index(op, extended_policy, op.value);
                } else {
                    return AllocatedOperand::new(LocationKind::REGISTER, rep, op.value).base.base;
                }
            }
            TestOperandType::FixedSlot => {
                if self.dyn_does_register_allocation() {
                    return self.unallocated_basic_policy(op, BasicPolicy::FIXED_SLOT, op.value);
                } else {
                    return AllocatedOperand::new(LocationKind::STACK_SLOT, self.get_canonical_rep(op), op.value)
                        .base
                        .base;
                }
            }
            _ => {}
        }
        unreachable!()
    }

    pub unsafe fn convert_output_op(&self, vreg: VReg, mut op: TestOperand) -> InstructionOperand {
        let _cmp = op.vreg.value == Self::NO_VALUE;
        rt::check!(_cmp, v8_fatal, c"op.vreg_.value_ == kNoValue");
        op.vreg = vreg;
        match op.type_ {
            TestOperandType::SameAsInput => return self.unallocated(op, ExtendedPolicy::SAME_AS_INPUT),
            TestOperandType::Register => return self.unallocated(op, ExtendedPolicy::MUST_HAVE_REGISTER),
            TestOperandType::FixedSlot => {
                if self.dyn_does_register_allocation() {
                    return self.unallocated_basic_policy(op, BasicPolicy::FIXED_SLOT, op.value);
                } else {
                    return AllocatedOperand::new(LocationKind::STACK_SLOT, self.get_canonical_rep(op), op.value)
                        .base
                        .base;
                }
            }
            TestOperandType::FixedRegister => {
                let rep = self.get_canonical_rep(op);
                check!(
                    0 <= op.value && op.value < self.get_num_regs(rep),
                    c"0 <= op.value_ && op.value_ < GetNumRegs(rep)"
                );
                if self.dyn_does_register_allocation() {
                    let extended_policy: ExtendedPolicy = if is_floating_point(rep) {
                        ExtendedPolicy::FIXED_FP_REGISTER
                    } else {
                        ExtendedPolicy::FIXED_REGISTER
                    };
                    return self.unallocated_with_index(op, extended_policy, op.value);
                } else {
                    return AllocatedOperand::new(LocationKind::REGISTER, rep, op.value).base.base;
                }
            }
            _ => {}
        }
        unreachable!()
    }

    pub unsafe fn new_block(&self, deferred: bool) -> Ptr<InstructionBlock> {
        check_null!(self.current_block, c"(current_block_) == nullptr");
        let rpo = RpoNumber::from_int(self.instruction_blocks.size() as i32);
        let mut loop_header = RpoNumber::invalid();
        let mut loop_end = RpoNumber::invalid();
        if !self.loop_blocks.empty() {
            let loop_data = self.loop_blocks.back_mut();
            // This is a loop header.
            if !loop_data.loop_header.is_valid() {
                loop_end = RpoNumber::from_int(rpo.to_int().wrapping_add(loop_data.expected_blocks));
                loop_data.m().expected_blocks = loop_data.expected_blocks.wrapping_sub(1);
                loop_data.m().loop_header = rpo;
            } else {
                // This is a loop body.
                check_ne!(0, loop_data.expected_blocks, c"0 != loop_data.expected_blocks_");
                // TODO(dcarney): handle nested loops.
                loop_data.m().expected_blocks = loop_data.expected_blocks.wrapping_sub(1);
                loop_header = loop_data.loop_header;
            }
        }
        // Construct instruction block.
        let instruction_block = self.zone().make_instruction_block(
            self.zone(),
            rpo,
            loop_header,
            loop_end,
            RpoNumber::invalid(),
            deferred,
            false,
        );
        self.instruction_blocks.push_back_copy(instruction_block.p());
        self.m().current_block = instruction_block;
        self.sequence().start_block(rpo);
        instruction_block
    }

    /// Called after all instructions have been inserted.
    pub unsafe fn wire_blocks(&self) {
        check!(self.current_block().is_null(), c"!current_block()");
        check!(
            self.instruction_blocks.size() == self.completions.size(),
            c"instruction_blocks_.size() == completions_.size()"
        );
        check!(self.loop_blocks.empty(), c"loop_blocks_.empty()");
        // Wire in end block to look like a scheduler produced cfg.
        let end_block = self.new_block(false);
        self.emit(ArchOpcode::ArchNop as u32, 0, Ptr::null(), 0, Ptr::null(), 0, Ptr::null(), false);
        self.m().current_block = Ptr::null();
        self.sequence().end_block(end_block.rpo_number());
        let mut offset: usize = 0;
        for completion in rt::each(self.completions.begin_mut().__i, self.completions.end_mut().__i) {
            match completion.type_ {
                BlockCompletionType::BlockEnd => {
                    let block = *self.instruction_blocks.index_mut(offset);
                    block.successors_mut().push_back(Ptr::to(&mut end_block.rpo_number()));
                    end_block.predecessors_mut().push_back(Ptr::to(&mut block.rpo_number()));
                }
                // Fallthrough.
                BlockCompletionType::FallThrough | BlockCompletionType::Jump => {
                    self.wire_block(offset, completion.offset_0);
                }
                BlockCompletionType::Branch => {
                    self.wire_block(offset, completion.offset_0);
                    self.wire_block(offset, completion.offset_1);
                }
            }
            offset = offset.wrapping_add(1);
        }
        self.calculate_dominators();
    }

    pub unsafe fn wire_block(&self, block_offset: usize, jump_offset: i32) {
        let target_block_offset = block_offset.wrapping_add(jump_offset as usize);
        check!(block_offset < self.instruction_blocks.size(), c"block_offset < instruction_blocks_.size()");
        check!(
            target_block_offset < self.instruction_blocks.size(),
            c"target_block_offset < instruction_blocks_.size()"
        );
        let block = *self.instruction_blocks.index_mut(block_offset);
        let target = *self.instruction_blocks.index_mut(target_block_offset);
        block.successors_mut().push_back(Ptr::to(&mut target.rpo_number()));
        target.predecessors_mut().push_back(Ptr::to(&mut block.rpo_number()));
    }

    pub unsafe fn calculate_dominators(&self) {
        check_gt_2!(self.instruction_blocks.size(), 0, c"instruction_blocks_.size() > 0");
        let dominator_depth = IntVector::with_size_and_def(self.instruction_blocks.size(), -1, self.zone());
        let _cmp = cmp_eq_impl_rpo_number((*self.instruction_blocks.index_mut(0)).rpo_number(), RpoNumber::from_int(0));
        rt::check!(_cmp, v8_fatal, c"instruction_blocks_[0]->rpo_number() == RpoNumber::FromInt(0)");
        *dominator_depth.index_mut(0).m() = 0;
        (*self.instruction_blocks.index_mut(0)).set_dominator(RpoNumber::from_int(0));
        let mut i: usize = 1;
        while i < self.instruction_blocks.size() {
            let block = *self.instruction_blocks.index_mut(i);
            let mut pred = block.predecessors_mut().begin_mut();
            let end = block.predecessors_mut().end_mut();
            rt::dcheck!(pred != end); // All blocks except start have predecessors.
            let mut dominator = *pred;
            // For multiple predecessors, walk up the dominator tree until a common
            // dominator is found. Visitation order guarantees that all predecessors
            // except for backwards edges have been visited.
            pred = pred.add(1);
            while pred != end {
                'next: {
                    // Don't examine backwards edges.
                    if *dominator_depth.index_mut(pred.to_int() as usize) < 0 {
                        break 'next;
                    }
                    let mut other = *pred;
                    while dominator.ne(other) {
                        if *dominator_depth.index_mut(dominator.to_int() as usize)
                            < *dominator_depth.index_mut(other.to_int() as usize)
                        {
                            other = (*self.instruction_blocks.index_mut(other.to_int() as usize)).dominator();
                        } else {
                            dominator = (*self.instruction_blocks.index_mut(dominator.to_int() as usize)).dominator();
                        }
                    }
                }
                pred = pred.add(1);
            }
            block.set_dominator(dominator);
            *dominator_depth.index_mut(i).m() =
                (*dominator_depth.index_mut(dominator.to_int() as usize)).wrapping_add(1);
            i += 1;
        }
    }

    pub unsafe fn emit(
        &self,
        code: u32,
        outputs_size: usize,
        outputs: Ptr<InstructionOperand>,
        inputs_size: usize,
        inputs: Ptr<InstructionOperand>,
        temps_size: usize,
        temps: Ptr<InstructionOperand>,
        is_call: bool,
    ) -> Ptr<Instruction> {
        let instruction = self.new_instruction(code, outputs_size, outputs, inputs_size, inputs, temps_size, temps);
        if is_call {
            instruction.mark_as_call();
        }
        self.add_instruction(instruction)
    }

    pub unsafe fn add_instruction(&self, instruction: Ptr<Instruction>) -> Ptr<Instruction> {
        self.sequence().add_instruction(instruction);
        instruction
    }
}

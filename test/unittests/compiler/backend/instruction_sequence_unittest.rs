// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/backend/instruction-sequence-unittest.cc, test/unittests/compiler/backend/instruction-sequence-unittest.h

use crate::lib::__memory::unique_ptr::unique_ptr_RegisterConfiguration;
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair};
use crate::lib::__vector::vector::{vector_BlockCompletion, vector_LoopData};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::map::map_i32_const_Instruction_ptr;
use crate::src::base::bit_field::{FlagsConditionField, FlagsModeField, base_kShift_28f21, base_kShift_c9e3a};
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::codegen::machine_type::{IsFloatingPoint, MachineRepresentation, machine_representation};
use crate::src::codegen::register_base::kNumRegisters;
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::x64::register_x64::kFPAliasing;
use crate::src::common::globals::kMinInt;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, Constant, ConstantOperand, ImmediateOperand, Instruction, InstructionBlock, InstructionOperand,
    InstructionSequence, LocationOperand, PhiInstruction, RpoNumber, UnallocatedOperand,
    UnallocatedOperand_BasicPolicy, UnallocatedOperand_ExtendedPolicy, UnallocatedOperand_Lifetime,
};
use crate::src::compiler::backend::instruction_codes::{
    kArchCallCodeObject, kArchJmp, kArchNop, kArchRet, kEqual, kFlags_branch,
};
use crate::src::copies::base::logging::{CmpGTImpl_usize_i32, CmpLTImpl_i32_usize, CmpNEImpl_i32_i32};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::src::base::logging::{CmpEQImpl_RpoNumber_ref_RpoNumber_ref, CmpGEImpl_i8_i32};
use crate::test_::unittests::test_utils::{
    TestWithIsolate, WithDefaultPlatformMixin, WithInternalIsolateMixin, WithZoneMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, Test_Setup_should_be_spelled_SetUp};

pub static kAllocatableCodes: rt::Global<__Cr_array_b7f31<i32, 16>> =
    rt::Global::new(__Cr_array_b7f31::<i32, 16> { __elems_: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15] });

impl InstructionSequenceTest {
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) = &raw const InstructionSequenceTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).config_ = unique_ptr_RegisterConfiguration::new_157();
        (*this).sequence_ = std::ptr::null_mut::<InstructionSequence>();
        (*this).num_general_registers_ = kNumRegisters as i32;
        (*this).num_double_registers_ = kNumRegisters as i32;
        (*this).num_simd128_registers_ = kNumRegisters as i32;
        (*this).num_simd256_registers_ = kNumRegisters as i32;
        (*this).instruction_blocks_ =
            ZoneVector::<*mut InstructionBlock>::new(WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ));
        map_i32_const_Instruction_ptr::ctor(&raw mut (*this).instructions_);
        (*this).completions_ = vector_BlockCompletion::new();
        (*this).loop_blocks_ = vector_LoopData::new();
        (*this).current_block_ = std::ptr::null_mut::<InstructionBlock>();
        (*this).block_returns_ = false;
    }

    pub unsafe fn SetNumRegs(this: *mut Self, num_general_registers: i32, num_double_registers: i32) {
        rt::check!(!(*this).config_.to_bool(), V8_Fatal, c"!config_");
        rt::check!(
            map_i32_const_Instruction_ptr::empty(&raw const (*this).instructions_),
            V8_Fatal,
            c"instructions_.empty()"
        );
        rt::check!(
            ZoneVector::<*mut InstructionBlock>::empty(&raw const (*this).instruction_blocks_),
            V8_Fatal,
            c"instruction_blocks_.empty()"
        );
        let _cmp = CmpGEImpl_i8_i32(kNumRegisters, num_general_registers);
        rt::check!(_cmp, V8_Fatal, c"Register::kNumRegisters >= num_general_registers");
        let _cmp = CmpGEImpl_i8_i32(kNumRegisters, num_double_registers);
        rt::check!(_cmp, V8_Fatal, c"DoubleRegister::kNumRegisters >= num_double_registers");
        (*this).num_general_registers_ = num_general_registers;
        (*this).num_double_registers_ = num_double_registers;
    }

    pub unsafe fn GetNumRegs(this: *mut Self, rep: MachineRepresentation) -> i32 {
        match rep {
            machine_representation::kFloat32 => RegisterConfiguration::num_float_registers(Self::config(this)),
            machine_representation::kFloat64 => RegisterConfiguration::num_double_registers(Self::config(this)),
            machine_representation::kSimd128 => RegisterConfiguration::num_simd128_registers(Self::config(this)),
            machine_representation::kSimd256 => RegisterConfiguration::num_simd256_registers(Self::config(this)),
            _ => RegisterConfiguration::num_general_registers(Self::config(this)),
        }
    }

    pub unsafe fn GetAllocatableCode(this: *mut Self, index: i32, rep: MachineRepresentation) -> i32 {
        match rep {
            machine_representation::kFloat32 => {
                RegisterConfiguration::GetAllocatableFloatCode(Self::config(this), index)
            }
            machine_representation::kFloat64 => {
                RegisterConfiguration::GetAllocatableDoubleCode(Self::config(this), index)
            }
            machine_representation::kSimd128 => {
                RegisterConfiguration::GetAllocatableSimd128Code(Self::config(this), index)
            }
            machine_representation::kSimd256 => {
                RegisterConfiguration::GetAllocatableSimd256Code(Self::config(this), index)
            }
            _ => RegisterConfiguration::GetAllocatableGeneralCode(Self::config(this), index),
        }
    }

    pub unsafe fn config(this: *mut Self) -> *const RegisterConfiguration {
        if !(*this).config_.to_bool() {
            let p_1 = rt::operator_new(size_of::<RegisterConfiguration>()) as *mut RegisterConfiguration;
            RegisterConfiguration::ctor(
                p_1,
                kFPAliasing,
                (*this).num_general_registers_,
                (*this).num_double_registers_,
                (*this).num_simd128_registers_,
                (*this).num_simd256_registers_,
                (*this).num_general_registers_,
                (*this).num_double_registers_,
                (*this).num_simd128_registers_,
                (*this).num_simd256_registers_,
                __Cr_array_b7f31::<i32, 16>::data(kAllocatableCodes.p()),
                __Cr_array_b7f31::<i32, 16>::data(kAllocatableCodes.p()),
                __Cr_array_b7f31::<i32, 16>::data(kAllocatableCodes.p()),
            );
            unique_ptr_RegisterConfiguration::reset_RegisterConfiguration_ptr(&raw mut (*this).config_, p_1);
        }
        (*this).config_.get()
    }

    pub unsafe fn sequence(this: *mut Self) -> *mut InstructionSequence {
        if (*this).sequence_.is_null() {
            (*this).sequence_ = Zone::New_InstructionSequence(
                WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                ),
                WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                    this as *const WithInternalIsolateMixin<TestWithIsolate>,
                ),
                WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                ),
                &raw mut (*this).instruction_blocks_,
            );
            InstructionSequence::SetRegisterConfigurationForTesting(Self::config(this));
        }
        (*this).sequence_
    }

    pub unsafe fn StartLoop(this: *mut Self, loop_blocks: i32) {
        rt::check!((*this).current_block_.is_null(), V8_Fatal, c"(current_block_) == nullptr");
        if !vector_LoopData::empty(&raw const (*this).loop_blocks_) {
            rt::check!(
                !(*vector_LoopData::back(&raw mut (*this).loop_blocks_)).loop_header_.IsValid(),
                V8_Fatal,
                c"!loop_blocks_.back().loop_header_.IsValid()"
            );
        }
        let loop_data =
            InstructionSequenceTest_LoopData { loop_header_: RpoNumber::Invalid(), expected_blocks_: loop_blocks };
        vector_LoopData::__Cr_push_back_T_7444b(&raw mut (*this).loop_blocks_, loop_data);
    }

    pub unsafe fn EndLoop(this: *mut Self) {
        rt::check!((*this).current_block_.is_null(), V8_Fatal, c"(current_block_) == nullptr");
        rt::check!(!vector_LoopData::empty(&raw const (*this).loop_blocks_), V8_Fatal, c"!loop_blocks_.empty()");
        let _cmp =
            base_CmpEQImpl_T_T_424_52daf(0, (*vector_LoopData::back(&raw mut (*this).loop_blocks_)).expected_blocks_);
        rt::check!(_cmp, V8_Fatal, c"0 == loop_blocks_.back().expected_blocks_");
        vector_LoopData::__Cr_pop_back_a6347(&raw mut (*this).loop_blocks_);
    }

    pub unsafe fn StartBlock(this: *mut Self, deferred: bool) {
        (*this).block_returns_ = false;
        Self::NewBlock(this, deferred);
    }

    pub unsafe fn EndBlock(
        this: *mut Self,
        mut completion: InstructionSequenceTest_BlockCompletion,
    ) -> *mut Instruction {
        let mut result: *mut Instruction = std::ptr::null_mut::<Instruction>();
        if (*this).block_returns_ {
            rt::check!(
                completion.type_ == Self::kBlockEnd || completion.type_ == Self::kFallThrough,
                V8_Fatal,
                c"completion.type_ == kBlockEnd || completion.type_ == kFallThrough"
            );
            completion.type_ = Self::kBlockEnd;
        }
        match completion.type_ {
            Self::kBlockEnd => {}
            Self::kFallThrough => {
                result = Self::EmitJump(this, completion.op_);
            }
            Self::kJump => {
                rt::check!(!(*this).block_returns_, V8_Fatal, c"!block_returns_");
                result = Self::EmitJump(this, completion.op_);
            }
            Self::kBranch => {
                rt::check!(!(*this).block_returns_, V8_Fatal, c"!block_returns_");
                result = Self::EmitBranch(this, completion.op_);
            }
            _ => {}
        }
        vector_BlockCompletion::__Cr_push_back_T_e0fab(&raw mut (*this).completions_, &raw const completion);
        rt::check!(!(*this).current_block_.is_null(), V8_Fatal, c"(current_block_) != nullptr");
        let end = ZoneVector::<*mut Instruction>::size(InstructionSequence::instructions(Self::sequence(this))) as i32;
        if InstructionBlock::code_start((*this).current_block_) == end {
            // Empty block.  Insert a nop.
            InstructionSequence::AddInstruction(
                Self::sequence(this),
                Instruction::New(
                    WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                    ),
                    kArchNop,
                ),
            );
        }
        InstructionSequence::EndBlock(Self::sequence(this), InstructionBlock::rpo_number((*this).current_block_));
        (*this).current_block_ = std::ptr::null_mut::<InstructionBlock>();
        result
    }

    pub unsafe fn Imm(this: *mut Self, imm: i32) -> InstructionSequenceTest_TestOperand {
        InstructionSequenceTest_TestOperand::new_TestOperandType_i32_MachineRepresentation(
            Self::kImmediate,
            imm,
            Self::kNoRep,
        )
    }

    pub unsafe fn Define(
        this: *mut Self,
        output_op: InstructionSequenceTest_TestOperand,
    ) -> InstructionSequenceTest_VReg {
        let vreg = Self::NewReg(this, output_op);
        let mut outputs: [InstructionOperand; 1] = [Self::ConvertOutputOp(this, vreg, output_op)];
        Self::Emit(
            this,
            kArchNop,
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

    pub unsafe fn Return_TestOperand(
        this: *mut Self,
        input_op_0: InstructionSequenceTest_TestOperand,
    ) -> *mut Instruction {
        (*this).block_returns_ = true;
        let mut inputs: [InstructionOperand; 1] = [Self::ConvertInputOp(this, input_op_0)];
        Self::Emit(
            this,
            kArchRet,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            1,
            &raw mut inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            false,
        )
    }

    pub unsafe fn Phi_VReg(
        this: *mut Self,
        incoming_vreg_0: InstructionSequenceTest_VReg,
        incoming_vreg_1: InstructionSequenceTest_VReg,
        incoming_vreg_2: InstructionSequenceTest_VReg,
        incoming_vreg_3: InstructionSequenceTest_VReg,
    ) -> *mut PhiInstruction {
        let mut inputs: [InstructionSequenceTest_VReg; 4] =
            [incoming_vreg_0, incoming_vreg_1, incoming_vreg_2, incoming_vreg_3];
        let mut input_count: usize = 0;
        while input_count < rt::len(&raw const inputs) {
            if (*(&raw mut inputs as *mut InstructionSequenceTest_VReg).add(input_count)).value_ == Self::kNoValue {
                break;
            }
            input_count = input_count.wrapping_add(1);
        }
        let _cmp = CmpLTImpl_i32_usize(0, input_count);
        rt::check!(_cmp, V8_Fatal, c"0 < input_count");
        let phi = Zone::New_PhiInstruction(
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            Self::NewReg(this, InstructionSequenceTest_TestOperand::new()).value_,
            input_count,
        );
        for i in 0..input_count {
            Self::SetInput(this, phi, i, *(&raw mut inputs as *mut InstructionSequenceTest_VReg).add(i));
        }
        InstructionBlock::AddPhi((*this).current_block_, phi);
        phi
    }

    pub unsafe fn Phi(
        this: *mut Self,
        incoming_vreg_0: InstructionSequenceTest_VReg,
        input_count: usize,
    ) -> *mut PhiInstruction {
        let phi = Zone::New_PhiInstruction(
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            Self::NewReg(this, InstructionSequenceTest_TestOperand::new()).value_,
            input_count,
        );
        Self::SetInput(this, phi, 0, incoming_vreg_0);
        InstructionBlock::AddPhi((*this).current_block_, phi);
        phi
    }

    pub unsafe fn SetInput(
        this: *mut Self,
        phi: *mut PhiInstruction,
        input: usize,
        vreg: InstructionSequenceTest_VReg,
    ) {
        let _cmp = CmpNEImpl_i32_i32(Self::kNoValue, vreg.value_);
        rt::check!(_cmp, V8_Fatal, c"kNoValue != vreg.value_");
        PhiInstruction::SetInput(phi, input, vreg.value_);
    }

    pub unsafe fn DefineConstant(this: *mut Self, imm: i32) -> InstructionSequenceTest_VReg {
        let vreg = Self::NewReg(this, InstructionSequenceTest_TestOperand::new());
        InstructionSequence::AddConstant(Self::sequence(this), vreg.value_, {
            rt::local!(v_1, Constant);
            Constant::ctor(v_1, imm);
            *v_1
        });
        let mut outputs: [InstructionOperand; 1] = [ConstantOperand::new(vreg.value_).base];
        Self::Emit(
            this,
            kArchNop,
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

    pub unsafe fn EmitNop(this: *mut Self) -> *mut Instruction {
        Self::Emit(
            this,
            kArchNop,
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

pub unsafe fn CountInputs(size: usize, inputs: *mut InstructionSequenceTest_TestOperand) -> usize {
    let mut i: usize = 0;
    while i < size {
        if (*inputs.add(i)).type_ == InstructionSequenceTest::kInvalid {
            break;
        }
        i = i.wrapping_add(1);
    }
    i
}

impl InstructionSequenceTest {
    pub unsafe fn EmitI(
        this: *mut Self,
        input_size: usize,
        inputs: *mut InstructionSequenceTest_TestOperand,
    ) -> *mut Instruction {
        let mapped_inputs = Self::ConvertInputs(this, input_size, inputs);
        Self::Emit(
            this,
            kArchNop,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            input_size,
            mapped_inputs,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            false,
        )
    }

    pub unsafe fn EmitI_TestOperand(
        this: *mut Self,
        input_op_0: InstructionSequenceTest_TestOperand,
        input_op_1: InstructionSequenceTest_TestOperand,
        input_op_2: InstructionSequenceTest_TestOperand,
        input_op_3: InstructionSequenceTest_TestOperand,
    ) -> *mut Instruction {
        let mut inputs: [InstructionSequenceTest_TestOperand; 4] = [input_op_0, input_op_1, input_op_2, input_op_3];
        Self::EmitI(
            this,
            CountInputs(rt::len(&raw const inputs), &raw mut inputs as *mut InstructionSequenceTest_TestOperand),
            &raw mut inputs as *mut InstructionSequenceTest_TestOperand,
        )
    }

    pub unsafe fn EmitOI(
        this: *mut Self,
        output_op: InstructionSequenceTest_TestOperand,
        input_size: usize,
        inputs: *mut InstructionSequenceTest_TestOperand,
    ) -> InstructionSequenceTest_VReg {
        let output_vreg = Self::NewReg(this, output_op);
        let mut outputs: [InstructionOperand; 1] = [Self::ConvertOutputOp(this, output_vreg, output_op)];
        let mapped_inputs = Self::ConvertInputs(this, input_size, inputs);
        Self::Emit(
            this,
            kArchNop,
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

    pub unsafe fn EmitOI_TestOperand(
        this: *mut Self,
        output_op: InstructionSequenceTest_TestOperand,
        input_op_0: InstructionSequenceTest_TestOperand,
        input_op_1: InstructionSequenceTest_TestOperand,
        input_op_2: InstructionSequenceTest_TestOperand,
        input_op_3: InstructionSequenceTest_TestOperand,
    ) -> InstructionSequenceTest_VReg {
        let mut inputs: [InstructionSequenceTest_TestOperand; 4] = [input_op_0, input_op_1, input_op_2, input_op_3];
        Self::EmitOI(
            this,
            output_op,
            CountInputs(rt::len(&raw const inputs), &raw mut inputs as *mut InstructionSequenceTest_TestOperand),
            &raw mut inputs as *mut InstructionSequenceTest_TestOperand,
        )
    }

    pub unsafe fn EmitOOI(
        this: *mut Self,
        output_op_0: InstructionSequenceTest_TestOperand,
        output_op_1: InstructionSequenceTest_TestOperand,
        input_size: usize,
        inputs: *mut InstructionSequenceTest_TestOperand,
    ) -> pair<InstructionSequenceTest_VReg, InstructionSequenceTest_VReg> {
        let output_vregs = __Cr_make_pair_T_T_525_9be21::<InstructionSequenceTest_VReg, InstructionSequenceTest_VReg>(
            Self::NewReg(this, output_op_0),
            Self::NewReg(this, output_op_1),
        );
        let mut outputs: [InstructionOperand; 2] = [
            Self::ConvertOutputOp(this, output_vregs.first, output_op_0),
            Self::ConvertOutputOp(this, output_vregs.second, output_op_1),
        ];
        let mapped_inputs = Self::ConvertInputs(this, input_size, inputs);
        Self::Emit(
            this,
            kArchNop,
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

    pub unsafe fn EmitOOI_TestOperand(
        this: *mut Self,
        output_op_0: InstructionSequenceTest_TestOperand,
        output_op_1: InstructionSequenceTest_TestOperand,
        input_op_0: InstructionSequenceTest_TestOperand,
        input_op_1: InstructionSequenceTest_TestOperand,
        input_op_2: InstructionSequenceTest_TestOperand,
        input_op_3: InstructionSequenceTest_TestOperand,
    ) -> pair<InstructionSequenceTest_VReg, InstructionSequenceTest_VReg> {
        let mut inputs: [InstructionSequenceTest_TestOperand; 4] = [input_op_0, input_op_1, input_op_2, input_op_3];
        Self::EmitOOI(
            this,
            output_op_0,
            output_op_1,
            CountInputs(rt::len(&raw const inputs), &raw mut inputs as *mut InstructionSequenceTest_TestOperand),
            &raw mut inputs as *mut InstructionSequenceTest_TestOperand,
        )
    }

    pub unsafe fn EmitCall(
        this: *mut Self,
        output_op: InstructionSequenceTest_TestOperand,
        input_size: usize,
        inputs: *mut InstructionSequenceTest_TestOperand,
    ) -> InstructionSequenceTest_VReg {
        let output_vreg = Self::NewReg(this, output_op);
        let mut outputs: [InstructionOperand; 1] = [Self::ConvertOutputOp(this, output_vreg, output_op)];
        rt::check!(
            UnallocatedOperand::cast_InstructionOperand_ref(&raw const outputs[0]).HasFixedPolicy(),
            V8_Fatal,
            c"UnallocatedOperand::cast(outputs[0]).HasFixedPolicy()"
        );
        let mapped_inputs = Self::ConvertInputs(this, input_size, inputs);
        Self::Emit(
            this,
            kArchCallCodeObject,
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

    pub unsafe fn EmitCall_TestOperand(
        this: *mut Self,
        output_op: InstructionSequenceTest_TestOperand,
        input_op_0: InstructionSequenceTest_TestOperand,
        input_op_1: InstructionSequenceTest_TestOperand,
        input_op_2: InstructionSequenceTest_TestOperand,
        input_op_3: InstructionSequenceTest_TestOperand,
    ) -> InstructionSequenceTest_VReg {
        let mut inputs: [InstructionSequenceTest_TestOperand; 4] = [input_op_0, input_op_1, input_op_2, input_op_3];
        Self::EmitCall(
            this,
            output_op,
            CountInputs(rt::len(&raw const inputs), &raw mut inputs as *mut InstructionSequenceTest_TestOperand),
            &raw mut inputs as *mut InstructionSequenceTest_TestOperand,
        )
    }

    pub unsafe fn EmitBranch(this: *mut Self, input_op: InstructionSequenceTest_TestOperand) -> *mut Instruction {
        let mut inputs: [InstructionOperand; 4] = [
            Self::ConvertInputOp(this, input_op),
            Self::ConvertInputOp(this, Self::Imm(this, 0)),
            Self::ConvertInputOp(this, Self::Imm(this, 0)),
            Self::ConvertInputOp(this, Self::Imm(this, 0)),
        ];
        let opcode = kArchJmp
            | FlagsModeField::base_encode_T_ab1f7::<{ base_kShift_c9e3a }>(kFlags_branch)
            | FlagsConditionField::base_encode_T_32665::<{ base_kShift_28f21 }>(kEqual);
        let instruction = Self::NewInstruction(
            this,
            opcode,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            4,
            &raw mut inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
        Self::AddInstruction(this, instruction)
    }

    pub unsafe fn EmitFallThrough(this: *mut Self) -> *mut Instruction {
        let instruction = Self::NewInstruction(
            this,
            kArchNop,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
        Self::AddInstruction(this, instruction)
    }

    pub unsafe fn EmitJump(this: *mut Self, input_op: InstructionSequenceTest_TestOperand) -> *mut Instruction {
        let mut inputs: [InstructionOperand; 1] = [Self::ConvertInputOp(this, input_op)];
        let instruction = Self::NewInstruction(
            this,
            kArchJmp,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            1,
            &raw mut inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
        Self::AddInstruction(this, instruction)
    }

    pub unsafe fn NewInstruction(
        this: *mut Self,
        code: u32,
        outputs_size: usize,
        outputs: *mut InstructionOperand,
        inputs_size: usize,
        inputs: *mut InstructionOperand,
        temps_size: usize,
        temps: *mut InstructionOperand,
    ) -> *mut Instruction {
        rt::check!(!(*this).current_block_.is_null(), V8_Fatal, c"current_block_");
        Instruction::New_usize(
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            code,
            outputs_size,
            outputs,
            inputs_size,
            inputs,
            temps_size,
            temps,
        )
    }

    pub unsafe fn Unallocated(
        this: *mut Self,
        op: InstructionSequenceTest_TestOperand,
        policy: UnallocatedOperand_ExtendedPolicy,
    ) -> InstructionOperand {
        UnallocatedOperand::new_ExtendedPolicy_i32(policy, op.vreg_.value_).base
    }

    pub unsafe fn Unallocated_Lifetime(
        this: *mut Self,
        op: InstructionSequenceTest_TestOperand,
        policy: UnallocatedOperand_ExtendedPolicy,
        lifetime: UnallocatedOperand_Lifetime,
    ) -> InstructionOperand {
        UnallocatedOperand::new_ExtendedPolicy_Lifetime_i32(policy, lifetime, op.vreg_.value_).base
    }

    pub unsafe fn Unallocated_i32(
        this: *mut Self,
        op: InstructionSequenceTest_TestOperand,
        policy: UnallocatedOperand_ExtendedPolicy,
        index: i32,
    ) -> InstructionOperand {
        UnallocatedOperand::new_ExtendedPolicy_i32_i32(policy, index, op.vreg_.value_).base
    }

    pub unsafe fn Unallocated_BasicPolicy(
        this: *mut Self,
        op: InstructionSequenceTest_TestOperand,
        policy: UnallocatedOperand_BasicPolicy,
        index: i32,
    ) -> InstructionOperand {
        UnallocatedOperand::new_BasicPolicy(policy, index, op.vreg_.value_).base
    }

    pub unsafe fn ConvertInputs(
        this: *mut Self,
        input_size: usize,
        inputs: *mut InstructionSequenceTest_TestOperand,
    ) -> *mut InstructionOperand {
        let mapped_inputs = Zone::AllocateArray::<InstructionOperand>(
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            input_size as i32 as usize,
        );
        for i in 0..input_size {
            *mapped_inputs.add(i) = Self::ConvertInputOp(this, *inputs.add(i));
        }
        mapped_inputs
    }

    pub unsafe fn ConvertInputOp(this: *mut Self, op: InstructionSequenceTest_TestOperand) -> InstructionOperand {
        if op.type_ == Self::kImmediate {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(op.vreg_.value_, Self::kNoValue);
            rt::check!(_cmp, V8_Fatal, c"op.vreg_.value_ == kNoValue");
            return ImmediateOperand::new(ImmediateOperand::INLINE_INT32, op.value_).base;
        }
        let _cmp = CmpNEImpl_i32_i32(op.vreg_.value_, Self::kNoValue);
        rt::check!(_cmp, V8_Fatal, c"op.vreg_.value_ != kNoValue");
        match op.type_ {
            Self::kNone => {
                return Self::Unallocated_Lifetime(
                    this,
                    op,
                    UnallocatedOperand::NONE,
                    UnallocatedOperand::USED_AT_START,
                );
            }
            Self::kUnique => return Self::Unallocated(this, op, UnallocatedOperand::NONE),
            Self::kUniqueRegister => return Self::Unallocated(this, op, UnallocatedOperand::MUST_HAVE_REGISTER),
            Self::kRegister => {
                return Self::Unallocated_Lifetime(
                    this,
                    op,
                    UnallocatedOperand::MUST_HAVE_REGISTER,
                    UnallocatedOperand::USED_AT_START,
                );
            }
            Self::kSlot => {
                return Self::Unallocated_Lifetime(
                    this,
                    op,
                    UnallocatedOperand::MUST_HAVE_SLOT,
                    UnallocatedOperand::USED_AT_START,
                );
            }
            Self::kDeoptArg => {
                return Self::Unallocated_Lifetime(
                    this,
                    op,
                    UnallocatedOperand::REGISTER_OR_SLOT,
                    UnallocatedOperand::USED_AT_END,
                );
            }
            Self::kFixedRegister => {
                let rep = Self::GetCanonicalRep(this, op);
                rt::check!(
                    0 <= op.value_ && op.value_ < Self::GetNumRegs(this, rep),
                    V8_Fatal,
                    c"0 <= op.value_ && op.value_ < GetNumRegs(rep)"
                );
                if ((**(this as *const *const InstructionSequenceTest_vtable)).DoesRegisterAllocation)(this) {
                    let extended_policy: UnallocatedOperand_ExtendedPolicy = if IsFloatingPoint(rep) {
                        UnallocatedOperand::FIXED_FP_REGISTER
                    } else {
                        UnallocatedOperand::FIXED_REGISTER
                    };
                    return Self::Unallocated_i32(this, op, extended_policy, op.value_);
                } else {
                    return AllocatedOperand::new(LocationOperand::REGISTER, rep, op.value_).base.base;
                }
            }
            Self::kFixedSlot => {
                if ((**(this as *const *const InstructionSequenceTest_vtable)).DoesRegisterAllocation)(this) {
                    return Self::Unallocated_BasicPolicy(this, op, UnallocatedOperand::FIXED_SLOT, op.value_);
                } else {
                    return AllocatedOperand::new(
                        LocationOperand::STACK_SLOT,
                        Self::GetCanonicalRep(this, op),
                        op.value_,
                    )
                    .base
                    .base;
                }
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ConvertOutputOp(
        this: *mut Self,
        vreg: InstructionSequenceTest_VReg,
        mut op: InstructionSequenceTest_TestOperand,
    ) -> InstructionOperand {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(op.vreg_.value_, Self::kNoValue);
        rt::check!(_cmp, V8_Fatal, c"op.vreg_.value_ == kNoValue");
        op.vreg_ = vreg;
        match op.type_ {
            Self::kSameAsInput => return Self::Unallocated(this, op, UnallocatedOperand::SAME_AS_INPUT),
            Self::kRegister => return Self::Unallocated(this, op, UnallocatedOperand::MUST_HAVE_REGISTER),
            Self::kFixedSlot => {
                if ((**(this as *const *const InstructionSequenceTest_vtable)).DoesRegisterAllocation)(this) {
                    return Self::Unallocated_BasicPolicy(this, op, UnallocatedOperand::FIXED_SLOT, op.value_);
                } else {
                    return AllocatedOperand::new(
                        LocationOperand::STACK_SLOT,
                        Self::GetCanonicalRep(this, op),
                        op.value_,
                    )
                    .base
                    .base;
                }
            }
            Self::kFixedRegister => {
                let rep = Self::GetCanonicalRep(this, op);
                rt::check!(
                    0 <= op.value_ && op.value_ < Self::GetNumRegs(this, rep),
                    V8_Fatal,
                    c"0 <= op.value_ && op.value_ < GetNumRegs(rep)"
                );
                if ((**(this as *const *const InstructionSequenceTest_vtable)).DoesRegisterAllocation)(this) {
                    let extended_policy: UnallocatedOperand_ExtendedPolicy = if IsFloatingPoint(rep) {
                        UnallocatedOperand::FIXED_FP_REGISTER
                    } else {
                        UnallocatedOperand::FIXED_REGISTER
                    };
                    return Self::Unallocated_i32(this, op, extended_policy, op.value_);
                } else {
                    return AllocatedOperand::new(LocationOperand::REGISTER, rep, op.value_).base.base;
                }
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn NewBlock(this: *mut Self, deferred: bool) -> *mut InstructionBlock {
        rt::check!((*this).current_block_.is_null(), V8_Fatal, c"(current_block_) == nullptr");
        let rpo = RpoNumber::FromInt(
            ZoneVector::<*mut InstructionBlock>::size(&raw const (*this).instruction_blocks_) as i32
        );
        let mut loop_header = RpoNumber::Invalid();
        let mut loop_end = RpoNumber::Invalid();
        if !vector_LoopData::empty(&raw const (*this).loop_blocks_) {
            let loop_data = vector_LoopData::back(&raw mut (*this).loop_blocks_);
            // This is a loop header.
            if !(*loop_data).loop_header_.IsValid() {
                loop_end = RpoNumber::FromInt(rpo.ToInt().wrapping_add((*loop_data).expected_blocks_));
                (*loop_data).expected_blocks_ = (*loop_data).expected_blocks_.wrapping_sub(1);
                (*loop_data).loop_header_ = rpo;
            } else {
                // This is a loop body.
                let _cmp = CmpNEImpl_i32_i32(0, (*loop_data).expected_blocks_);
                rt::check!(_cmp, V8_Fatal, c"0 != loop_data.expected_blocks_");
                // TODO(dcarney): handle nested loops.
                (*loop_data).expected_blocks_ = (*loop_data).expected_blocks_.wrapping_sub(1);
                loop_header = (*loop_data).loop_header_;
            }
        }
        // Construct instruction block.
        let instruction_block = Zone::New_InstructionBlock(
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            rpo,
            loop_header,
            loop_end,
            RpoNumber::Invalid(),
            deferred,
            false,
        );
        ZoneVector::<*mut InstructionBlock>::internal_push_back_T_8c5cf(
            &raw mut (*this).instruction_blocks_,
            &raw const instruction_block,
        );
        (*this).current_block_ = instruction_block;
        InstructionSequence::StartBlock(Self::sequence(this), rpo);
        instruction_block
    }

    /// Called after all instructions have been inserted.
    pub unsafe fn WireBlocks(this: *mut Self) {
        rt::check!(Self::current_block(this).is_null(), V8_Fatal, c"!current_block()");
        rt::check!(
            ZoneVector::<*mut InstructionBlock>::size(&raw const (*this).instruction_blocks_)
                == vector_BlockCompletion::size(&raw const (*this).completions_),
            V8_Fatal,
            c"instruction_blocks_.size() == completions_.size()"
        );
        rt::check!(vector_LoopData::empty(&raw const (*this).loop_blocks_), V8_Fatal, c"loop_blocks_.empty()");
        // Wire in end block to look like a scheduler produced cfg.
        let end_block = Self::NewBlock(this, false);
        Self::Emit(
            this,
            kArchNop,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            false,
        );
        (*this).current_block_ = std::ptr::null_mut::<InstructionBlock>();
        InstructionSequence::EndBlock(Self::sequence(this), InstructionBlock::rpo_number(end_block));
        let mut offset: usize = 0;
        for completion in rt::each(
            vector_BlockCompletion::begin(&raw mut (*this).completions_).__i_,
            vector_BlockCompletion::end(&raw mut (*this).completions_).__i_,
        ) {
            match (*completion).type_ {
                Self::kBlockEnd => {
                    let block =
                        *ZoneVector::<*mut InstructionBlock>::op_index(&raw mut (*this).instruction_blocks_, offset);
                    ZoneVector::<RpoNumber>::internal_push_back_T_ed28d(
                        InstructionBlock::successors(block),
                        &mut InstructionBlock::rpo_number(end_block),
                    );
                    ZoneVector::<RpoNumber>::internal_push_back_T_ed28d(
                        InstructionBlock::predecessors(end_block),
                        &mut InstructionBlock::rpo_number(block),
                    );
                }
                // Fallthrough.
                Self::kFallThrough | Self::kJump => {
                    Self::WireBlock(this, offset, (*completion).offset_0_);
                }
                Self::kBranch => {
                    Self::WireBlock(this, offset, (*completion).offset_0_);
                    Self::WireBlock(this, offset, (*completion).offset_1_);
                }
                _ => {}
            }
            offset = offset.wrapping_add(1);
        }
        Self::CalculateDominators(this);
    }

    pub unsafe fn WireBlock(this: *mut Self, block_offset: usize, jump_offset: i32) {
        let target_block_offset = block_offset.wrapping_add(jump_offset as usize);
        rt::check!(
            block_offset < ZoneVector::<*mut InstructionBlock>::size(&raw const (*this).instruction_blocks_),
            V8_Fatal,
            c"block_offset < instruction_blocks_.size()"
        );
        rt::check!(
            target_block_offset < ZoneVector::<*mut InstructionBlock>::size(&raw const (*this).instruction_blocks_),
            V8_Fatal,
            c"target_block_offset < instruction_blocks_.size()"
        );
        let block = *ZoneVector::<*mut InstructionBlock>::op_index(&raw mut (*this).instruction_blocks_, block_offset);
        let target =
            *ZoneVector::<*mut InstructionBlock>::op_index(&raw mut (*this).instruction_blocks_, target_block_offset);
        ZoneVector::<RpoNumber>::internal_push_back_T_ed28d(
            InstructionBlock::successors(block),
            &mut InstructionBlock::rpo_number(target),
        );
        ZoneVector::<RpoNumber>::internal_push_back_T_ed28d(
            InstructionBlock::predecessors(target),
            &mut InstructionBlock::rpo_number(block),
        );
    }

    pub unsafe fn CalculateDominators(this: *mut Self) {
        let _cmp =
            CmpGTImpl_usize_i32(ZoneVector::<*mut InstructionBlock>::size(&raw const (*this).instruction_blocks_), 0);
        rt::check!(_cmp, V8_Fatal, c"instruction_blocks_.size() > 0");
        let mut dominator_depth = ZoneVector::<i32>::new_usize_T_Zone_ptr(
            ZoneVector::<*mut InstructionBlock>::size(&raw const (*this).instruction_blocks_),
            -1,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _cmp = CmpEQImpl_RpoNumber_ref_RpoNumber_ref(
            InstructionBlock::rpo_number(*ZoneVector::<*mut InstructionBlock>::op_index(
                &raw mut (*this).instruction_blocks_,
                0,
            )),
            RpoNumber::FromInt(0),
        );
        rt::check!(_cmp, V8_Fatal, c"instruction_blocks_[0]->rpo_number() == RpoNumber::FromInt(0)");
        *ZoneVector::<i32>::op_index(&raw mut dominator_depth, 0) = 0;
        InstructionBlock::set_dominator(
            *ZoneVector::<*mut InstructionBlock>::op_index(&raw mut (*this).instruction_blocks_, 0),
            RpoNumber::FromInt(0),
        );
        let mut i: usize = 1;
        while i < ZoneVector::<*mut InstructionBlock>::size(&raw const (*this).instruction_blocks_) {
            let block = *ZoneVector::<*mut InstructionBlock>::op_index(&raw mut (*this).instruction_blocks_, i);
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
                    if *ZoneVector::<i32>::op_index(&raw mut dominator_depth, (*pred).ToInt() as usize) < 0 {
                        break 'next;
                    }
                    let mut other = *pred;
                    while dominator.op_ne(other) {
                        if *ZoneVector::<i32>::op_index(&raw mut dominator_depth, dominator.ToInt() as usize)
                            < *ZoneVector::<i32>::op_index(&raw mut dominator_depth, other.ToInt() as usize)
                        {
                            other = InstructionBlock::dominator(*ZoneVector::<*mut InstructionBlock>::op_index(
                                &raw mut (*this).instruction_blocks_,
                                other.ToInt() as usize,
                            ));
                        } else {
                            dominator = InstructionBlock::dominator(*ZoneVector::<*mut InstructionBlock>::op_index(
                                &raw mut (*this).instruction_blocks_,
                                dominator.ToInt() as usize,
                            ));
                        }
                    }
                }
                pred = pred.add(1);
            }
            InstructionBlock::set_dominator(block, dominator);
            *ZoneVector::<i32>::op_index(&raw mut dominator_depth, i) =
                (*ZoneVector::<i32>::op_index(&raw mut dominator_depth, dominator.ToInt() as usize)).wrapping_add(1);
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn Emit(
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
            Self::NewInstruction(this, code, outputs_size, outputs, inputs_size, inputs, temps_size, temps);
        if is_call {
            Instruction::MarkAsCall(instruction);
        }
        Self::AddInstruction(this, instruction)
    }

    pub unsafe fn AddInstruction(this: *mut Self, instruction: *mut Instruction) -> *mut Instruction {
        InstructionSequence::AddInstruction(Self::sequence(this), instruction);
        instruction
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSequenceTest {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
    pub config_: unique_ptr_RegisterConfiguration,
    pub sequence_: *mut InstructionSequence,
    pub num_general_registers_: i32,
    pub num_double_registers_: i32,
    pub num_simd128_registers_: i32,
    pub num_simd256_registers_: i32,
    /// Block building state.
    pub instruction_blocks_: ZoneVector<*mut InstructionBlock>,
    pub instructions_: map_i32_const_Instruction_ptr,
    pub completions_: vector_BlockCompletion,
    pub loop_blocks_: vector_LoopData,
    pub current_block_: *mut InstructionBlock,
    pub block_returns_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSequenceTest_vtable {
    pub destroy: unsafe fn(*mut InstructionSequenceTest),
    pub delete: unsafe fn(*mut InstructionSequenceTest),
    pub SetUp: unsafe fn(*mut InstructionSequenceTest),
    pub TearDown: unsafe fn(*mut InstructionSequenceTest),
    pub TestBody: unsafe fn(*mut InstructionSequenceTest),
    pub Setup: unsafe fn(*mut InstructionSequenceTest) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const InstructionSequenceTest) -> bool,
}

pub static InstructionSequenceTest_VTABLE: rt::Const<(rt::VTable<InstructionSequenceTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InstructionSequenceTest_vtable {
            destroy: InstructionSequenceTest::dtor,
            delete: |p0| unsafe {
                InstructionSequenceTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            DoesRegisterAllocation: InstructionSequenceTest::DoesRegisterAllocation,
        },
    },));

impl InstructionSequenceTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const InstructionSequenceTest_VTABLE.0.0.slots as *const rt::Table;
        vector_LoopData::__Cr_dtor_6810b(&raw mut (*this).loop_blocks_);
        vector_BlockCompletion::__Cr_dtor_6810b(&raw mut (*this).completions_);
        map_i32_const_Instruction_ptr::__Cr_dtor_d75ed(&raw mut (*this).instructions_);
        unique_ptr_RegisterConfiguration::__Cr_dtor_36b1e(&raw mut (*this).config_);
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }

    pub const kNoValue: i32 = kMinInt;

    pub const kNoRep: MachineRepresentation = machine_representation::kNone;

    pub const kFloat32: MachineRepresentation = machine_representation::kFloat32;

    pub const kFloat64: MachineRepresentation = machine_representation::kFloat64;

    pub const kSimd128: MachineRepresentation = machine_representation::kSimd128;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSequenceTest_VReg {
    pub value_: i32,
    pub rep_: MachineRepresentation,
}

impl InstructionSequenceTest_VReg {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { value_: InstructionSequenceTest::kNoValue, rep_: InstructionSequenceTest::kNoRep }
    }

    /// NOLINT
    #[inline]
    pub unsafe fn new_PhiInstruction_ptr(phi: *mut PhiInstruction) -> Self {
        Self { value_: PhiInstruction::virtual_register(phi), rep_: InstructionSequenceTest::kNoRep }
    }

    #[inline]
    pub unsafe fn new_i32(value: i32, rep: MachineRepresentation) -> Self { Self { value_: value, rep_: rep } }
}

pub type InstructionSequenceTest_TestOperandType = u32;
impl InstructionSequenceTest {
    pub const kInvalid: InstructionSequenceTest_TestOperandType = 0;
    pub const kSameAsInput: InstructionSequenceTest_TestOperandType = 1;
    pub const kRegister: InstructionSequenceTest_TestOperandType = 2;
    pub const kFixedRegister: InstructionSequenceTest_TestOperandType = 3;
    pub const kSlot: InstructionSequenceTest_TestOperandType = 4;
    pub const kFixedSlot: InstructionSequenceTest_TestOperandType = 5;
    pub const kImmediate: InstructionSequenceTest_TestOperandType = 6;
    pub const kNone: InstructionSequenceTest_TestOperandType = 7;
    pub const kConstant: InstructionSequenceTest_TestOperandType = 8;
    pub const kUnique: InstructionSequenceTest_TestOperandType = 9;
    pub const kUniqueRegister: InstructionSequenceTest_TestOperandType = 10;
    pub const kDeoptArg: InstructionSequenceTest_TestOperandType = 11;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSequenceTest_TestOperand {
    pub type_: InstructionSequenceTest_TestOperandType,
    pub vreg_: InstructionSequenceTest_VReg,
    pub value_: i32,
    pub rep_: MachineRepresentation,
}

impl InstructionSequenceTest_TestOperand {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            type_: InstructionSequenceTest::kInvalid,
            vreg_: InstructionSequenceTest_VReg::new(),
            value_: InstructionSequenceTest::kNoValue,
            rep_: InstructionSequenceTest::kNoRep,
        }
    }

    #[inline]
    pub unsafe fn new_TestOperandType(type_: InstructionSequenceTest_TestOperandType) -> Self {
        Self {
            type_,
            vreg_: InstructionSequenceTest_VReg::new(),
            value_: InstructionSequenceTest::kNoValue,
            rep_: InstructionSequenceTest::kNoRep,
        }
    }

    /// For tests that do register allocation.
    #[inline]
    pub unsafe fn new_TestOperandType_VReg_i32(
        type_: InstructionSequenceTest_TestOperandType,
        vreg: InstructionSequenceTest_VReg,
        value: i32,
    ) -> Self {
        Self { type_, vreg_: vreg, value_: value, rep_: vreg.rep_ }
    }

    /// For immediates, constants, and tests that don't do register allocation.
    #[inline]
    pub unsafe fn new_TestOperandType_i32_MachineRepresentation(
        type_: InstructionSequenceTest_TestOperandType,
        value: i32,
        rep: MachineRepresentation,
    ) -> Self {
        Self { type_, vreg_: InstructionSequenceTest_VReg::new(), value_: value, rep_: rep }
    }
}

impl InstructionSequenceTest {
    #[inline]
    pub unsafe fn Same() -> InstructionSequenceTest_TestOperand {
        InstructionSequenceTest_TestOperand::new_TestOperandType(Self::kSameAsInput)
    }

    #[inline]
    pub unsafe fn Reg(vreg: InstructionSequenceTest_VReg, index: i32) -> InstructionSequenceTest_TestOperand {
        let type_: InstructionSequenceTest_TestOperandType =
            if index == Self::kNoValue { Self::kRegister } else { Self::kFixedRegister };
        InstructionSequenceTest_TestOperand::new_TestOperandType_VReg_i32(type_, vreg, index)
    }

    #[inline]
    pub unsafe fn Reg_i32(index: i32, rep: MachineRepresentation) -> InstructionSequenceTest_TestOperand {
        Self::Reg(InstructionSequenceTest_VReg::new_i32(Self::kNoValue, rep), index)
    }

    #[inline]
    pub unsafe fn FPReg(index: i32, rep: MachineRepresentation) -> InstructionSequenceTest_TestOperand {
        Self::Reg_i32(index, rep)
    }

    #[inline]
    pub unsafe fn Slot(vreg: InstructionSequenceTest_VReg, index: i32) -> InstructionSequenceTest_TestOperand {
        let type_: InstructionSequenceTest_TestOperandType =
            if index == Self::kNoValue { Self::kSlot } else { Self::kFixedSlot };
        InstructionSequenceTest_TestOperand::new_TestOperandType_VReg_i32(type_, vreg, index)
    }

    #[inline]
    pub unsafe fn Slot_i32(index: i32, rep: MachineRepresentation) -> InstructionSequenceTest_TestOperand {
        Self::Slot(InstructionSequenceTest_VReg::new_i32(Self::kNoValue, rep), index)
    }

    #[inline]
    pub unsafe fn Const(index: i32) -> InstructionSequenceTest_TestOperand {
        let _cmp = CmpNEImpl_i32_i32(Self::kNoValue, index);
        rt::check!(_cmp, V8_Fatal, c"kNoValue != index");
        InstructionSequenceTest_TestOperand::new_TestOperandType_i32_MachineRepresentation(
            Self::kConstant,
            index,
            Self::kNoRep,
        )
    }

    #[inline]
    pub unsafe fn Use(vreg: InstructionSequenceTest_VReg) -> InstructionSequenceTest_TestOperand {
        InstructionSequenceTest_TestOperand::new_TestOperandType_VReg_i32(Self::kNone, vreg, Self::kNoValue)
    }

    #[inline]
    pub unsafe fn Unique(vreg: InstructionSequenceTest_VReg) -> InstructionSequenceTest_TestOperand {
        InstructionSequenceTest_TestOperand::new_TestOperandType_VReg_i32(Self::kUnique, vreg, Self::kNoValue)
    }

    #[inline]
    pub unsafe fn UniqueReg(vreg: InstructionSequenceTest_VReg) -> InstructionSequenceTest_TestOperand {
        InstructionSequenceTest_TestOperand::new_TestOperandType_VReg_i32(Self::kUniqueRegister, vreg, Self::kNoValue)
    }
}

pub type InstructionSequenceTest_BlockCompletionType = u32;
impl InstructionSequenceTest {
    pub const kBlockEnd: InstructionSequenceTest_BlockCompletionType = 0;
    pub const kFallThrough: InstructionSequenceTest_BlockCompletionType = 1;
    pub const kBranch: InstructionSequenceTest_BlockCompletionType = 2;
    pub const kJump: InstructionSequenceTest_BlockCompletionType = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSequenceTest_BlockCompletion {
    pub type_: InstructionSequenceTest_BlockCompletionType,
    pub op_: InstructionSequenceTest_TestOperand,
    pub offset_0_: i32,
    pub offset_1_: i32,
}

impl InstructionSequenceTest {
    #[inline]
    pub unsafe fn FallThrough() -> InstructionSequenceTest_BlockCompletion {
        let completion = InstructionSequenceTest_BlockCompletion {
            type_: Self::kFallThrough,
            op_: InstructionSequenceTest_TestOperand::new_TestOperandType_i32_MachineRepresentation(
                Self::kImmediate,
                0,
                Self::kNoRep,
            ),
            offset_0_: 1,
            offset_1_: Self::kNoValue,
        };
        completion
    }

    #[inline]
    pub unsafe fn Jump(
        offset: i32,
        operand: InstructionSequenceTest_TestOperand,
    ) -> InstructionSequenceTest_BlockCompletion {
        let completion = InstructionSequenceTest_BlockCompletion {
            type_: Self::kJump,
            op_: operand,
            offset_0_: offset,
            offset_1_: Self::kNoValue,
        };
        completion
    }

    #[inline]
    pub unsafe fn Branch(
        op: InstructionSequenceTest_TestOperand,
        left_offset: i32,
        right_offset: i32,
    ) -> InstructionSequenceTest_BlockCompletion {
        let completion = InstructionSequenceTest_BlockCompletion {
            type_: Self::kBranch,
            op_: op,
            offset_0_: left_offset,
            offset_1_: right_offset,
        };
        completion
    }

    #[inline]
    pub unsafe fn Last() -> InstructionSequenceTest_BlockCompletion {
        let completion = InstructionSequenceTest_BlockCompletion {
            type_: Self::kBlockEnd,
            op_: InstructionSequenceTest_TestOperand::new(),
            offset_0_: Self::kNoValue,
            offset_1_: Self::kNoValue,
        };
        completion
    }

    #[inline]
    pub unsafe fn Parameter(
        this: *mut Self,
        output_op: InstructionSequenceTest_TestOperand,
    ) -> InstructionSequenceTest_VReg {
        Self::Define(this, output_op)
    }

    #[inline]
    pub unsafe fn FPParameter(this: *mut Self, rep: MachineRepresentation) -> InstructionSequenceTest_VReg {
        Self::Parameter(this, Self::FPReg(Self::kNoValue, rep))
    }

    #[inline]
    pub unsafe fn GetCanonicalRep(this: *mut Self, op: InstructionSequenceTest_TestOperand) -> MachineRepresentation {
        if IsFloatingPoint(op.rep_) {
            op.rep_
        } else {
            Self::sequence(this);
            InstructionSequence::DefaultRepresentation()
        }
    }

    #[inline]
    pub unsafe fn Return(this: *mut Self, vreg: InstructionSequenceTest_VReg) -> *mut Instruction {
        Self::Return_TestOperand(this, Self::Reg(vreg, 0))
    }

    #[inline]
    pub unsafe fn current_block(this: *const Self) -> *mut InstructionBlock { (*this).current_block_ }

    #[inline]
    pub unsafe fn DoesRegisterAllocation(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn NewReg(this: *mut Self, op: InstructionSequenceTest_TestOperand) -> InstructionSequenceTest_VReg {
        let vreg = InstructionSequence::NextVirtualRegister(Self::sequence(this));
        if IsFloatingPoint(op.rep_) {
            InstructionSequence::MarkAsRepresentation(Self::sequence(this), op.rep_, vreg);
        }
        InstructionSequenceTest_VReg::new_i32(vreg, op.rep_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSequenceTest_LoopData {
    pub loop_header_: RpoNumber,
    pub expected_blocks_: i32,
}

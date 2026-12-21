// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc, test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.h

use std::marker::PhantomData;
use std::ptr;
use crate::lib::map;
use crate::lib::deque::deque;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{MapConstIteratorConstant, MapConstant, MapI32U32, eq_tree_const_iterator, ne};
use crate::lib::memory::{
    UniquePtrTurboshaftInstructionSelectorTestDoubleParameterTest,
    UniquePtrTurboshaftInstructionSelectorTestReferenceParameterTest,
    UniquePtrTurboshaftInstructionSelectorTestReturnFloat32ConstantTest,
    UniquePtrTurboshaftInstructionSelectorTestReturnParameterTest,
    UniquePtrTurboshaftInstructionSelectorTestReturnZeroTest,
    UniquePtrTurboshaftInstructionSelectorTestTruncateFloat64ToWord32WithParameterTest, allocator, default_delete,
    make_unique, unique_ptr,
};
use crate::lib::ostream::{ostream, shl};
use crate::lib::set::SetI32AllocatorI32;
use crate::lib::string::string;
use crate::lib::tree::{TreeNodeConstant, __tree_node_2, ne_tree_const_iterator};
use crate::lib::utility::make_pair;
use crate::src::base::enum_set::CpuFeatureSet;
use crate::src::base::flags::Flags;
use crate::src::base::logging::check;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::vector_of;
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::cpu_features::CpuFeature;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, element_size_in_bytes};
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::signature::{LocationSignature, MachineSignature, SignatureBuilder};
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::{
    BranchHint, INVALID_WASM_SIGNATURE_HASH, NO_SOURCE_POSITION, SYSTEM_POINTER_SIZE, kDontAdaptArgumentsSentinel,
};
use crate::src::compiler::backend::instruction::{
    Constant, ConstantOperand, FrameStateDescriptor, ImmediateOperand, ImmediateType, Instruction, InstructionBlock,
    InstructionOperand, InstructionOperandKind, InstructionSequence, UnallocatedOperand, print_instruction_sequence,
};
use crate::src::compiler::backend::instruction_codes::ArchOpcode;
use crate::src::compiler::backend::instruction_selector::{
    EnableRootsRelativeAddressing, EnableScheduling, EnableSwitchJumpTable, EnableTraceTurboJson,
    EnsureDeterministicNan, InstructionSelector, SourcePositionMode,
};
use crate::src::compiler::frame_states::{FrameStateFunctionInfo, FrameStateType};
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, CallDescriptorKind, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
};
use crate::src::compiler::turboshaft::graph::{Graph, GraphOrigin, print_graph};
use crate::src::compiler::turboshaft::index::{
    ConstOrV, OpIndex, OptionalOpIndex, Simd128, V, Word32, Word64, WordWithBits,
};
use crate::src::compiler::turboshaft::instruction_selection_phase::{TurboshaftSpecialRPONumberer, propagate_deferred};
use crate::src::compiler::turboshaft::operations::{
    LoadOpKind, MakeTupleOp, OperationT, Simd128BinopOpKind, Simd128ShiftOpKind, Simd128SplatOpKind, Simd128UnaryOpKind,
};
use crate::src::compiler::turboshaft::phase::{PipelineData, TurboshaftPipelineKind};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::Handle_2;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::sandbox::code_entrypoint_tag::CODE_ENTRYPOINT_TAG_FOR_TESTING;
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{InstructionBlocks, ZoneVector};
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
use crate::test_::unittests::copies::lib::memory::make_unique_pipeline_data;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_instruction_operand_kind;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_turboshaft_instruction_selector_test;
use crate::test_::unittests::test_utils::{TestWithNativeContext, TestWithNativeContextAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, UnitTest, WithParamInterface,
    WithParamInterfaceVtable, assert_eq, cmp_helper_floating_point_eq, expect_eq, expect_eq_2, expect_false,
    expect_false_2, expect_lt, expect_ne_5, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::values_with_11_args;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl, always_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, TestMetaFactory, TestParamInfo, default_param_name_2,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TSBinop {
    I8x16Eq,
    I8x16Ne,
    I8x16GtS,
    I8x16GtU,
    I8x16GeS,
    I8x16GeU,
    I16x8Eq,
    I16x8Ne,
    I16x8GtS,
    I16x8GtU,
    I16x8GeS,
    I16x8GeU,
    I32x4Eq,
    I32x4Ne,
    I32x4GtS,
    I32x4GtU,
    I32x4GeS,
    I32x4GeU,
    F32x4Eq,
    F32x4Ne,
    F32x4Lt,
    F32x4Le,
    F64x2Eq,
    F64x2Ne,
    F64x2Lt,
    F64x2Le,
    S128And,
    S128AndNot,
    S128Or,
    S128Xor,
    I8x16SConvertI16x8,
    I8x16UConvertI16x8,
    I8x16Add,
    I8x16AddSatS,
    I8x16AddSatU,
    I8x16Sub,
    I8x16SubSatS,
    I8x16SubSatU,
    I8x16MinS,
    I8x16MinU,
    I8x16MaxS,
    I8x16MaxU,
    I8x16RoundingAverageU,
    I16x8Q15MulRSatS,
    I16x8SConvertI32x4,
    I16x8UConvertI32x4,
    I16x8Add,
    I16x8AddSatS,
    I16x8AddSatU,
    I16x8Sub,
    I16x8SubSatS,
    I16x8SubSatU,
    I16x8Mul,
    I16x8MinS,
    I16x8MinU,
    I16x8MaxS,
    I16x8MaxU,
    I16x8RoundingAverageU,
    I32x4Add,
    I32x4Sub,
    I32x4Mul,
    I32x4MinS,
    I32x4MinU,
    I32x4MaxS,
    I32x4MaxU,
    I32x4DotI16x8S,
    I64x2Add,
    I64x2Sub,
    I64x2Mul,
    I64x2Eq,
    I64x2Ne,
    I64x2GtS,
    I64x2GeS,
    F32x4Add,
    F32x4Sub,
    F32x4Mul,
    F32x4Div,
    F32x4Min,
    F32x4Max,
    F32x4Pmin,
    F32x4Pmax,
    F64x2Add,
    F64x2Sub,
    F64x2Mul,
    F64x2Div,
    F64x2Min,
    F64x2Max,
    F64x2Pmin,
    F64x2Pmax,
    F32x4RelaxedMin,
    F32x4RelaxedMax,
    F64x2RelaxedMin,
    F64x2RelaxedMax,
    I16x8RelaxedQ15MulRS,
    I16x8DotI8x16I7x16S,
    I16x8ExtMulLowI8x16S,
    I16x8ExtMulHighI8x16S,
    I16x8ExtMulLowI8x16U,
    I16x8ExtMulHighI8x16U,
    I32x4ExtMulLowI16x8S,
    I32x4ExtMulHighI16x8S,
    I32x4ExtMulLowI16x8U,
    I32x4ExtMulHighI16x8U,
    I64x2ExtMulLowI32x4S,
    I64x2ExtMulHighI32x4S,
    I64x2ExtMulLowI32x4U,
    I64x2ExtMulHighI32x4U,
    I8x16Swizzle,
    I8x16RelaxedSwizzle,
    F16x8Add,
    F16x8Sub,
    F16x8Mul,
    F16x8Div,
    F16x8Min,
    F16x8Max,
    F16x8Pmin,
    F16x8Pmax,
    F16x8Eq,
    F16x8Ne,
    F16x8Lt,
    F16x8Le,
    I32x4AddPairwise,
    I32x4DotI8x16S,
    I8x16Shl,
    I8x16ShrS,
    I8x16ShrU,
    I16x8Shl,
    I16x8ShrS,
    I16x8ShrU,
    I32x4Shl,
    I32x4ShrS,
    I32x4ShrU,
    I64x2Shl,
    I64x2ShrS,
    I64x2ShrU,
    Word32BitwiseAnd,
    Word64BitwiseAnd,
    Word32BitwiseOr,
    Word64BitwiseOr,
    Word32BitwiseXor,
    Word64BitwiseXor,
    Word32Add,
    Word64Add,
    Word32Sub,
    Word64Sub,
    Word32Mul,
    Word64Mul,
    Int32MulOverflownBits,
    Int64MulOverflownBits,
    Int32Div,
    Int64Div,
    Int32Mod,
    Int64Mod,
    Uint32MulOverflownBits,
    Uint64MulOverflownBits,
    Uint32Div,
    Uint64Div,
    Uint32Mod,
    Uint64Mod,
    Word32ShiftLeft,
    Word64ShiftLeft,
    Word32ShiftRightLogical,
    Word64ShiftRightLogical,
    Word32ShiftRightArithmetic,
    Word64ShiftRightArithmetic,
    Word32RotateRight,
    Word64RotateRight,
    Int32AddCheckOverflow,
    Int64AddCheckOverflow,
    Int32SubCheckOverflow,
    Int64SubCheckOverflow,
    Int32MulCheckOverflow,
    Int64MulCheckOverflow,
    Word32Equal,
    Word64Equal,
    Word32NotEqual,
    Word64NotEqual,
    Int32LessThan,
    Int32LessThanOrEqual,
    Uint32LessThan,
    Uint32LessThanOrEqual,
    Int32GreaterThanOrEqual,
    Int32GreaterThan,
    Uint32GreaterThanOrEqual,
    Uint32GreaterThan,
    Int64LessThan,
    Int64LessThanOrEqual,
    Uint64LessThan,
    Uint64LessThanOrEqual,
    Int64GreaterThanOrEqual,
    Int64GreaterThan,
    Uint64GreaterThanOrEqual,
    Uint64GreaterThan,
    Float64Add,
    Float32Add,
    Float64Sub,
    Float32Sub,
    Float64Mul,
    Float32Mul,
    Float64Div,
    Float32Div,
    Float64Equal,
    Float64LessThan,
    Float64LessThanOrEqual,
    Float32Equal,
    Float32LessThan,
    Float32LessThanOrEqual,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTest {
    pub base: TestWithNativeContextAndZone,
    pub zone_stats: ZoneStats,
    pub rng: RandomNumberGenerator,
    pub isolate: Ptr<Isolate>,
    pub pipeline_data: unique_ptr<PipelineData, default_delete<PipelineData>>,
}

rt::derives!(TurboshaftInstructionSelectorTest, base: TestWithNativeContextAndZone);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StreamBuilderMode {
    AllInstructions,
    TargetInstructions,
    AllExceptNopInstructions,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamBuilder {
    pub base: AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
    pub test: Ptr<TurboshaftInstructionSelectorTest>,
    pub call_descriptor: Ptr<CallDescriptor>,
}

rt::derives!(StreamBuilder, base: AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer);

impl StreamBuilder {
    #[inline]
    pub unsafe fn construct(&self, test: Ptr<TurboshaftInstructionSelectorTest>, call_descriptor: Ptr<CallDescriptor>) {
        AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::construct(
            self,
            test.data(),
            test.graph(),
            test.graph(),
            test.zone(),
        );
        self.m().test = test;
        self.m().call_descriptor = call_descriptor;
        self.init();
    }

    #[inline]
    pub unsafe fn construct_with_return_type(
        &self,
        test: Ptr<TurboshaftInstructionSelectorTest>,
        return_type: MachineType,
    ) {
        AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::construct(
            self,
            test.data(),
            test.graph(),
            test.graph(),
            test.zone(),
        );
        self.m().test = test;
        self.m().call_descriptor = self.make_call_descriptor(test.zone(), return_type);
        self.init();
    }

    #[inline]
    pub unsafe fn construct_with_return_type_and_parameter0_type(
        &self,
        test: Ptr<TurboshaftInstructionSelectorTest>,
        return_type: MachineType,
        parameter0_type: MachineType,
    ) {
        AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::construct(
            self,
            test.data(),
            test.graph(),
            test.graph(),
            test.zone(),
        );
        self.m().test = test;
        self.m().call_descriptor =
            self.make_call_descriptor_with_parameter_type(test.zone(), return_type, parameter0_type);
        self.init();
    }

    #[inline]
    pub unsafe fn construct_with_return_type_and_parameter0_type_and_parameter1_type(
        &self,
        test: Ptr<TurboshaftInstructionSelectorTest>,
        return_type: MachineType,
        parameter0_type: MachineType,
        parameter1_type: MachineType,
    ) {
        AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::construct(
            self,
            test.data(),
            test.graph(),
            test.graph(),
            test.zone(),
        );
        self.m().test = test;
        self.m().call_descriptor =
            self.make_call_descriptor_with_2_parameter_type(test.zone(), return_type, parameter0_type, parameter1_type);
        self.init();
    }

    #[inline]
    pub unsafe fn construct_with_return_type_and_parameter0_type_and_parameter1_type_and_parameter2_type(
        &self,
        test: Ptr<TurboshaftInstructionSelectorTest>,
        return_type: MachineType,
        parameter0_type: MachineType,
        parameter1_type: MachineType,
        parameter2_type: MachineType,
    ) {
        AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::construct(
            self,
            test.data(),
            test.graph(),
            test.graph(),
            test.zone(),
        );
        self.m().test = test;
        self.m().call_descriptor = self.make_call_descriptor_with_3_parameter_type(
            test.zone(),
            return_type,
            parameter0_type,
            parameter1_type,
            parameter2_type,
        );
        self.init();
    }

    #[inline]
    pub unsafe fn construct_with_return_type_and_parameter0_type_and_parameter1_type_and_parameter2_type_and_parameter3_type(
        &self,
        test: Ptr<TurboshaftInstructionSelectorTest>,
        return_type: MachineType,
        parameter0_type: MachineType,
        parameter1_type: MachineType,
        parameter2_type: MachineType,
        parameter3_type: MachineType,
    ) {
        AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::construct(
            self,
            test.data(),
            test.graph(),
            test.graph(),
            test.zone(),
        );
        self.m().test = test;
        self.m().call_descriptor = self.make_call_descriptor_with_4_parameter_type(
            test.zone(),
            return_type,
            parameter0_type,
            parameter1_type,
            parameter2_type,
            parameter3_type,
        );
        self.init();
    }

    #[inline]
    pub unsafe fn build(&self, ret: Ptr<TurboshaftInstructionSelectorTestStream>, feature: CpuFeature) {
        self.build_cpu_feature_set(
            ret,
            CpuFeatureSet::from_initializer_list(initializer_list::of(&[feature])),
            StreamBuilderMode::TargetInstructions,
            SourcePositionMode::AllSourcePositions,
            EnableScheduling::DisableScheduling,
        );
    }

    #[inline]
    pub unsafe fn build_stream_builder_mode(
        &self,
        ret: Ptr<TurboshaftInstructionSelectorTestStream>,
        mode: StreamBuilderMode,
    ) {
        self.build_cpu_feature_set(
            ret,
            CpuFeatureSet::new(),
            mode,
            SourcePositionMode::AllSourcePositions,
            EnableScheduling::DisableScheduling,
        );
    }

    /// Create a simple call descriptor for testing.
    #[inline]
    pub unsafe fn make_simple_call_descriptor(zone: Ptr<Zone>, msig: Ptr<MachineSignature>) -> Ptr<CallDescriptor> {
        let locations = SignatureBuilder::<LocationSignature, LinkageLocation>::new(
            zone,
            msig.return_count(),
            msig.parameter_count(),
        );
        // Add return location(s).
        let return_count = msig.return_count() as i32;
        for i in 0..return_count {
            locations.add_return_location_signature(LinkageLocation::for_caller_frame_slot(
                -1 - i,
                msig.get_return(i as usize),
            ));
        }
        // Just put all parameters on the stack.
        let parameter_count = msig.parameter_count() as i32;
        let mut slot_index: u32 = u32::MAX;
        for i in 0..parameter_count {
            locations.add_param_location_signature(LinkageLocation::for_caller_frame_slot(
                slot_index as i32,
                msig.get_param(i as usize),
            ));
            // Slots are SYSTEM_POINTER_SIZE sized. This reserves enough for space
            // for types that might be bigger, eg. Simd128.
            slot_index = slot_index.wrapping_sub(
                (element_size_in_bytes(msig.get_param(i as usize).representation()) / SYSTEM_POINTER_SIZE).max(1)
                    as u32,
            );
        }
        let callee_save_registers = RegListBase::<Register>::new();
        let callee_save_fp_registers = RegListBase::<XMMRegister>::new();
        let target_type = MachineType::Pointer();
        let target_loc = LinkageLocation::for_any_register(MachineType::None_());
        // --
        // kind
        // tag
        // target MachineType
        // target location
        // location_sig
        // stack_parameter_count
        // callee-saved registers
        // callee-saved fp regs
        zone.make_call_descriptor(
            CallDescriptorKind::CallAddress,
            CODE_ENTRYPOINT_TAG_FOR_TESTING,
            target_type,
            target_loc,
            locations.get(),
            0,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* properties */ OperatorProperty::NoProperties,
            ),
            callee_save_registers,
            callee_save_fp_registers,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                /* flags */ CallDescriptorFlag::NoFlags,
            ),
            c"iselect-test-call".p(),
            RegListBase::new(),
            0,
            INVALID_WASM_SIGNATURE_HASH,
            kDontAdaptArgumentsSentinel,
        )
    }

    #[inline]
    pub unsafe fn call_descriptor(&self) -> Ptr<CallDescriptor> { self.call_descriptor }

    #[inline]
    pub unsafe fn emit(&self, op: TSBinop, left: OpIndex, right: OpIndex) -> OpIndex {
        match op {
            TSBinop::I8x16Eq => self.i8x16_eq(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I8x16Ne => self.i8x16_ne(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I8x16GtS => self.i8x16_gt_s(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I8x16GtU => self.i8x16_gt_u(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I8x16GeS => self.i8x16_ge_s(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I8x16GeU => self.i8x16_ge_u(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I16x8Eq => self.i16x8_eq(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I16x8Ne => self.i16x8_ne(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I16x8GtS => self.i16x8_gt_s(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I16x8GtU => self.i16x8_gt_u(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I16x8GeS => self.i16x8_ge_s(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I16x8GeU => self.i16x8_ge_u(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I32x4Eq => self.i32x4_eq(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I32x4Ne => self.i32x4_ne(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I32x4GtS => self.i32x4_gt_s(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I32x4GtU => self.i32x4_gt_u(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I32x4GeS => self.i32x4_ge_s(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I32x4GeU => self.i32x4_ge_u(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F32x4Eq => self.f32x4_eq(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F32x4Ne => self.f32x4_ne(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F32x4Lt => self.f32x4_lt(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F32x4Le => self.f32x4_le(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F64x2Eq => self.f64x2_eq(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F64x2Ne => self.f64x2_ne(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F64x2Lt => self.f64x2_lt(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F64x2Le => self.f64x2_le(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::S128And => self.s128_and(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::S128AndNot => self.s128_and_not(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::S128Or => self.s128_or(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::S128Xor => self.s128_xor(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I8x16SConvertI16x8 => {
                self.i8x16_s_convert_i16x8(V::from_op_index(left), V::from_op_index(right)).base
            }
            TSBinop::I8x16UConvertI16x8 => {
                self.i8x16_u_convert_i16x8(V::from_op_index(left), V::from_op_index(right)).base
            }
            TSBinop::I8x16Add => self.i8x16_add(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I8x16AddSatS => self.i8x16_add_sat_s(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I8x16AddSatU => self.i8x16_add_sat_u(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I8x16Sub => self.i8x16_sub(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I8x16SubSatS => self.i8x16_sub_sat_s(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I8x16SubSatU => self.i8x16_sub_sat_u(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I8x16MinS => self.i8x16_min_s(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I8x16MinU => self.i8x16_min_u(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I8x16MaxS => self.i8x16_max_s(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I8x16MaxU => self.i8x16_max_u(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I8x16RoundingAverageU => {
                self.i8x16_rounding_average_u(V::from_op_index(left), V::from_op_index(right)).base
            }
            TSBinop::I16x8Q15MulRSatS => {
                self.i16x8_q15_mul_r_sat_s(V::from_op_index(left), V::from_op_index(right)).base
            }
            TSBinop::I16x8SConvertI32x4 => {
                self.i16x8_s_convert_i32x4(V::from_op_index(left), V::from_op_index(right)).base
            }
            TSBinop::I16x8UConvertI32x4 => {
                self.i16x8_u_convert_i32x4(V::from_op_index(left), V::from_op_index(right)).base
            }
            TSBinop::I16x8Add => self.i16x8_add(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I16x8AddSatS => self.i16x8_add_sat_s(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I16x8AddSatU => self.i16x8_add_sat_u(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I16x8Sub => self.i16x8_sub(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I16x8SubSatS => self.i16x8_sub_sat_s(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I16x8SubSatU => self.i16x8_sub_sat_u(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I16x8Mul => self.i16x8_mul(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I16x8MinS => self.i16x8_min_s(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I16x8MinU => self.i16x8_min_u(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I16x8MaxS => self.i16x8_max_s(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I16x8MaxU => self.i16x8_max_u(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I16x8RoundingAverageU => {
                self.i16x8_rounding_average_u(V::from_op_index(left), V::from_op_index(right)).base
            }
            TSBinop::I32x4Add => self.i32x4_add(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I32x4Sub => self.i32x4_sub(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I32x4Mul => self.i32x4_mul(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I32x4MinS => self.i32x4_min_s(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I32x4MinU => self.i32x4_min_u(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I32x4MaxS => self.i32x4_max_s(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I32x4MaxU => self.i32x4_max_u(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I32x4DotI16x8S => self.i32x4_dot_i16x8_s(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I64x2Add => self.i64x2_add(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I64x2Sub => self.i64x2_sub(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I64x2Mul => self.i64x2_mul(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I64x2Eq => self.i64x2_eq(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I64x2Ne => self.i64x2_ne(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I64x2GtS => self.i64x2_gt_s(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I64x2GeS => self.i64x2_ge_s(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F32x4Add => self.f32x4_add(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F32x4Sub => self.f32x4_sub(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F32x4Mul => self.f32x4_mul(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F32x4Div => self.f32x4_div(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F32x4Min => self.f32x4_min(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F32x4Max => self.f32x4_max(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F32x4Pmin => self.f32x4_pmin(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F32x4Pmax => self.f32x4_pmax(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F64x2Add => self.f64x2_add(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F64x2Sub => self.f64x2_sub(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F64x2Mul => self.f64x2_mul(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F64x2Div => self.f64x2_div(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F64x2Min => self.f64x2_min(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F64x2Max => self.f64x2_max(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F64x2Pmin => self.f64x2_pmin(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F64x2Pmax => self.f64x2_pmax(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F32x4RelaxedMin => self.f32x4_relaxed_min(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F32x4RelaxedMax => self.f32x4_relaxed_max(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F64x2RelaxedMin => self.f64x2_relaxed_min(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F64x2RelaxedMax => self.f64x2_relaxed_max(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I16x8RelaxedQ15MulRS => {
                self.i16x8_relaxed_q15_mul_rs(V::from_op_index(left), V::from_op_index(right)).base
            }
            TSBinop::I16x8DotI8x16I7x16S => {
                self.i16x8_dot_i8x16_i7x16_s(V::from_op_index(left), V::from_op_index(right)).base
            }
            TSBinop::I16x8ExtMulLowI8x16S => {
                self.i16x8_ext_mul_low_i8x16_s(V::from_op_index(left), V::from_op_index(right)).base
            }
            TSBinop::I16x8ExtMulHighI8x16S => {
                self.i16x8_ext_mul_high_i8x16_s(V::from_op_index(left), V::from_op_index(right)).base
            }
            TSBinop::I16x8ExtMulLowI8x16U => {
                self.i16x8_ext_mul_low_i8x16_u(V::from_op_index(left), V::from_op_index(right)).base
            }
            TSBinop::I16x8ExtMulHighI8x16U => {
                self.i16x8_ext_mul_high_i8x16_u(V::from_op_index(left), V::from_op_index(right)).base
            }
            TSBinop::I32x4ExtMulLowI16x8S => {
                self.i32x4_ext_mul_low_i16x8_s(V::from_op_index(left), V::from_op_index(right)).base
            }
            TSBinop::I32x4ExtMulHighI16x8S => {
                self.i32x4_ext_mul_high_i16x8_s(V::from_op_index(left), V::from_op_index(right)).base
            }
            TSBinop::I32x4ExtMulLowI16x8U => {
                self.i32x4_ext_mul_low_i16x8_u(V::from_op_index(left), V::from_op_index(right)).base
            }
            TSBinop::I32x4ExtMulHighI16x8U => {
                self.i32x4_ext_mul_high_i16x8_u(V::from_op_index(left), V::from_op_index(right)).base
            }
            TSBinop::I64x2ExtMulLowI32x4S => {
                self.i64x2_ext_mul_low_i32x4_s(V::from_op_index(left), V::from_op_index(right)).base
            }
            TSBinop::I64x2ExtMulHighI32x4S => {
                self.i64x2_ext_mul_high_i32x4_s(V::from_op_index(left), V::from_op_index(right)).base
            }
            TSBinop::I64x2ExtMulLowI32x4U => {
                self.i64x2_ext_mul_low_i32x4_u(V::from_op_index(left), V::from_op_index(right)).base
            }
            TSBinop::I64x2ExtMulHighI32x4U => {
                self.i64x2_ext_mul_high_i32x4_u(V::from_op_index(left), V::from_op_index(right)).base
            }
            TSBinop::I8x16Swizzle => self.i8x16_swizzle(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I8x16RelaxedSwizzle => {
                self.i8x16_relaxed_swizzle(V::from_op_index(left), V::from_op_index(right)).base
            }
            TSBinop::F16x8Add => self.f16x8_add(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F16x8Sub => self.f16x8_sub(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F16x8Mul => self.f16x8_mul(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F16x8Div => self.f16x8_div(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F16x8Min => self.f16x8_min(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F16x8Max => self.f16x8_max(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F16x8Pmin => self.f16x8_pmin(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F16x8Pmax => self.f16x8_pmax(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F16x8Eq => self.f16x8_eq(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F16x8Ne => self.f16x8_ne(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F16x8Lt => self.f16x8_lt(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::F16x8Le => self.f16x8_le(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I32x4AddPairwise => self.i32x4_add_pairwise(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I32x4DotI8x16S => self.i32x4_dot_i8x16_s(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I8x16Shl => self.i8x16_shl(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I8x16ShrS => self.i8x16_shr_s(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I8x16ShrU => self.i8x16_shr_u(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I16x8Shl => self.i16x8_shl(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I16x8ShrS => self.i16x8_shr_s(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I16x8ShrU => self.i16x8_shr_u(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I32x4Shl => self.i32x4_shl(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I32x4ShrS => self.i32x4_shr_s(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I32x4ShrU => self.i32x4_shr_u(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I64x2Shl => self.i64x2_shl(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I64x2ShrS => self.i64x2_shr_s(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::I64x2ShrU => self.i64x2_shr_u(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::Word32BitwiseAnd => {
                self.base_reducer_stack
                    .word32_bitwise_and(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Word64BitwiseAnd => {
                self.base_reducer_stack
                    .word64_bitwise_and(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Word32BitwiseOr => {
                self.base_reducer_stack
                    .word32_bitwise_or(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Word64BitwiseOr => {
                self.base_reducer_stack
                    .word64_bitwise_or(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Word32BitwiseXor => {
                self.base_reducer_stack
                    .word32_bitwise_xor(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Word64BitwiseXor => {
                self.base_reducer_stack
                    .word64_bitwise_xor(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Word32Add => {
                self.base_reducer_stack.word32_add(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right)).base
            }
            TSBinop::Word64Add => {
                self.base_reducer_stack.word64_add(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right)).base
            }
            TSBinop::Word32Sub => {
                self.base_reducer_stack.word32_sub(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right)).base
            }
            TSBinop::Word64Sub => {
                self.base_reducer_stack.word64_sub(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right)).base
            }
            TSBinop::Word32Mul => {
                self.base_reducer_stack.word32_mul(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right)).base
            }
            TSBinop::Word64Mul => {
                self.base_reducer_stack.word64_mul(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right)).base
            }
            TSBinop::Int32MulOverflownBits => {
                self.base_reducer_stack
                    .int32_mul_overflown_bits(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Int64MulOverflownBits => {
                self.base_reducer_stack
                    .int64_mul_overflown_bits(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Int32Div => {
                self.base_reducer_stack.int32_div(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right)).base
            }
            TSBinop::Int64Div => {
                self.base_reducer_stack.int64_div(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right)).base
            }
            TSBinop::Int32Mod => {
                self.base_reducer_stack.int32_mod(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right)).base
            }
            TSBinop::Int64Mod => {
                self.base_reducer_stack.int64_mod(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right)).base
            }
            TSBinop::Uint32MulOverflownBits => {
                self.base_reducer_stack
                    .uint32_mul_overflown_bits(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Uint64MulOverflownBits => {
                self.base_reducer_stack
                    .uint64_mul_overflown_bits(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Uint32Div => {
                self.base_reducer_stack.uint32_div(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right)).base
            }
            TSBinop::Uint64Div => {
                self.base_reducer_stack.uint64_div(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right)).base
            }
            TSBinop::Uint32Mod => {
                self.base_reducer_stack.uint32_mod(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right)).base
            }
            TSBinop::Uint64Mod => {
                self.base_reducer_stack.uint64_mod(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right)).base
            }
            TSBinop::Word32ShiftLeft => {
                self.base_reducer_stack
                    .word32_shift_left(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Word64ShiftLeft => {
                self.base_reducer_stack
                    .word64_shift_left(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Word32ShiftRightLogical => {
                self.base_reducer_stack
                    .word32_shift_right_logical(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Word64ShiftRightLogical => {
                self.base_reducer_stack
                    .word64_shift_right_logical(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Word32ShiftRightArithmetic => {
                self.base_reducer_stack
                    .word32_shift_right_arithmetic(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Word64ShiftRightArithmetic => {
                self.base_reducer_stack
                    .word64_shift_right_arithmetic(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Word32RotateRight => {
                self.base_reducer_stack
                    .word32_rotate_right(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Word64RotateRight => {
                self.base_reducer_stack
                    .word64_rotate_right(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Int32AddCheckOverflow => {
                self.base_reducer_stack
                    .int32_add_check_overflow(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Int64AddCheckOverflow => {
                self.base_reducer_stack
                    .int64_add_check_overflow(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Int32SubCheckOverflow => {
                self.base_reducer_stack
                    .int32_sub_check_overflow(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Int64SubCheckOverflow => {
                self.base_reducer_stack
                    .int64_sub_check_overflow(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Int32MulCheckOverflow => {
                self.base_reducer_stack
                    .int32_mul_check_overflow(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Int64MulCheckOverflow => {
                self.base_reducer_stack
                    .int64_mul_check_overflow(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Word32Equal => {
                self.base_reducer_stack.word32_equal(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right)).base
            }
            TSBinop::Word64Equal => {
                self.base_reducer_stack.word64_equal(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right)).base
            }
            TSBinop::Word32NotEqual => self.word32_not_equal(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::Word64NotEqual => self.word64_not_equal(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::Int32LessThan => {
                self.base_reducer_stack
                    .int32_less_than(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Int32LessThanOrEqual => {
                self.base_reducer_stack
                    .int32_less_than_or_equal(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Uint32LessThan => {
                self.base_reducer_stack
                    .uint32_less_than(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Uint32LessThanOrEqual => {
                self.base_reducer_stack
                    .uint32_less_than_or_equal(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Int32GreaterThanOrEqual => {
                self.int32_greater_than_or_equal(V::from_op_index(left), V::from_op_index(right)).base
            }
            TSBinop::Int32GreaterThan => self.int32_greater_than(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::Uint32GreaterThanOrEqual => {
                self.uint32_greater_than_or_equal(V::from_op_index(left), V::from_op_index(right)).base
            }
            TSBinop::Uint32GreaterThan => {
                self.uint32_greater_than(V::from_op_index(left), V::from_op_index(right)).base
            }
            TSBinop::Int64LessThan => {
                self.base_reducer_stack
                    .int64_less_than(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Int64LessThanOrEqual => {
                self.base_reducer_stack
                    .int64_less_than_or_equal(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Uint64LessThan => {
                self.base_reducer_stack
                    .uint64_less_than(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Uint64LessThanOrEqual => {
                self.base_reducer_stack
                    .uint64_less_than_or_equal(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Int64GreaterThanOrEqual => {
                self.int64_greater_than_or_equal(V::from_op_index(left), V::from_op_index(right)).base
            }
            TSBinop::Int64GreaterThan => self.int64_greater_than(V::from_op_index(left), V::from_op_index(right)).base,
            TSBinop::Uint64GreaterThanOrEqual => {
                self.uint64_greater_than_or_equal(V::from_op_index(left), V::from_op_index(right)).base
            }
            TSBinop::Uint64GreaterThan => {
                self.uint64_greater_than(V::from_op_index(left), V::from_op_index(right)).base
            }
            TSBinop::Float64Add => {
                self.base_reducer_stack.float64_add(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right)).base
            }
            TSBinop::Float32Add => {
                self.base_reducer_stack.float32_add(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right)).base
            }
            TSBinop::Float64Sub => {
                self.base_reducer_stack.float64_sub(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right)).base
            }
            TSBinop::Float32Sub => {
                self.base_reducer_stack.float32_sub(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right)).base
            }
            TSBinop::Float64Mul => {
                self.base_reducer_stack.float64_mul(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right)).base
            }
            TSBinop::Float32Mul => {
                self.base_reducer_stack.float32_mul(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right)).base
            }
            TSBinop::Float64Div => {
                self.base_reducer_stack.float64_div(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right)).base
            }
            TSBinop::Float32Div => {
                self.base_reducer_stack.float32_div(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right)).base
            }
            TSBinop::Float64Equal => {
                self.base_reducer_stack
                    .float64_equal(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Float64LessThan => {
                self.base_reducer_stack
                    .float64_less_than(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Float64LessThanOrEqual => {
                self.base_reducer_stack
                    .float64_less_than_or_equal(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Float32Equal => {
                self.base_reducer_stack
                    .float32_equal(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Float32LessThan => {
                self.base_reducer_stack
                    .float32_less_than(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
            TSBinop::Float32LessThanOrEqual => {
                self.base_reducer_stack
                    .float32_less_than_or_equal(ConstOrV::from_op_index(left), ConstOrV::from_op_index(right))
                    .base
            }
        }
    }

    /// Some helpers to have the same interface as the Turbofan instruction
    /// selector test had.
    #[inline]
    pub unsafe fn int32_constant(&self, c: i32) -> V<Word32> { self.base_reducer_stack.word32_constant_i32(c) }

    #[inline]
    pub unsafe fn int64_constant(&self, c: isize) -> V<Word64> { self.base_reducer_stack.word64_constant_isize(c) }

    #[inline]
    pub unsafe fn word32_binary_not(&self, a: V<Word32>) -> V<Word32> {
        self.base_reducer_stack.word32_equal(ConstOrV::from_v(a), <ConstOrV<Word32, u32>>::new(0))
    }

    #[inline]
    pub unsafe fn word32_not_equal(&self, a: V<Word32>, b: V<Word32>) -> V<Word32> {
        self.word32_binary_not(self.base_reducer_stack.word32_equal(ConstOrV::from_v(a), ConstOrV::from_v(b)))
    }

    #[inline]
    pub unsafe fn word64_not_equal(&self, a: V<Word64>, b: V<Word64>) -> V<Word32> {
        self.word32_binary_not(self.base_reducer_stack.word64_equal(ConstOrV::from_v(a), ConstOrV::from_v(b)))
    }

    #[inline]
    pub unsafe fn int32_greater_than_or_equal(&self, a: V<Word32>, b: V<Word32>) -> V<Word32> {
        self.base_reducer_stack.int32_less_than_or_equal(ConstOrV::from_v(b), ConstOrV::from_v(a))
    }

    #[inline]
    pub unsafe fn uint32_greater_than_or_equal(&self, a: V<Word32>, b: V<Word32>) -> V<Word32> {
        self.base_reducer_stack.uint32_less_than_or_equal(ConstOrV::from_v(b), ConstOrV::from_v(a))
    }

    #[inline]
    pub unsafe fn int32_greater_than(&self, a: V<Word32>, b: V<Word32>) -> V<Word32> {
        self.base_reducer_stack.int32_less_than(ConstOrV::from_v(b), ConstOrV::from_v(a))
    }

    #[inline]
    pub unsafe fn uint32_greater_than(&self, a: V<Word32>, b: V<Word32>) -> V<Word32> {
        self.base_reducer_stack.uint32_less_than(ConstOrV::from_v(b), ConstOrV::from_v(a))
    }

    #[inline]
    pub unsafe fn int64_greater_than_or_equal(&self, a: V<Word64>, b: V<Word64>) -> V<Word32> {
        self.base_reducer_stack.int64_less_than_or_equal(ConstOrV::from_v(b), ConstOrV::from_v(a))
    }

    #[inline]
    pub unsafe fn uint64_greater_than_or_equal(&self, a: V<Word64>, b: V<Word64>) -> V<Word32> {
        self.base_reducer_stack.uint64_less_than_or_equal(ConstOrV::from_v(b), ConstOrV::from_v(a))
    }

    #[inline]
    pub unsafe fn int64_greater_than(&self, a: V<Word64>, b: V<Word64>) -> V<Word32> {
        self.base_reducer_stack.int64_less_than(ConstOrV::from_v(b), ConstOrV::from_v(a))
    }

    #[inline]
    pub unsafe fn uint64_greater_than(&self, a: V<Word64>, b: V<Word64>) -> V<Word32> {
        self.base_reducer_stack.uint64_less_than(ConstOrV::from_v(b), ConstOrV::from_v(a))
    }

    #[inline]
    pub unsafe fn parameter(&self, index: i32) -> OpIndex {
        rt::base_after!(
            self.p(),
            AssemblerData,
            AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer
        )
        .parameter_register_representation(
            index,
            RegisterRepresentation::from_machine_type(self.call_descriptor().get_parameter_type(index as usize)),
            Ptr::null(),
        )
    }

    #[inline]
    pub unsafe fn parameter_word_with_bits<const N: usize>(&self, index: i32) -> V<WordWithBits<N>> {
        let rep = RegisterRepresentation::from_machine_type(self.call_descriptor().get_parameter_type(index as usize));
        // DCHECK_EQ(rep, v_traits<T>::rep);
        V::from_op_index(
            rt::base_after!(
                self.p(),
                AssemblerData,
                AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer
            )
            .parameter_register_representation(index, rep, Ptr::null()),
        )
    }

    #[inline]
    pub unsafe fn phi_op_index(&self, rep: MachineRepresentation, inputs: OpIndex, inputs_2: OpIndex) -> OpIndex {
        self.base_reducer_stack.phi_op_index_initializer_list(
            initializer_list::of(&[inputs, inputs_2]),
            RegisterRepresentation::from_machine_representation(rep),
        )
    }

    #[inline]
    pub unsafe fn phi_void(&self, rep: MachineRepresentation, inputs: OpIndex) -> OpIndex {
        self.base_reducer_stack.phi_op_index_initializer_list(
            initializer_list::of(&[inputs]),
            RegisterRepresentation::from_machine_representation(rep),
        )
    }

    #[inline]
    pub unsafe fn load_with_index(&self, type_: MachineType, base: OpIndex, index: OpIndex) -> OpIndex {
        let mem_rep = MemoryRepresentation::from_machine_type(type_);
        self.base_reducer_stack.load_optional_op_index_register_representation(
            base,
            OptionalOpIndex::from_op_index(index),
            LoadOpKind::raw_aligned(),
            mem_rep,
            mem_rep.to_register_representation(),
            0,
            0,
        )
    }

    #[inline]
    pub unsafe fn load(&self, type_: MachineType, base: OpIndex) -> OpIndex {
        let mem_rep = MemoryRepresentation::from_machine_type(type_);
        self.base_reducer_stack.load(base, LoadOpKind::raw_aligned(), mem_rep, 0)
    }

    #[inline]
    pub unsafe fn load_immutable(&self, type_: MachineType, base: OpIndex, index: OpIndex) -> OpIndex {
        let mem_rep = MemoryRepresentation::from_machine_type(type_);
        self.base_reducer_stack.load_optional_op_index(
            base,
            OptionalOpIndex::from_op_index(index),
            LoadOpKind::raw_aligned().immutable(),
            mem_rep,
            0,
            0,
        )
    }

    #[inline]
    pub unsafe fn store(
        &self,
        rep: MachineRepresentation,
        base: OpIndex,
        index: OpIndex,
        value: OpIndex,
        write_barrier: WriteBarrierKind,
    ) {
        let mem_rep = MemoryRepresentation::from_machine_representation(rep);
        self.base_reducer_stack.store_optional_op_index(
            base,
            OptionalOpIndex::from_op_index(index),
            value,
            LoadOpKind::raw_aligned(),
            mem_rep,
            write_barrier,
            0,
            0,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
    }

    #[inline]
    pub unsafe fn projection(&self, input: OpIndex, index: i32) -> OpIndex {
        let input_op = self.output_graph().get_mut(input);
        let tuple = input_op.try_cast::<MakeTupleOp, { OperationT::<MakeTupleOp>::OPCODE as u8 }>();
        if !tuple.is_null() {
            rt::dcheck!(index < tuple.input_count as i32);
            return tuple.input(index as usize).base;
        }
        // DCHECK_LT(index, input_op.outputs_rep().size());
        self.base_reducer_stack
            .projection_any(V::from_op_index(input), index as u16, *input_op.outputs_rep().index(index as usize))
            .base
    }

    #[inline]
    pub unsafe fn i16x8_splat(&self, input: OpIndex) -> V<Simd128> {
        self.base_reducer_stack.simd128_splat(V::from_op_index(input), Simd128SplatOpKind::I16x8)
    }

    #[inline]
    pub unsafe fn i32x4_splat(&self, input: OpIndex) -> V<Simd128> {
        self.base_reducer_stack.simd128_splat(V::from_op_index(input), Simd128SplatOpKind::I32x4)
    }

    #[inline]
    pub unsafe fn i64x2_splat(&self, input: OpIndex) -> V<Simd128> {
        self.base_reducer_stack.simd128_splat(V::from_op_index(input), Simd128SplatOpKind::I64x2)
    }

    #[inline]
    pub unsafe fn i8x16_splat(&self, input: OpIndex) -> V<Simd128> {
        self.base_reducer_stack.simd128_splat(V::from_op_index(input), Simd128SplatOpKind::I8x16)
    }

    #[inline]
    pub unsafe fn f16x8_add(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F16x8Add)
    }

    #[inline]
    pub unsafe fn f16x8_div(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F16x8Div)
    }

    #[inline]
    pub unsafe fn f16x8_eq(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F16x8Eq)
    }

    #[inline]
    pub unsafe fn f16x8_le(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F16x8Le)
    }

    #[inline]
    pub unsafe fn f16x8_lt(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F16x8Lt)
    }

    #[inline]
    pub unsafe fn f16x8_max(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F16x8Max)
    }

    #[inline]
    pub unsafe fn f16x8_min(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F16x8Min)
    }

    #[inline]
    pub unsafe fn f16x8_mul(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F16x8Mul)
    }

    #[inline]
    pub unsafe fn f16x8_ne(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F16x8Ne)
    }

    #[inline]
    pub unsafe fn f16x8_pmax(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F16x8Pmax)
    }

    #[inline]
    pub unsafe fn f16x8_pmin(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F16x8Pmin)
    }

    #[inline]
    pub unsafe fn f16x8_sub(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F16x8Sub)
    }

    #[inline]
    pub unsafe fn f32x4_add(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F32x4Add)
    }

    #[inline]
    pub unsafe fn f32x4_div(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F32x4Div)
    }

    #[inline]
    pub unsafe fn f32x4_eq(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F32x4Eq)
    }

    #[inline]
    pub unsafe fn f32x4_le(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F32x4Le)
    }

    #[inline]
    pub unsafe fn f32x4_lt(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F32x4Lt)
    }

    #[inline]
    pub unsafe fn f32x4_max(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F32x4Max)
    }

    #[inline]
    pub unsafe fn f32x4_min(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F32x4Min)
    }

    #[inline]
    pub unsafe fn f32x4_mul(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F32x4Mul)
    }

    #[inline]
    pub unsafe fn f32x4_ne(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F32x4Ne)
    }

    #[inline]
    pub unsafe fn f32x4_pmax(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F32x4Pmax)
    }

    #[inline]
    pub unsafe fn f32x4_pmin(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F32x4Pmin)
    }

    #[inline]
    pub unsafe fn f32x4_relaxed_max(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F32x4RelaxedMax)
    }

    #[inline]
    pub unsafe fn f32x4_relaxed_min(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F32x4RelaxedMin)
    }

    #[inline]
    pub unsafe fn f32x4_sub(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F32x4Sub)
    }

    #[inline]
    pub unsafe fn f64x2_add(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F64x2Add)
    }

    #[inline]
    pub unsafe fn f64x2_div(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F64x2Div)
    }

    #[inline]
    pub unsafe fn f64x2_eq(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F64x2Eq)
    }

    #[inline]
    pub unsafe fn f64x2_le(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F64x2Le)
    }

    #[inline]
    pub unsafe fn f64x2_lt(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F64x2Lt)
    }

    #[inline]
    pub unsafe fn f64x2_max(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F64x2Max)
    }

    #[inline]
    pub unsafe fn f64x2_min(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F64x2Min)
    }

    #[inline]
    pub unsafe fn f64x2_mul(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F64x2Mul)
    }

    #[inline]
    pub unsafe fn f64x2_ne(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F64x2Ne)
    }

    #[inline]
    pub unsafe fn f64x2_pmax(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F64x2Pmax)
    }

    #[inline]
    pub unsafe fn f64x2_pmin(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F64x2Pmin)
    }

    #[inline]
    pub unsafe fn f64x2_relaxed_max(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F64x2RelaxedMax)
    }

    #[inline]
    pub unsafe fn f64x2_relaxed_min(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F64x2RelaxedMin)
    }

    #[inline]
    pub unsafe fn f64x2_sub(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::F64x2Sub)
    }

    #[inline]
    pub unsafe fn i16x8_add(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I16x8Add)
    }

    #[inline]
    pub unsafe fn i16x8_add_sat_s(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I16x8AddSatS)
    }

    #[inline]
    pub unsafe fn i16x8_add_sat_u(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I16x8AddSatU)
    }

    #[inline]
    pub unsafe fn i16x8_dot_i8x16_i7x16_s(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I16x8DotI8x16I7x16S)
    }

    #[inline]
    pub unsafe fn i16x8_eq(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I16x8Eq)
    }

    #[inline]
    pub unsafe fn i16x8_ext_mul_high_i8x16_s(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I16x8ExtMulHighI8x16S)
    }

    #[inline]
    pub unsafe fn i16x8_ext_mul_high_i8x16_u(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I16x8ExtMulHighI8x16U)
    }

    #[inline]
    pub unsafe fn i16x8_ext_mul_low_i8x16_s(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I16x8ExtMulLowI8x16S)
    }

    #[inline]
    pub unsafe fn i16x8_ext_mul_low_i8x16_u(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I16x8ExtMulLowI8x16U)
    }

    #[inline]
    pub unsafe fn i16x8_ge_s(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I16x8GeS)
    }

    #[inline]
    pub unsafe fn i16x8_ge_u(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I16x8GeU)
    }

    #[inline]
    pub unsafe fn i16x8_gt_s(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I16x8GtS)
    }

    #[inline]
    pub unsafe fn i16x8_gt_u(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I16x8GtU)
    }

    #[inline]
    pub unsafe fn i16x8_max_s(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I16x8MaxS)
    }

    #[inline]
    pub unsafe fn i16x8_max_u(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I16x8MaxU)
    }

    #[inline]
    pub unsafe fn i16x8_min_s(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I16x8MinS)
    }

    #[inline]
    pub unsafe fn i16x8_min_u(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I16x8MinU)
    }

    #[inline]
    pub unsafe fn i16x8_mul(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I16x8Mul)
    }

    #[inline]
    pub unsafe fn i16x8_ne(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I16x8Ne)
    }

    #[inline]
    pub unsafe fn i16x8_q15_mul_r_sat_s(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I16x8Q15MulRSatS)
    }

    #[inline]
    pub unsafe fn i16x8_relaxed_q15_mul_rs(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I16x8RelaxedQ15MulRS)
    }

    #[inline]
    pub unsafe fn i16x8_rounding_average_u(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I16x8RoundingAverageU)
    }

    #[inline]
    pub unsafe fn i16x8_s_convert_i32x4(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I16x8SConvertI32x4)
    }

    #[inline]
    pub unsafe fn i16x8_sub(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I16x8Sub)
    }

    #[inline]
    pub unsafe fn i16x8_sub_sat_s(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I16x8SubSatS)
    }

    #[inline]
    pub unsafe fn i16x8_sub_sat_u(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I16x8SubSatU)
    }

    #[inline]
    pub unsafe fn i16x8_u_convert_i32x4(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I16x8UConvertI32x4)
    }

    #[inline]
    pub unsafe fn i32x4_add(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I32x4Add)
    }

    #[inline]
    pub unsafe fn i32x4_add_pairwise(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I32x4AddPairwise)
    }

    #[inline]
    pub unsafe fn i32x4_dot_i16x8_s(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I32x4DotI16x8S)
    }

    #[inline]
    pub unsafe fn i32x4_dot_i8x16_s(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I32x4DotI8x16S)
    }

    #[inline]
    pub unsafe fn i32x4_eq(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I32x4Eq)
    }

    #[inline]
    pub unsafe fn i32x4_ext_mul_high_i16x8_s(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I32x4ExtMulHighI16x8S)
    }

    #[inline]
    pub unsafe fn i32x4_ext_mul_high_i16x8_u(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I32x4ExtMulHighI16x8U)
    }

    #[inline]
    pub unsafe fn i32x4_ext_mul_low_i16x8_s(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I32x4ExtMulLowI16x8S)
    }

    #[inline]
    pub unsafe fn i32x4_ext_mul_low_i16x8_u(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I32x4ExtMulLowI16x8U)
    }

    #[inline]
    pub unsafe fn i32x4_ge_s(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I32x4GeS)
    }

    #[inline]
    pub unsafe fn i32x4_ge_u(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I32x4GeU)
    }

    #[inline]
    pub unsafe fn i32x4_gt_s(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I32x4GtS)
    }

    #[inline]
    pub unsafe fn i32x4_gt_u(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I32x4GtU)
    }

    #[inline]
    pub unsafe fn i32x4_max_s(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I32x4MaxS)
    }

    #[inline]
    pub unsafe fn i32x4_max_u(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I32x4MaxU)
    }

    #[inline]
    pub unsafe fn i32x4_min_s(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I32x4MinS)
    }

    #[inline]
    pub unsafe fn i32x4_min_u(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I32x4MinU)
    }

    #[inline]
    pub unsafe fn i32x4_mul(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I32x4Mul)
    }

    #[inline]
    pub unsafe fn i32x4_ne(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I32x4Ne)
    }

    #[inline]
    pub unsafe fn i32x4_sub(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I32x4Sub)
    }

    #[inline]
    pub unsafe fn i64x2_add(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I64x2Add)
    }

    #[inline]
    pub unsafe fn i64x2_eq(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I64x2Eq)
    }

    #[inline]
    pub unsafe fn i64x2_ext_mul_high_i32x4_s(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I64x2ExtMulHighI32x4S)
    }

    #[inline]
    pub unsafe fn i64x2_ext_mul_high_i32x4_u(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I64x2ExtMulHighI32x4U)
    }

    #[inline]
    pub unsafe fn i64x2_ext_mul_low_i32x4_s(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I64x2ExtMulLowI32x4S)
    }

    #[inline]
    pub unsafe fn i64x2_ext_mul_low_i32x4_u(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I64x2ExtMulLowI32x4U)
    }

    #[inline]
    pub unsafe fn i64x2_ge_s(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I64x2GeS)
    }

    #[inline]
    pub unsafe fn i64x2_gt_s(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I64x2GtS)
    }

    #[inline]
    pub unsafe fn i64x2_mul(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I64x2Mul)
    }

    #[inline]
    pub unsafe fn i64x2_ne(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I64x2Ne)
    }

    #[inline]
    pub unsafe fn i64x2_sub(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I64x2Sub)
    }

    #[inline]
    pub unsafe fn i8x16_add(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I8x16Add)
    }

    #[inline]
    pub unsafe fn i8x16_add_sat_s(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I8x16AddSatS)
    }

    #[inline]
    pub unsafe fn i8x16_add_sat_u(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I8x16AddSatU)
    }

    #[inline]
    pub unsafe fn i8x16_eq(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I8x16Eq)
    }

    #[inline]
    pub unsafe fn i8x16_ge_s(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I8x16GeS)
    }

    #[inline]
    pub unsafe fn i8x16_ge_u(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I8x16GeU)
    }

    #[inline]
    pub unsafe fn i8x16_gt_s(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I8x16GtS)
    }

    #[inline]
    pub unsafe fn i8x16_gt_u(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I8x16GtU)
    }

    #[inline]
    pub unsafe fn i8x16_max_s(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I8x16MaxS)
    }

    #[inline]
    pub unsafe fn i8x16_max_u(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I8x16MaxU)
    }

    #[inline]
    pub unsafe fn i8x16_min_s(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I8x16MinS)
    }

    #[inline]
    pub unsafe fn i8x16_min_u(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I8x16MinU)
    }

    #[inline]
    pub unsafe fn i8x16_ne(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I8x16Ne)
    }

    #[inline]
    pub unsafe fn i8x16_relaxed_swizzle(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I8x16RelaxedSwizzle)
    }

    #[inline]
    pub unsafe fn i8x16_rounding_average_u(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I8x16RoundingAverageU)
    }

    #[inline]
    pub unsafe fn i8x16_s_convert_i16x8(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I8x16SConvertI16x8)
    }

    #[inline]
    pub unsafe fn i8x16_sub(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I8x16Sub)
    }

    #[inline]
    pub unsafe fn i8x16_sub_sat_s(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I8x16SubSatS)
    }

    #[inline]
    pub unsafe fn i8x16_sub_sat_u(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I8x16SubSatU)
    }

    #[inline]
    pub unsafe fn i8x16_swizzle(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I8x16Swizzle)
    }

    #[inline]
    pub unsafe fn i8x16_u_convert_i16x8(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::I8x16UConvertI16x8)
    }

    #[inline]
    pub unsafe fn s128_and(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::S128And)
    }

    #[inline]
    pub unsafe fn s128_and_not(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::S128AndNot)
    }

    #[inline]
    pub unsafe fn s128_or(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::S128Or)
    }

    #[inline]
    pub unsafe fn s128_xor(&self, left: V<Simd128>, right: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_binop(left, right, Simd128BinopOpKind::S128Xor)
    }

    #[inline]
    pub unsafe fn f16x8_ceil(&self, input: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_unary(input, Simd128UnaryOpKind::F16x8Ceil)
    }

    #[inline]
    pub unsafe fn f16x8_floor(&self, input: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_unary(input, Simd128UnaryOpKind::F16x8Floor)
    }

    #[inline]
    pub unsafe fn f16x8_nearest_int(&self, input: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_unary(input, Simd128UnaryOpKind::F16x8NearestInt)
    }

    #[inline]
    pub unsafe fn f16x8_sqrt(&self, input: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_unary(input, Simd128UnaryOpKind::F16x8Sqrt)
    }

    #[inline]
    pub unsafe fn f16x8_trunc(&self, input: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_unary(input, Simd128UnaryOpKind::F16x8Trunc)
    }

    #[inline]
    pub unsafe fn f32x4_u_convert_i32x4(&self, input: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_unary(input, Simd128UnaryOpKind::F32x4UConvertI32x4)
    }

    #[inline]
    pub unsafe fn f64x2_promote_low_f32x4(&self, input: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_unary(input, Simd128UnaryOpKind::F64x2PromoteLowF32x4)
    }

    #[inline]
    pub unsafe fn i32x4_u_convert_i16x8_low(&self, input: V<Simd128>) -> V<Simd128> {
        self.base_reducer_stack.simd128_unary(input, Simd128UnaryOpKind::I32x4UConvertI16x8Low)
    }

    #[inline]
    pub unsafe fn i16x8_shl(&self, input: V<Simd128>, shift: V<Word32>) -> V<Simd128> {
        self.base_reducer_stack.simd128_shift(input, shift, Simd128ShiftOpKind::I16x8Shl)
    }

    #[inline]
    pub unsafe fn i16x8_shr_s(&self, input: V<Simd128>, shift: V<Word32>) -> V<Simd128> {
        self.base_reducer_stack.simd128_shift(input, shift, Simd128ShiftOpKind::I16x8ShrS)
    }

    #[inline]
    pub unsafe fn i16x8_shr_u(&self, input: V<Simd128>, shift: V<Word32>) -> V<Simd128> {
        self.base_reducer_stack.simd128_shift(input, shift, Simd128ShiftOpKind::I16x8ShrU)
    }

    #[inline]
    pub unsafe fn i32x4_shl(&self, input: V<Simd128>, shift: V<Word32>) -> V<Simd128> {
        self.base_reducer_stack.simd128_shift(input, shift, Simd128ShiftOpKind::I32x4Shl)
    }

    #[inline]
    pub unsafe fn i32x4_shr_s(&self, input: V<Simd128>, shift: V<Word32>) -> V<Simd128> {
        self.base_reducer_stack.simd128_shift(input, shift, Simd128ShiftOpKind::I32x4ShrS)
    }

    #[inline]
    pub unsafe fn i32x4_shr_u(&self, input: V<Simd128>, shift: V<Word32>) -> V<Simd128> {
        self.base_reducer_stack.simd128_shift(input, shift, Simd128ShiftOpKind::I32x4ShrU)
    }

    #[inline]
    pub unsafe fn i64x2_shl(&self, input: V<Simd128>, shift: V<Word32>) -> V<Simd128> {
        self.base_reducer_stack.simd128_shift(input, shift, Simd128ShiftOpKind::I64x2Shl)
    }

    #[inline]
    pub unsafe fn i64x2_shr_s(&self, input: V<Simd128>, shift: V<Word32>) -> V<Simd128> {
        self.base_reducer_stack.simd128_shift(input, shift, Simd128ShiftOpKind::I64x2ShrS)
    }

    #[inline]
    pub unsafe fn i64x2_shr_u(&self, input: V<Simd128>, shift: V<Word32>) -> V<Simd128> {
        self.base_reducer_stack.simd128_shift(input, shift, Simd128ShiftOpKind::I64x2ShrU)
    }

    #[inline]
    pub unsafe fn i8x16_shl(&self, input: V<Simd128>, shift: V<Word32>) -> V<Simd128> {
        self.base_reducer_stack.simd128_shift(input, shift, Simd128ShiftOpKind::I8x16Shl)
    }

    #[inline]
    pub unsafe fn i8x16_shr_s(&self, input: V<Simd128>, shift: V<Word32>) -> V<Simd128> {
        self.base_reducer_stack.simd128_shift(input, shift, Simd128ShiftOpKind::I8x16ShrS)
    }

    #[inline]
    pub unsafe fn i8x16_shr_u(&self, input: V<Simd128>, shift: V<Word32>) -> V<Simd128> {
        self.base_reducer_stack.simd128_shift(input, shift, Simd128ShiftOpKind::I8x16ShrU)
    }

    #[inline]
    pub unsafe fn make_call_descriptor(&self, zone: Ptr<Zone>, return_type: MachineType) -> Ptr<CallDescriptor> {
        let builder = SignatureBuilder::<MachineSignature, MachineType>::new(zone, 1, 0);
        builder.add_return(return_type);
        Self::make_simple_call_descriptor(zone, builder.get())
    }

    #[inline]
    pub unsafe fn make_call_descriptor_with_4_parameter_type(
        &self,
        zone: Ptr<Zone>,
        return_type: MachineType,
        parameter_type: MachineType,
        parameter_type_2: MachineType,
        parameter_type_3: MachineType,
        parameter_type_4: MachineType,
    ) -> Ptr<CallDescriptor> {
        let builder = SignatureBuilder::<MachineSignature, MachineType>::new(zone, 1, 4);
        builder.add_return(return_type);
        builder.add_param(parameter_type);
        builder.add_param(parameter_type_2);
        builder.add_param(parameter_type_3);
        builder.add_param(parameter_type_4);
        Self::make_simple_call_descriptor(zone, builder.get())
    }

    #[inline]
    pub unsafe fn make_call_descriptor_with_3_parameter_type(
        &self,
        zone: Ptr<Zone>,
        return_type: MachineType,
        parameter_type: MachineType,
        parameter_type_2: MachineType,
        parameter_type_3: MachineType,
    ) -> Ptr<CallDescriptor> {
        let builder = SignatureBuilder::<MachineSignature, MachineType>::new(zone, 1, 3);
        builder.add_return(return_type);
        builder.add_param(parameter_type);
        builder.add_param(parameter_type_2);
        builder.add_param(parameter_type_3);
        Self::make_simple_call_descriptor(zone, builder.get())
    }

    #[inline]
    pub unsafe fn make_call_descriptor_with_2_parameter_type(
        &self,
        zone: Ptr<Zone>,
        return_type: MachineType,
        parameter_type: MachineType,
        parameter_type_2: MachineType,
    ) -> Ptr<CallDescriptor> {
        let builder = SignatureBuilder::<MachineSignature, MachineType>::new(zone, 1, 2);
        builder.add_return(return_type);
        builder.add_param(parameter_type);
        builder.add_param(parameter_type_2);
        Self::make_simple_call_descriptor(zone, builder.get())
    }

    #[inline]
    pub unsafe fn make_call_descriptor_with_parameter_type(
        &self,
        zone: Ptr<Zone>,
        return_type: MachineType,
        parameter_type: MachineType,
    ) -> Ptr<CallDescriptor> {
        let builder = SignatureBuilder::<MachineSignature, MachineType>::new(zone, 1, 1);
        builder.add_return(return_type);
        builder.add_param(parameter_type);
        Self::make_simple_call_descriptor(zone, builder.get())
    }

    #[inline]
    pub unsafe fn init(&self) {
        // We reset the graph since the StreamBuilder is meant to create a new
        // fresh graph.
        self.test.graph().reset();
        // We bind a block right at the start so that test can start emitting
        // operations without always needing to bind a block first.
        let start_block = self.new_block();
        self.bind(start_block);
    }
}

impl rt::Destroy for StreamBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut StreamBuilder) { StreamBuilder::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTestStream {
    pub constants: MapConstant,
    pub immediates: MapConstant,
    pub instructions: deque<Ptr<Instruction>>,
    pub instruction_blocks: Ptr<InstructionBlocks>,
    pub doubles: SetI32AllocatorI32,
    pub references: SetI32AllocatorI32,
    pub virtual_registers: MapI32U32,
    pub deoptimization_entries: deque<Ptr<FrameStateDescriptor>>,
}

impl TurboshaftInstructionSelectorTestStream {
    #[inline]
    pub unsafe fn size(&self) -> usize { self.instructions.size() }

    #[inline]
    pub unsafe fn index(&self, index: usize) -> Ptr<Instruction> {
        expect_lt!(
            index.p(),
            Ptr::to(&mut self.size()),
            c"index",
            c"size()",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.h",
            597
        );
        *self.instructions.index::<64>(index)
    }

    #[inline]
    pub unsafe fn block_at(&self, index: usize) -> Ptr<InstructionBlock> { *self.instruction_blocks.at_mut(index) }

    #[inline]
    pub unsafe fn is_double(&self, index: OpIndex) -> bool { self.is_double_i32(self.to_vreg_op_index(index)) }

    #[inline]
    pub unsafe fn is_reference(&self, index: OpIndex) -> bool { self.is_reference_i32(self.to_vreg_op_index(index)) }

    #[inline]
    pub unsafe fn to_float32(&self, operand: Ptr<InstructionOperand>) -> f32 { self.to_constant(operand).to_float32() }

    #[inline]
    pub unsafe fn to_int32(&self, operand: Ptr<InstructionOperand>) -> i32 { self.to_constant(operand).to_int32() }

    #[inline]
    pub unsafe fn to_vreg(&self, operand: Ptr<InstructionOperand>) -> i32 {
        if operand.is_constant() {
            return ConstantOperand::cast(operand).virtual_register();
        }
        expect_eq!(
            Ptr::to(&mut InstructionOperandKind::UNALLOCATED),
            Ptr::to(&mut operand.kind()),
            InstructionOperandKind,
            InstructionOperandKind,
            c"InstructionOperand::UNALLOCATED",
            c"operand->kind()",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.h",
            648
        );
        UnallocatedOperand::cast(operand).virtual_register()
    }

    #[inline]
    pub unsafe fn is_double_i32(&self, virtual_register: i32) -> bool {
        ne_tree_const_iterator(self.doubles.find::<__tree_node_2<i32>>(virtual_register.p()), self.doubles.end_2())
    }

    #[inline]
    pub unsafe fn is_reference_i32(&self, virtual_register: i32) -> bool {
        ne_tree_const_iterator(
            self.references.find::<__tree_node_2<i32>>(virtual_register.p()),
            self.references.end_2(),
        )
    }

    #[inline]
    pub unsafe fn to_constant(&self, operand: Ptr<InstructionOperand>) -> Constant {
        let i: MapConstIteratorConstant;
        if operand.is_constant() {
            i = self.constants.find(Ptr::to(&mut ConstantOperand::cast(operand).virtual_register()));
            expect_eq!(
                Ptr::to(&mut ConstantOperand::cast(operand).virtual_register()),
                i.arrow().first.p(),
                i32,
                i32,
                c"ConstantOperand::cast(operand)->virtual_register()",
                c"i->first",
                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.h",
                686
            );
            expect_false_2!(
                eq_tree_const_iterator(self.constants.end(), i),
                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.h",
                c"constants_.end() == i",
                687
            );
        } else {
            expect_eq!(
                Ptr::to(&mut InstructionOperandKind::IMMEDIATE),
                Ptr::to(&mut operand.kind()),
                InstructionOperandKind,
                InstructionOperandKind,
                c"InstructionOperand::IMMEDIATE",
                c"operand->kind()",
                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.h",
                689
            );
            let imm = ImmediateOperand::cast(operand);
            if matches!(imm.type_(), ImmediateType::INLINE_INT32) {
                rt::local!(v = Constant::construct(imm.inline_int32_value()));
                return *v;
            } else if matches!(imm.type_(), ImmediateType::INLINE_INT64) {
                return Constant::new(imm.inline_int64_value());
            }
            i = self.immediates.find(Ptr::to(&mut imm.indexed_value()));
            expect_eq!(
                Ptr::to(&mut imm.indexed_value()),
                i.arrow().first.p(),
                i32,
                i32,
                c"imm->indexed_value()",
                c"i->first",
                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.h",
                697
            );
            expect_false_2!(
                eq_tree_const_iterator(self.immediates.end(), i),
                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.h",
                c"immediates_.end() == i",
                698
            );
        }
        i.arrow().second
    }
}

impl rt::Destroy for TurboshaftInstructionSelectorTestStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut TurboshaftInstructionSelectorTestStream) {
        TurboshaftInstructionSelectorTestStream::destroy(&*this)
    }
}

impl TurboshaftInstructionSelectorTest {
    #[inline]
    pub unsafe fn set_up(&self) {
        {
            let mut t = rt::room!(AssemblerOptions);
            self.pipeline_data.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped({
                    let a = AssemblerOptions::default(self.isolate);
                    make_unique_pipeline_data(
                        self.zone_stats.p(),
                        TurboshaftPipelineKind::JS,
                        self.isolate,
                        Ptr::null(),
                        {
                            t = { a };
                            t.p()
                        },
                        NO_SOURCE_POSITION,
                    )
                })
                .0,
            ));
        }
        self.pipeline_data.initialize_graph_component(Ptr::null(), GraphOrigin::PureTurboshaft);
    }

    #[inline]
    pub unsafe fn tear_down(&self) { self.pipeline_data.reset::<(), (), (), ()>(Ptr::null()); }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<PipelineData> { self.pipeline_data.get() }
}

impl StreamBuilder {
    #[inline]
    pub unsafe fn destroy(&self) {
        AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::destroy(self);
    }
}

impl TurboshaftInstructionSelectorTestStream {
    #[inline]
    pub unsafe fn construct(&self) {
        self.constants.construct();
        self.immediates.construct();
        self.m().instructions = deque::<Ptr<Instruction>>::new();
        self.doubles.construct();
        self.references.construct();
        self.virtual_registers.construct();
        self.m().deoptimization_entries = deque::<Ptr<FrameStateDescriptor>>::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.deoptimization_entries.destroy::<64, 64>();
        self.virtual_registers.destroy_4();
        self.references.destroy_2();
        self.doubles.destroy_2();
        self.instructions.destroy::<64, 64>();
        self.immediates.destroy_3::<allocator<TreeNodeConstant>>();
        self.constants.destroy_3::<allocator<TreeNodeConstant>>();
    }
}

impl TurboshaftInstructionSelectorTest {
    #[inline]
    pub unsafe fn graph(&self) -> Ptr<Graph> { self.pipeline_data.graph() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftInstructionSelectorTest),
    pub delete: unsafe fn(*mut TurboshaftInstructionSelectorTest),
    pub set_up: unsafe fn(*mut TurboshaftInstructionSelectorTest),
    pub tear_down: unsafe fn(*mut TurboshaftInstructionSelectorTest),
    pub test_body: unsafe fn(*mut TurboshaftInstructionSelectorTest),
    pub setup: unsafe fn(*mut TurboshaftInstructionSelectorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftInstructionSelectorTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { (*p0).set_up() },
        tear_down: |p0| unsafe { (*p0).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTestWithParam<T> {
    pub base_turboshaft_instruction_selector_test: TurboshaftInstructionSelectorTest,
    pub base_with_param_interface: WithParamInterface<T>,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] TurboshaftInstructionSelectorTestWithParam<T>, base_turboshaft_instruction_selector_test: TurboshaftInstructionSelectorTest);

impl TurboshaftInstructionSelectorTestWithParam<MachineType> {
    #[inline]
    pub unsafe fn construct(&self) {
        TurboshaftInstructionSelectorTest::construct(self);
        *rt::base_after!(self.p(), TurboshaftInstructionSelectorTest, WithParamInterface<MachineType>).m() =
            WithParamInterface::<MachineType>::new();
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_MACHINE_TYPE_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_MACHINE_TYPE_VTABLE, 1));
    }
}

impl<T: Copy> TurboshaftInstructionSelectorTestWithParam<T> {
    #[inline]
    pub unsafe fn destroy(&self) {
        rt::base_after!(self.p(), TurboshaftInstructionSelectorTest, WithParamInterface<T>).destroy();
        TurboshaftInstructionSelectorTest::destroy(self);
    }
}

pub type TurboshaftInstructionSelectorChangeUint32ToUint64Test =
    TurboshaftInstructionSelectorTestWithParam<BinaryOperation>;

impl TurboshaftInstructionSelectorChangeUint32ToUint64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TurboshaftInstructionSelectorTest::construct(self);
        *rt::base_after!(self.p(), TurboshaftInstructionSelectorTest, WithParamInterface<BinaryOperation>).m() =
            WithParamInterface::<BinaryOperation>::new();
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_BINARY_OPERATION_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_BINARY_OPERATION_VTABLE, 1));
    }
}

pub type TurboshaftInstructionSelectorChangeInt32ToInt64Test =
    TurboshaftInstructionSelectorTestWithParam<LoadWithToInt64Extension>;

impl TurboshaftInstructionSelectorChangeInt32ToInt64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TurboshaftInstructionSelectorTest::construct(self);
        *rt::base_after!(self.p(), TurboshaftInstructionSelectorTest, WithParamInterface<LoadWithToInt64Extension>)
            .m() = WithParamInterface::<LoadWithToInt64Extension>::new();
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_LOAD_WITH_TO_INT64_EXTENSION_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(
            TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_LOAD_WITH_TO_INT64_EXTENSION_VTABLE,
            1
        ));
    }
}

pub type TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test =
    TurboshaftInstructionSelectorTestWithParam<MachInst2>;

impl TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TurboshaftInstructionSelectorTest::construct(self);
        *rt::base_after!(self.p(), TurboshaftInstructionSelectorTest, WithParamInterface<MachInst2>).m() =
            WithParamInterface::<MachInst2>::new();
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_MACH_INST2_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_MACH_INST2_VTABLE, 1));
    }
}

pub type TurboshaftInstructionSelectorMemoryAccessTest = TurboshaftInstructionSelectorTestWithParam<MemoryAccess>;

impl TurboshaftInstructionSelectorMemoryAccessTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TurboshaftInstructionSelectorTest::construct(self);
        *rt::base_after!(self.p(), TurboshaftInstructionSelectorTest, WithParamInterface<MemoryAccess>).m() =
            WithParamInterface::<MemoryAccess>::new();
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_MEMORY_ACCESS_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_MEMORY_ACCESS_VTABLE, 1));
    }
}

pub type TurboshaftInstructionSelectorAddSub128Test = TurboshaftInstructionSelectorTestWithParam<AddOrSub128>;

impl TurboshaftInstructionSelectorAddSub128Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TurboshaftInstructionSelectorTest::construct(self);
        *rt::base_after!(self.p(), TurboshaftInstructionSelectorTest, WithParamInterface<AddOrSub128>).m() =
            WithParamInterface::<AddOrSub128>::new();
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_ADD_OR_SUB128_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_ADD_OR_SUB128_VTABLE, 1));
    }
}

pub type TurboshaftInstructionSelectorSIMDArchShuffleTest = TurboshaftInstructionSelectorTestWithParam<ArchShuffle>;

impl TurboshaftInstructionSelectorSIMDArchShuffleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TurboshaftInstructionSelectorTest::construct(self);
        *rt::base_after!(self.p(), TurboshaftInstructionSelectorTest, WithParamInterface<ArchShuffle>).m() =
            WithParamInterface::<ArchShuffle>::new();
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_ARCH_SHUFFLE_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_ARCH_SHUFFLE_VTABLE, 1));
    }
}

pub type TurboshaftInstructionSelectorBranchIfOverflowTest =
    TurboshaftInstructionSelectorTestWithParam<OverflowBinopOp>;

impl TurboshaftInstructionSelectorBranchIfOverflowTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TurboshaftInstructionSelectorTest::construct(self);
        *rt::base_after!(self.p(), TurboshaftInstructionSelectorTest, WithParamInterface<OverflowBinopOp>).m() =
            WithParamInterface::<OverflowBinopOp>::new();
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_OVERFLOW_BINOP_OP_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_OVERFLOW_BINOP_OP_VTABLE, 1));
    }
}

pub type TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest =
    TurboshaftInstructionSelectorTestWithParam<ShuffleWithZeroInput>;

impl TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TurboshaftInstructionSelectorTest::construct(self);
        *rt::base_after!(self.p(), TurboshaftInstructionSelectorTest, WithParamInterface<ShuffleWithZeroInput>).m() =
            WithParamInterface::<ShuffleWithZeroInput>::new();
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_SHUFFLE_WITH_ZERO_INPUT_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_SHUFFLE_WITH_ZERO_INPUT_VTABLE, 1));
    }
}

pub type TurboshaftInstructionSelectorSIMDSwizzleConstantTest =
    TurboshaftInstructionSelectorTestWithParam<SwizzleConstants>;

impl TurboshaftInstructionSelectorSIMDSwizzleConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TurboshaftInstructionSelectorTest::construct(self);
        *rt::base_after!(self.p(), TurboshaftInstructionSelectorTest, WithParamInterface<SwizzleConstants>).m() =
            WithParamInterface::<SwizzleConstants>::new();
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_SWIZZLE_CONSTANTS_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_SWIZZLE_CONSTANTS_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTestWithParamVtable<T> {
    pub destroy: unsafe fn(*mut TurboshaftInstructionSelectorTestWithParam<T>),
    pub delete: unsafe fn(*mut TurboshaftInstructionSelectorTestWithParam<T>),
    pub set_up: unsafe fn(*mut TurboshaftInstructionSelectorTestWithParam<T>),
    pub tear_down: unsafe fn(*mut TurboshaftInstructionSelectorTestWithParam<T>),
    pub test_body: unsafe fn(*mut TurboshaftInstructionSelectorTestWithParam<T>),
    pub setup: unsafe fn(*mut TurboshaftInstructionSelectorTestWithParam<T>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<T>,
}

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_MACHINE_TYPE_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorTestWithParamVtable<MachineType>>,
    rt::VTable<WithParamInterfaceVtable<MachineType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TurboshaftInstructionSelectorTestWithParamVtable::<MachineType> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            _of: PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TurboshaftInstructionSelectorTestWithParam<MachineType>, base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<MachineType> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TurboshaftInstructionSelectorTestWithParam<MachineType>, base_with_param_interface))
                    .cast::<TurboshaftInstructionSelectorTestWithParam<MachineType>>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TurboshaftInstructionSelectorTestWithParam<MachineType>, base_with_param_interface))
                    .cast::<TurboshaftInstructionSelectorTestWithParam<MachineType>>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            TurboshaftInstructionSelectorTestWithParam<MachineType>,
                            base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub type TurboshaftInstructionSelectorChangeUint32ToUint64TestVtable =
    TurboshaftInstructionSelectorTestWithParamVtable<BinaryOperation>;

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_BINARY_OPERATION_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorChangeUint32ToUint64TestVtable>,
    rt::VTable<WithParamInterfaceVtable<BinaryOperation>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TurboshaftInstructionSelectorChangeUint32ToUint64TestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            _of: PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TurboshaftInstructionSelectorChangeUint32ToUint64Test, base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<BinaryOperation> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TurboshaftInstructionSelectorChangeUint32ToUint64Test, base_with_param_interface))
                    .cast::<TurboshaftInstructionSelectorChangeUint32ToUint64Test>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TurboshaftInstructionSelectorChangeUint32ToUint64Test, base_with_param_interface))
                    .cast::<TurboshaftInstructionSelectorChangeUint32ToUint64Test>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            TurboshaftInstructionSelectorChangeUint32ToUint64Test,
                            base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub type TurboshaftInstructionSelectorChangeInt32ToInt64TestVtable =
    TurboshaftInstructionSelectorTestWithParamVtable<LoadWithToInt64Extension>;

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_LOAD_WITH_TO_INT64_EXTENSION_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorChangeInt32ToInt64TestVtable>,
    rt::VTable<WithParamInterfaceVtable<LoadWithToInt64Extension>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TurboshaftInstructionSelectorChangeInt32ToInt64TestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            _of: PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TurboshaftInstructionSelectorChangeInt32ToInt64Test, base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<LoadWithToInt64Extension> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TurboshaftInstructionSelectorChangeInt32ToInt64Test, base_with_param_interface))
                    .cast::<TurboshaftInstructionSelectorChangeInt32ToInt64Test>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TurboshaftInstructionSelectorChangeInt32ToInt64Test, base_with_param_interface))
                    .cast::<TurboshaftInstructionSelectorChangeInt32ToInt64Test>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(TurboshaftInstructionSelectorChangeInt32ToInt64Test, base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub type TurboshaftInstructionSelectorElidedChangeUint32ToUint64TestVtable =
    TurboshaftInstructionSelectorTestWithParamVtable<MachInst2>;

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_MACH_INST2_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorElidedChangeUint32ToUint64TestVtable>,
    rt::VTable<WithParamInterfaceVtable<MachInst2>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TurboshaftInstructionSelectorElidedChangeUint32ToUint64TestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            _of: PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
            base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<MachInst2> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
                        base_with_param_interface
                    ))
                    .cast::<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
                        base_with_param_interface
                    ))
                    .cast::<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
                            base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub type TurboshaftInstructionSelectorMemoryAccessTestVtable =
    TurboshaftInstructionSelectorTestWithParamVtable<MemoryAccess>;

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_MEMORY_ACCESS_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorMemoryAccessTestVtable>,
    rt::VTable<WithParamInterfaceVtable<MemoryAccess>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TurboshaftInstructionSelectorMemoryAccessTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            _of: PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TurboshaftInstructionSelectorMemoryAccessTest, base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<MemoryAccess> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TurboshaftInstructionSelectorMemoryAccessTest, base_with_param_interface))
                    .cast::<TurboshaftInstructionSelectorMemoryAccessTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TurboshaftInstructionSelectorMemoryAccessTest, base_with_param_interface))
                    .cast::<TurboshaftInstructionSelectorMemoryAccessTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(TurboshaftInstructionSelectorMemoryAccessTest, base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub type TurboshaftInstructionSelectorAddSub128TestVtable =
    TurboshaftInstructionSelectorTestWithParamVtable<AddOrSub128>;

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_ADD_OR_SUB128_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorAddSub128TestVtable>,
    rt::VTable<WithParamInterfaceVtable<AddOrSub128>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TurboshaftInstructionSelectorAddSub128TestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            _of: PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TurboshaftInstructionSelectorAddSub128Test, base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<AddOrSub128> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TurboshaftInstructionSelectorAddSub128Test, base_with_param_interface))
                    .cast::<TurboshaftInstructionSelectorAddSub128Test>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TurboshaftInstructionSelectorAddSub128Test, base_with_param_interface))
                    .cast::<TurboshaftInstructionSelectorAddSub128Test>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(TurboshaftInstructionSelectorAddSub128Test, base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub type TurboshaftInstructionSelectorSIMDArchShuffleTestVtable =
    TurboshaftInstructionSelectorTestWithParamVtable<ArchShuffle>;

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_ARCH_SHUFFLE_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorSIMDArchShuffleTestVtable>,
    rt::VTable<WithParamInterfaceVtable<ArchShuffle>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TurboshaftInstructionSelectorSIMDArchShuffleTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            _of: PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TurboshaftInstructionSelectorSIMDArchShuffleTest, base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<ArchShuffle> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TurboshaftInstructionSelectorSIMDArchShuffleTest, base_with_param_interface))
                    .cast::<TurboshaftInstructionSelectorSIMDArchShuffleTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TurboshaftInstructionSelectorSIMDArchShuffleTest, base_with_param_interface))
                    .cast::<TurboshaftInstructionSelectorSIMDArchShuffleTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(TurboshaftInstructionSelectorSIMDArchShuffleTest, base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub type TurboshaftInstructionSelectorBranchIfOverflowTestVtable =
    TurboshaftInstructionSelectorTestWithParamVtable<OverflowBinopOp>;

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_OVERFLOW_BINOP_OP_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorBranchIfOverflowTestVtable>,
    rt::VTable<WithParamInterfaceVtable<OverflowBinopOp>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TurboshaftInstructionSelectorBranchIfOverflowTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            _of: PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TurboshaftInstructionSelectorBranchIfOverflowTest, base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<OverflowBinopOp> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TurboshaftInstructionSelectorBranchIfOverflowTest, base_with_param_interface))
                    .cast::<TurboshaftInstructionSelectorBranchIfOverflowTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TurboshaftInstructionSelectorBranchIfOverflowTest, base_with_param_interface))
                    .cast::<TurboshaftInstructionSelectorBranchIfOverflowTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(TurboshaftInstructionSelectorBranchIfOverflowTest, base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub type TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTestVtable =
    TurboshaftInstructionSelectorTestWithParamVtable<ShuffleWithZeroInput>;

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_SHUFFLE_WITH_ZERO_INPUT_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTestVtable>,
    rt::VTable<WithParamInterfaceVtable<ShuffleWithZeroInput>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            _of: PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
            base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<ShuffleWithZeroInput> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
                        base_with_param_interface
                    ))
                    .cast::<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
                        base_with_param_interface
                    ))
                    .cast::<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
                            base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub type TurboshaftInstructionSelectorSIMDSwizzleConstantTestVtable =
    TurboshaftInstructionSelectorTestWithParamVtable<SwizzleConstants>;

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_SWIZZLE_CONSTANTS_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorSIMDSwizzleConstantTestVtable>,
    rt::VTable<WithParamInterfaceVtable<SwizzleConstants>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TurboshaftInstructionSelectorSIMDSwizzleConstantTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            _of: PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TurboshaftInstructionSelectorSIMDSwizzleConstantTest, base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<SwizzleConstants> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TurboshaftInstructionSelectorSIMDSwizzleConstantTest, base_with_param_interface))
                    .cast::<TurboshaftInstructionSelectorSIMDSwizzleConstantTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TurboshaftInstructionSelectorSIMDSwizzleConstantTest, base_with_param_interface))
                    .cast::<TurboshaftInstructionSelectorSIMDSwizzleConstantTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            TurboshaftInstructionSelectorSIMDSwizzleConstantTest,
                            base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

impl TurboshaftInstructionSelectorTest {
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_VTABLE));
        self.zone_stats.construct(self.zone().allocator());
        self.rng.construct_with_seed(V8_FLAGS.random_seed.to_value() as isize);
        self.m().isolate = TestWithNativeContext::isolate(self);
        self.m().pipeline_data = unique_ptr::<PipelineData, default_delete<PipelineData>>::new();
    }

    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_VTABLE));
        self.pipeline_data.destroy::<(), (), (), ()>();
        self.zone_stats.destroy();
        TestWithNativeContextAndZone::destroy(self);
    }
}

impl StreamBuilder {
    pub unsafe fn build_cpu_feature_set(
        &self,
        ret: Ptr<TurboshaftInstructionSelectorTestStream>,
        features: CpuFeatureSet,
        mode: StreamBuilderMode,
        source_position_mode: SourcePositionMode,
        scheduling_mode: EnableScheduling,
    ) {
        if V8_FLAGS.trace_turbo.to_value() {
            rt::object!(t = StdoutStream::construct());
            print_graph(
                shl::<_, 43>(t, Ptr::new(rt::literal(b"=== Graph before instruction selection ===\0")))
                    .cast::<ostream>()
                    .shl(Some(endl_plain)),
                self.output_graph(),
            );
        }
        let node_count = self.output_graph().number_of_operations_for_debugging() as usize;
        expect_ne_5!(
            Ptr::to(&mut 0),
            node_count.p(),
            c"node_count",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            38
        );
        let mut linkage = Linkage::new(self.call_descriptor());
        let graph = self.output_graph();
        // Compute special RPO order....
        rt::scoped!(
            TurboshaftSpecialRPONumberer,
            numberer = TurboshaftSpecialRPONumberer::new(graph, self.test.zone())
        );
        rt::local!(ZoneVector<u32>, schedule = numberer.compute_special_rpo());
        graph.reorder_blocks(vector_of(schedule));
        // Determine deferred blocks.
        propagate_deferred(graph);
        // Initialize an instruction sequence.
        let instruction_blocks = InstructionSequence::instruction_blocks_for_graph(self.test.zone(), graph);
        let is_wasm = self.call_descriptor().is_any_wasm_function_call();
        rt::object!(
            sequence = InstructionSequence::construct(
                if is_wasm { Ptr::null() } else { TestWithNativeContext::isolate(&*self.test) },
                self.test.zone(),
                instruction_blocks
            )
        );
        let mut tick_counter = TickCounter::new();
        let mut max_unoptimized_frame_height: usize = 0;
        let mut max_pushed_argument_count: usize = 0;
        rt::object!(
            selector = InstructionSelector::for_turboshaft(
                self.test.zone(),
                graph.op_id_count() as usize,
                linkage.p(),
                sequence,
                graph,
                Ptr::null(),
                EnableSwitchJumpTable::EnableSwitchJumpTable,
                tick_counter.p(),
                Ptr::null(),
                max_unoptimized_frame_height.p(),
                max_pushed_argument_count.p(),
                source_position_mode,
                features,
                scheduling_mode,
                if is_wasm {
                    EnableRootsRelativeAddressing::DisableRootsRelativeAddressing
                } else {
                    EnableRootsRelativeAddressing::EnableRootsRelativeAddressing
                },
                EnableTraceTurboJson::DisableTraceTurboJson,
                EnsureDeterministicNan::NoDeterministicNan
            )
        );
        selector.select_instructions();
        if V8_FLAGS.trace_turbo.to_value() {
            rt::object!(t = StdoutStream::construct());
            print_instruction_sequence(
                shl::<_, 50>(t, Ptr::new(rt::literal(b"=== Code sequence after instruction selection ===\0")))
                    .cast::<ostream>()
                    .shl(Some(endl_plain)),
                sequence,
            );
        }
        ret.construct();
        let _s = rt::guard(ret);
        {
            rt::object!(MapI32U32, t = selector.get_virtual_registers_for_testing());
            ret.virtual_registers.assign::<()>(t);
        }
        ret.m().instruction_blocks = instruction_blocks;
        // Map virtual registers.
        for instr in rt::values(sequence.begin(), sequence.end()) {
            if instr.opcode() < 0 {
                continue;
            }
            if matches!(mode, StreamBuilderMode::TargetInstructions) {
                match instr.arch_opcode() {
                    ArchOpcode::X64F64x2PromoteLowF32x4 => {}
                    ArchOpcode::X64Movb => {}
                    ArchOpcode::X64Movdqu => {}
                    ArchOpcode::X64Movl => {}
                    ArchOpcode::X64Movq => {}
                    ArchOpcode::X64Movsd => {}
                    ArchOpcode::X64Movss => {}
                    ArchOpcode::X64Movsh => {}
                    ArchOpcode::X64Movsxbl => {}
                    ArchOpcode::X64Movsxbq => {}
                    ArchOpcode::X64Movsxlq => {}
                    ArchOpcode::X64Movsxwl => {}
                    ArchOpcode::X64Movsxwq => {}
                    ArchOpcode::X64Movw => {}
                    ArchOpcode::X64Movzxbl => {}
                    ArchOpcode::X64Movzxbq => {}
                    ArchOpcode::X64Movzxwl => {}
                    ArchOpcode::X64Movzxwq => {}
                    ArchOpcode::X64Pextrb => {}
                    ArchOpcode::X64Pextrw => {}
                    ArchOpcode::X64Pinsrb => {}
                    ArchOpcode::X64Pinsrd => {}
                    ArchOpcode::X64Pinsrq => {}
                    ArchOpcode::X64Pinsrw => {}
                    ArchOpcode::X64S128Load16Splat => {}
                    ArchOpcode::X64S128Load16x4S => {}
                    ArchOpcode::X64S128Load16x4U => {}
                    ArchOpcode::X64S128Load32Splat => {}
                    ArchOpcode::X64S128Load32x2S => {}
                    ArchOpcode::X64S128Load32x2U => {}
                    ArchOpcode::X64S128Load64Splat => {}
                    ArchOpcode::X64S128Load8Splat => {}
                    ArchOpcode::X64S128Load8x8S => {}
                    ArchOpcode::X64S128Load8x8U => {}
                    ArchOpcode::X64S128Store32Lane => {}
                    ArchOpcode::X64S128Store64Lane => {}
                    ArchOpcode::X64Word64AtomicStoreWord64 => {}
                    ArchOpcode::X64Word64AtomicAddUint64 => {}
                    ArchOpcode::X64Word64AtomicSubUint64 => {}
                    ArchOpcode::X64Word64AtomicAndUint64 => {}
                    ArchOpcode::X64Word64AtomicOrUint64 => {}
                    ArchOpcode::X64Word64AtomicXorUint64 => {}
                    ArchOpcode::X64Word64AtomicExchangeUint64 => {}
                    ArchOpcode::X64Word64AtomicCompareExchangeUint64 => {}
                    ArchOpcode::X64Movdqu256 => {}
                    ArchOpcode::X64MovqDecompressTaggedSigned => {}
                    ArchOpcode::X64MovqDecompressTagged => {}
                    ArchOpcode::X64MovqCompressTagged => {}
                    ArchOpcode::X64MovqDecompressProtected => {}
                    ArchOpcode::X64S256Load8Splat => {}
                    ArchOpcode::X64S256Load16Splat => {}
                    ArchOpcode::X64S256Load32Splat => {}
                    ArchOpcode::X64S256Load64Splat => {}
                    ArchOpcode::X64S256Load8x16S => {}
                    ArchOpcode::X64S256Load8x16U => {}
                    ArchOpcode::X64S256Load8x8U => {}
                    ArchOpcode::X64S256Load16x8S => {}
                    ArchOpcode::X64S256Load16x8U => {}
                    ArchOpcode::X64S256Load32x4S => {}
                    ArchOpcode::X64S256Load32x4U => {}
                    ArchOpcode::SSEFloat32Add => {}
                    ArchOpcode::SSEFloat32Sub => {}
                    ArchOpcode::SSEFloat32Mul => {}
                    ArchOpcode::SSEFloat32Div => {}
                    ArchOpcode::SSEFloat64Add => {}
                    ArchOpcode::SSEFloat64Sub => {}
                    ArchOpcode::SSEFloat64Mul => {}
                    ArchOpcode::SSEFloat64Div => {}
                    ArchOpcode::AVXFloat32Add => {}
                    ArchOpcode::AVXFloat32Sub => {}
                    ArchOpcode::AVXFloat32Mul => {}
                    ArchOpcode::AVXFloat32Div => {}
                    ArchOpcode::AVXFloat64Add => {}
                    ArchOpcode::AVXFloat64Sub => {}
                    ArchOpcode::AVXFloat64Mul => {}
                    ArchOpcode::AVXFloat64Div => {}
                    ArchOpcode::X64Add => {}
                    ArchOpcode::X64Add64_3 => {}
                    ArchOpcode::X64Add128 => {}
                    ArchOpcode::X64Add32 => {}
                    ArchOpcode::X64Sub128 => {}
                    ArchOpcode::X64And => {}
                    ArchOpcode::X64And32 => {}
                    ArchOpcode::X64Cmp => {}
                    ArchOpcode::X64Cmp32 => {}
                    ArchOpcode::X64Cmp16 => {}
                    ArchOpcode::X64Cmp8 => {}
                    ArchOpcode::X64Cmp32Any => {}
                    ArchOpcode::X64Test => {}
                    ArchOpcode::X64Test32 => {}
                    ArchOpcode::X64Test16 => {}
                    ArchOpcode::X64Test8 => {}
                    ArchOpcode::X64Or => {}
                    ArchOpcode::X64Or32 => {}
                    ArchOpcode::X64Xor => {}
                    ArchOpcode::X64Xor32 => {}
                    ArchOpcode::X64Sub => {}
                    ArchOpcode::X64Sub32 => {}
                    ArchOpcode::X64Imul => {}
                    ArchOpcode::X64ImulWide => {}
                    ArchOpcode::X64UmulWide => {}
                    ArchOpcode::X64Imul32 => {}
                    ArchOpcode::X64ImulHigh32 => {}
                    ArchOpcode::X64UmulHigh32 => {}
                    ArchOpcode::X64Idiv => {}
                    ArchOpcode::X64Idiv32 => {}
                    ArchOpcode::X64Udiv => {}
                    ArchOpcode::X64Udiv32 => {}
                    ArchOpcode::X64Not => {}
                    ArchOpcode::X64Not32 => {}
                    ArchOpcode::X64Neg => {}
                    ArchOpcode::X64Neg32 => {}
                    ArchOpcode::X64Shl => {}
                    ArchOpcode::X64Shl32 => {}
                    ArchOpcode::X64Shr => {}
                    ArchOpcode::X64Shr32 => {}
                    ArchOpcode::X64Sar => {}
                    ArchOpcode::X64Sar32 => {}
                    ArchOpcode::X64Rol => {}
                    ArchOpcode::X64Rol32 => {}
                    ArchOpcode::X64Ror => {}
                    ArchOpcode::X64Ror32 => {}
                    ArchOpcode::X64Lzcnt => {}
                    ArchOpcode::X64Lzcnt32 => {}
                    ArchOpcode::X64Tzcnt => {}
                    ArchOpcode::X64Tzcnt32 => {}
                    ArchOpcode::X64Popcnt => {}
                    ArchOpcode::X64Popcnt32 => {}
                    ArchOpcode::X64Bswap => {}
                    ArchOpcode::X64Bswap32 => {}
                    ArchOpcode::X64MFence => {}
                    ArchOpcode::X64LFence => {}
                    ArchOpcode::SSEFloat32Cmp => {}
                    ArchOpcode::SSEFloat32Sqrt => {}
                    ArchOpcode::SSEFloat32ToFloat64 => {}
                    ArchOpcode::SSEFloat32ToInt32 => {}
                    ArchOpcode::SSEFloat32ToUint32 => {}
                    ArchOpcode::SSEFloat32Round => {}
                    ArchOpcode::SSEFloat64Cmp => {}
                    ArchOpcode::SSEFloat64Mod => {}
                    ArchOpcode::SSEFloat64Sqrt => {}
                    ArchOpcode::SSEFloat64Round => {}
                    ArchOpcode::SSEFloat32Max => {}
                    ArchOpcode::SSEFloat64Max => {}
                    ArchOpcode::SSEFloat32Min => {}
                    ArchOpcode::SSEFloat64Min => {}
                    ArchOpcode::SSEFloat64ToFloat32 => {}
                    ArchOpcode::SSEFloat64ToFloat16RawBits => {}
                    ArchOpcode::SSEFloat16RawBitsToFloat64 => {}
                    ArchOpcode::SSEFloat64ToInt32 => {}
                    ArchOpcode::SSEFloat64ToUint32 => {}
                    ArchOpcode::SSEFloat32ToInt64 => {}
                    ArchOpcode::SSEFloat64ToInt64 => {}
                    ArchOpcode::SSEFloat32ToUint64 => {}
                    ArchOpcode::SSEFloat64ToUint64 => {}
                    ArchOpcode::SSEInt32ToFloat64 => {}
                    ArchOpcode::SSEInt32ToFloat32 => {}
                    ArchOpcode::SSEInt64ToFloat32 => {}
                    ArchOpcode::SSEInt64ToFloat64 => {}
                    ArchOpcode::SSEUint64ToFloat32 => {}
                    ArchOpcode::SSEUint64ToFloat64 => {}
                    ArchOpcode::SSEUint32ToFloat64 => {}
                    ArchOpcode::SSEUint32ToFloat32 => {}
                    ArchOpcode::SSEFloat64ExtractLowWord32 => {}
                    ArchOpcode::SSEFloat64ExtractHighWord32 => {}
                    ArchOpcode::SSEFloat64InsertLowWord32 => {}
                    ArchOpcode::SSEFloat64InsertHighWord32 => {}
                    ArchOpcode::SSEFloat64LoadLowWord32 => {}
                    ArchOpcode::SSEFloat64SilenceNaN => {}
                    ArchOpcode::AVXFloat32Cmp => {}
                    ArchOpcode::AVXFloat64Cmp => {}
                    ArchOpcode::X64Float64Abs => {}
                    ArchOpcode::X64Float64Neg => {}
                    ArchOpcode::X64Float32Abs => {}
                    ArchOpcode::X64Float32Neg => {}
                    ArchOpcode::X64MovqStoreTrustedPointer => {}
                    ArchOpcode::X64MovqEncodeSandboxedPointer => {}
                    ArchOpcode::X64MovqDecodeSandboxedPointer => {}
                    ArchOpcode::X64BitcastFI => {}
                    ArchOpcode::X64BitcastDL => {}
                    ArchOpcode::X64BitcastIF => {}
                    ArchOpcode::X64BitcastLD => {}
                    ArchOpcode::X64Lea32 => {}
                    ArchOpcode::X64Lea => {}
                    ArchOpcode::X64Dec32 => {}
                    ArchOpcode::X64Inc32 => {}
                    ArchOpcode::X64Push => {}
                    ArchOpcode::X64Poke => {}
                    ArchOpcode::X64Peek => {}
                    ArchOpcode::X64Cvttps2dq => {}
                    ArchOpcode::X64Cvttpd2dq => {}
                    ArchOpcode::X64I32x4TruncF64x2UZero => {}
                    ArchOpcode::X64I32x4TruncF32x4U => {}
                    ArchOpcode::X64I32x8TruncF32x8U => {}
                    ArchOpcode::X64FSplat => {}
                    ArchOpcode::X64FExtractLane => {}
                    ArchOpcode::X64FReplaceLane => {}
                    ArchOpcode::X64FAbs => {}
                    ArchOpcode::X64FNeg => {}
                    ArchOpcode::X64FSqrt => {}
                    ArchOpcode::X64FAdd => {}
                    ArchOpcode::X64FSub => {}
                    ArchOpcode::X64FMul => {}
                    ArchOpcode::X64FDiv => {}
                    ArchOpcode::X64FMin => {}
                    ArchOpcode::X64FMax => {}
                    ArchOpcode::X64FEq => {}
                    ArchOpcode::X64FNe => {}
                    ArchOpcode::X64FLt => {}
                    ArchOpcode::X64FLe => {}
                    ArchOpcode::X64F64x2Qfma => {}
                    ArchOpcode::X64F64x2Qfms => {}
                    ArchOpcode::X64Minpd => {}
                    ArchOpcode::X64Maxpd => {}
                    ArchOpcode::X64F64x2Round => {}
                    ArchOpcode::X64F64x2ConvertLowI32x4S => {}
                    ArchOpcode::X64F64x2ConvertLowI32x4U => {}
                    ArchOpcode::X64F32x4SConvertI32x4 => {}
                    ArchOpcode::X64F32x8SConvertI32x8 => {}
                    ArchOpcode::X64F32x4UConvertI32x4 => {}
                    ArchOpcode::X64F32x8UConvertI32x8 => {}
                    ArchOpcode::X64F32x4Qfma => {}
                    ArchOpcode::X64F32x4Qfms => {}
                    ArchOpcode::X64Minps => {}
                    ArchOpcode::X64Maxps => {}
                    ArchOpcode::X64F32x4Round => {}
                    ArchOpcode::X64F32x4DemoteF64x2Zero => {}
                    ArchOpcode::X64F16x8Round => {}
                    ArchOpcode::X64I16x8SConvertF16x8 => {}
                    ArchOpcode::X64I16x8UConvertF16x8 => {}
                    ArchOpcode::X64F16x8SConvertI16x8 => {}
                    ArchOpcode::X64F16x8UConvertI16x8 => {}
                    ArchOpcode::X64F16x8DemoteF32x4Zero => {}
                    ArchOpcode::X64F16x8DemoteF64x2Zero => {}
                    ArchOpcode::X64F32x4PromoteLowF16x8 => {}
                    ArchOpcode::X64F16x8Qfma => {}
                    ArchOpcode::X64F16x8Qfms => {}
                    ArchOpcode::X64Minph => {}
                    ArchOpcode::X64Maxph => {}
                    ArchOpcode::X64ISplat => {}
                    ArchOpcode::X64IExtractLane => {}
                    ArchOpcode::X64IAbs => {}
                    ArchOpcode::X64INeg => {}
                    ArchOpcode::X64IBitMask => {}
                    ArchOpcode::X64IShl => {}
                    ArchOpcode::X64IShrS => {}
                    ArchOpcode::X64IAdd => {}
                    ArchOpcode::X64ISub => {}
                    ArchOpcode::X64IMul => {}
                    ArchOpcode::X64IEq => {}
                    ArchOpcode::X64IGtS => {}
                    ArchOpcode::X64IGeS => {}
                    ArchOpcode::X64INe => {}
                    ArchOpcode::X64IShrU => {}
                    ArchOpcode::X64I64x2ExtMulLowI32x4S => {}
                    ArchOpcode::X64I64x2ExtMulHighI32x4S => {}
                    ArchOpcode::X64I64x2ExtMulLowI32x4U => {}
                    ArchOpcode::X64I64x2ExtMulHighI32x4U => {}
                    ArchOpcode::X64I64x2ExtMulEvenI32x4S => {}
                    ArchOpcode::X64I64x2ExtMulEvenI32x4U => {}
                    ArchOpcode::X64I64x2SConvertI32x4Low => {}
                    ArchOpcode::X64I64x2SConvertI32x4High => {}
                    ArchOpcode::X64I64x4SConvertI32x4 => {}
                    ArchOpcode::X64I64x2UConvertI32x4Low => {}
                    ArchOpcode::X64I64x2UConvertI32x4High => {}
                    ArchOpcode::X64I64x4UConvertI32x4 => {}
                    ArchOpcode::X64I32x4SConvertF32x4 => {}
                    ArchOpcode::X64I32x8SConvertF32x8 => {}
                    ArchOpcode::X64I32x4SConvertI16x8Low => {}
                    ArchOpcode::X64I32x4SConvertI16x8High => {}
                    ArchOpcode::X64I32x8SConvertI16x8 => {}
                    ArchOpcode::X64IMinS => {}
                    ArchOpcode::X64IMaxS => {}
                    ArchOpcode::X64I32x4UConvertF32x4 => {}
                    ArchOpcode::X64I32x8UConvertF32x8 => {}
                    ArchOpcode::X64I32x4UConvertI16x8Low => {}
                    ArchOpcode::X64I32x4UConvertI16x8High => {}
                    ArchOpcode::X64I32x8UConvertI16x8 => {}
                    ArchOpcode::X64IMinU => {}
                    ArchOpcode::X64IMaxU => {}
                    ArchOpcode::X64IGtU => {}
                    ArchOpcode::X64IGeU => {}
                    ArchOpcode::X64I32x4DotI16x8S => {}
                    ArchOpcode::X64I32x8DotI16x16S => {}
                    ArchOpcode::X64I32x4DotI8x16I7x16AddS => {}
                    ArchOpcode::X64I32x4ExtMulLowI16x8S => {}
                    ArchOpcode::X64I32x4ExtMulHighI16x8S => {}
                    ArchOpcode::X64I32x4ExtMulLowI16x8U => {}
                    ArchOpcode::X64I32x4ExtMulHighI16x8U => {}
                    ArchOpcode::X64I32x4ExtAddPairwiseI16x8S => {}
                    ArchOpcode::X64I32x8ExtAddPairwiseI16x16S => {}
                    ArchOpcode::X64I32x4ExtAddPairwiseI16x8U => {}
                    ArchOpcode::X64I32x8ExtAddPairwiseI16x16U => {}
                    ArchOpcode::X64I32x4TruncSatF64x2SZero => {}
                    ArchOpcode::X64I32x4TruncSatF64x2UZero => {}
                    ArchOpcode::X64I32X4ShiftZeroExtendI8x16 => {}
                    ArchOpcode::X64IExtractLaneS => {}
                    ArchOpcode::X64I16x8SConvertI8x16Low => {}
                    ArchOpcode::X64I16x8SConvertI8x16High => {}
                    ArchOpcode::X64I16x16SConvertI8x16 => {}
                    ArchOpcode::X64I16x8SConvertI32x4 => {}
                    ArchOpcode::X64I16x16SConvertI32x8 => {}
                    ArchOpcode::X64IAddSatS => {}
                    ArchOpcode::X64ISubSatS => {}
                    ArchOpcode::X64I16x8UConvertI8x16Low => {}
                    ArchOpcode::X64I16x8UConvertI8x16High => {}
                    ArchOpcode::X64I16x16UConvertI8x16 => {}
                    ArchOpcode::X64I16x8UConvertI32x4 => {}
                    ArchOpcode::X64I16x16UConvertI32x8 => {}
                    ArchOpcode::X64IAddSatU => {}
                    ArchOpcode::X64ISubSatU => {}
                    ArchOpcode::X64IRoundingAverageU => {}
                    ArchOpcode::X64I16x8ExtMulLowI8x16S => {}
                    ArchOpcode::X64I16x8ExtMulHighI8x16S => {}
                    ArchOpcode::X64I16x8ExtMulLowI8x16U => {}
                    ArchOpcode::X64I16x8ExtMulHighI8x16U => {}
                    ArchOpcode::X64I16x8ExtAddPairwiseI8x16S => {}
                    ArchOpcode::X64I16x16ExtAddPairwiseI8x32S => {}
                    ArchOpcode::X64I16x8ExtAddPairwiseI8x16U => {}
                    ArchOpcode::X64I16x16ExtAddPairwiseI8x32U => {}
                    ArchOpcode::X64I16x8Q15MulRSatS => {}
                    ArchOpcode::X64I16x8RelaxedQ15MulRS => {}
                    ArchOpcode::X64I16x8DotI8x16I7x16S => {}
                    ArchOpcode::X64I8x16SConvertI16x8 => {}
                    ArchOpcode::X64I8x32SConvertI16x16 => {}
                    ArchOpcode::X64I8x16UConvertI16x8 => {}
                    ArchOpcode::X64I8x32UConvertI16x16 => {}
                    ArchOpcode::X64S128Const => {}
                    ArchOpcode::X64S256Const => {}
                    ArchOpcode::X64SZero => {}
                    ArchOpcode::X64SAllOnes => {}
                    ArchOpcode::X64SNot => {}
                    ArchOpcode::X64SAnd => {}
                    ArchOpcode::X64SOr => {}
                    ArchOpcode::X64SXor => {}
                    ArchOpcode::X64SSelect => {}
                    ArchOpcode::X64SAndNot => {}
                    ArchOpcode::X64I8x16Swizzle => {}
                    ArchOpcode::X64I8x16Shuffle => {}
                    ArchOpcode::X64Vpshufd => {}
                    ArchOpcode::X64Vpermq => {}
                    ArchOpcode::X64I8x16Popcnt => {}
                    ArchOpcode::X64Shufps => {}
                    ArchOpcode::X64S32x4Rotate => {}
                    ArchOpcode::X64S32x4Swizzle => {}
                    ArchOpcode::X64S32x4Shuffle => {}
                    ArchOpcode::X64Vpshufb => {}
                    ArchOpcode::X64S16x8Blend => {}
                    ArchOpcode::X64S16x8HalfShuffle1 => {}
                    ArchOpcode::X64S16x8HalfShuffle2 => {}
                    ArchOpcode::X64S8x16Alignr => {}
                    ArchOpcode::X64S16x8Dup => {}
                    ArchOpcode::X64S8x16Dup => {}
                    ArchOpcode::X64S16x8UnzipHigh => {}
                    ArchOpcode::X64S16x8UnzipLow => {}
                    ArchOpcode::X64S8x16UnzipHigh => {}
                    ArchOpcode::X64S8x16UnzipLow => {}
                    ArchOpcode::X64S64x2UnpackHigh => {}
                    ArchOpcode::X64S32x4UnpackHigh => {}
                    ArchOpcode::X64S16x8UnpackHigh => {}
                    ArchOpcode::X64S8x16UnpackHigh => {}
                    ArchOpcode::X64S32x8UnpackHigh => {}
                    ArchOpcode::X64S64x2UnpackLow => {}
                    ArchOpcode::X64S32x4UnpackLow => {}
                    ArchOpcode::X64S16x8UnpackLow => {}
                    ArchOpcode::X64S8x16UnpackLow => {}
                    ArchOpcode::X64S32x8UnpackLow => {}
                    ArchOpcode::X64S8x16TransposeLow => {}
                    ArchOpcode::X64S8x16TransposeHigh => {}
                    ArchOpcode::X64S8x8Reverse => {}
                    ArchOpcode::X64S8x4Reverse => {}
                    ArchOpcode::X64S8x2Reverse => {}
                    ArchOpcode::X64V128AnyTrue => {}
                    ArchOpcode::X64IAllTrue => {}
                    ArchOpcode::X64Blendvpd => {}
                    ArchOpcode::X64Blendvps => {}
                    ArchOpcode::X64Pblendvb => {}
                    ArchOpcode::X64I64x4ExtMulI32x4S => {}
                    ArchOpcode::X64I64x4ExtMulI32x4U => {}
                    ArchOpcode::X64I64x4MulEvenI32x8S => {}
                    ArchOpcode::X64I64x4MulEvenI32x8U => {}
                    ArchOpcode::X64I32x8ExtMulI16x8S => {}
                    ArchOpcode::X64I32x8ExtMulI16x8U => {}
                    ArchOpcode::X64I16x16ExtMulI8x16S => {}
                    ArchOpcode::X64I16x16ExtMulI8x16U => {}
                    ArchOpcode::X64TraceInstruction => {}
                    ArchOpcode::X64F32x8Pmin => {}
                    ArchOpcode::X64F32x8Pmax => {}
                    ArchOpcode::X64F64x4Pmin => {}
                    ArchOpcode::X64F64x4Pmax => {}
                    ArchOpcode::X64ExtractF128 => {}
                    ArchOpcode::X64F32x8Qfma => {}
                    ArchOpcode::X64F32x8Qfms => {}
                    ArchOpcode::X64F64x4Qfma => {}
                    ArchOpcode::X64F64x4Qfms => {}
                    ArchOpcode::X64InsertI128 => {}
                    ArchOpcode::X64I32x8DotI8x32I7x32AddS => {}
                    ArchOpcode::X64I16x16DotI8x32I7x32S => {}
                    ArchOpcode::X64F32x8Round => {}
                    _ => continue,
                }
            }
            if matches!(mode, StreamBuilderMode::AllExceptNopInstructions)
                && matches!(instr.arch_opcode(), ArchOpcode::ArchNop)
            {
                continue;
            }
            let mut i: usize = 0;
            while i < instr.output_count() {
                let output = instr.output_at_mut(i);
                {
                    rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_instruction_operand_kind(c"InstructionOperand::IMMEDIATE".p(), c"output->kind()".p(), Ptr::to(&mut InstructionOperandKind::IMMEDIATE), Ptr::to(&mut output.kind())));
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                    .p(),
                                103,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                if output.is_constant() {
                    let vreg = ConstantOperand::cast_mut(output).virtual_register();
                    ret.constants.insert_pair(Ptr::to(&mut {
                        let a = sequence.get_constant(vreg);
                        make_pair::<Ptr<i32>, Constant, _, _, i32, Constant>(vreg, a)
                    }));
                }
                i += 1;
            }
            let mut i: usize = 0;
            while i < instr.input_count() {
                let input = instr.input_at_mut(i);
                {
                    rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_instruction_operand_kind(c"InstructionOperand::CONSTANT".p(), c"input->kind()".p(), Ptr::to(&mut InstructionOperandKind::CONSTANT), Ptr::to(&mut input.kind())));
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                    .p(),
                                111,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                if input.is_immediate() {
                    let imm = ImmediateOperand::cast_mut(input);
                    if matches!(imm.type_(), ImmediateType::INDEXED_IMM) {
                        let index = imm.indexed_value();
                        ret.immediates.insert_pair(Ptr::to(&mut {
                            let a = sequence.get_immediate(imm);
                            make_pair::<Ptr<i32>, Constant, _, _, i32, Constant>(index, a)
                        }));
                    }
                }
                i += 1;
            }
            ret.instructions.push_back_copy::<64>(instr.p());
        }
        let begin = ret.virtual_registers.begin_mut_4();
        let end = ret.virtual_registers.end_mut_4();
        while ne(begin, end) {
            let mut i = *begin.deref();
            let virtual_register = i.second;
            if sequence.is_fp(virtual_register) {
                expect_false!(
                    sequence.is_reference(virtual_register),
                    c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
                    c"sequence.IsReference(virtual_register)",
                    126
                );
                ret.doubles.insert_copy(virtual_register.p());
            }
            if sequence.is_reference(virtual_register) {
                expect_false!(
                    sequence.is_fp(virtual_register),
                    c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
                    c"sequence.IsFP(virtual_register)",
                    130
                );
                ret.references.insert_copy(virtual_register.p());
            }
            begin.inc();
        }
        let mut i: i32 = 0;
        while i < sequence.get_deoptimization_entry_count() {
            ret.deoptimization_entries
                .push_back_move::<64>(Ptr::to(&mut sequence.get_deoptimization_entry(i).descriptor()));
            i += 1;
        }
        core::mem::forget(_s);
    }
}

impl TurboshaftInstructionSelectorTestStream {
    pub unsafe fn to_vreg_op_index(&self, index: OpIndex) -> i32 {
        let i = self.virtual_registers.find_u32(Ptr::to(&mut index.id()));
        check!(map::ne_tree_const_iterator(i, self.virtual_registers.end_3()), c"i != virtual_registers_.end()");
        i.arrow().second
    }

    pub unsafe fn is_fixed(&self, operand: Ptr<InstructionOperand>, reg: Register) -> bool {
        if !operand.is_unallocated() {
            return false;
        }
        let unallocated = UnallocatedOperand::cast(operand);
        if !unallocated.has_fixed_register_policy() {
            return false;
        }
        unallocated.fixed_register_index() == reg.code() as i32
    }

    pub unsafe fn is_same_as_first(&self, operand: Ptr<InstructionOperand>) -> bool {
        if !operand.is_unallocated() {
            return false;
        }
        let unallocated = UnallocatedOperand::cast(operand);
        unallocated.has_same_as_input_policy()
    }

    pub unsafe fn is_same_as_input(&self, operand: Ptr<InstructionOperand>, input_index: i32) -> bool {
        if !operand.is_unallocated() {
            return false;
        }
        let unallocated = UnallocatedOperand::cast(operand);
        unallocated.has_same_as_input_policy() && unallocated.input_index() == input_index
    }

    pub unsafe fn is_used_at_start(&self, operand: Ptr<InstructionOperand>) -> bool {
        if !operand.is_unallocated() {
            return false;
        }
        let unallocated = UnallocatedOperand::cast(operand);
        unallocated.is_used_at_start()
    }
}

impl StreamBuilder {
    pub unsafe fn get_frame_state_function_info(
        &self,
        parameter_count: u16,
        local_count: i32,
    ) -> Ptr<FrameStateFunctionInfo> {
        let max_arguments: u16 = 0;
        self.test.zone().make(FrameStateFunctionInfo::new(
            FrameStateType::UnoptimizedFunction,
            parameter_count,
            max_arguments,
            local_count,
            Handle_2::new(),
            MaybeHandle::from_handle(Handle_2::<BytecodeArray>::new()),
            0,
            u32::MAX,
        ))
    }
}

// -----------------------------------------------------------------------------
// Return.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTestReturnFloat32ConstantTest {
    pub base: TurboshaftInstructionSelectorTest,
}

rt::derives!(TurboshaftInstructionSelectorTestReturnFloat32ConstantTest, base: TurboshaftInstructionSelectorTest);

impl TurboshaftInstructionSelectorTestReturnFloat32ConstantTest {
    pub unsafe fn test_body(&self) {
        let value: f32 = 4.2;
        rt::object!(m = StreamBuilder::construct_with_return_type(self.p().cast(), MachineType::Float32()));
        m.base_reducer_stack.return_(m.base_reducer_stack.float32_constant_f32(value).base);
        rt::object!(
            TurboshaftInstructionSelectorTestStream,
            s = m.build_stream_builder_mode(StreamBuilderMode::AllInstructions)
        );
        assert_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut s.size()),
            u32,
            usize,
            c"2U",
            c"s.size()",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            194
        );
        expect_eq!(
            Ptr::to(&mut ArchOpcode::ArchNop),
            Ptr::to(&mut s.index(0).arch_opcode()),
            ArchOpcode,
            ArchOpcode,
            c"kArchNop",
            c"s[0]->arch_opcode()",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            195
        );
        assert_eq!(
            Ptr::to(&mut InstructionOperandKind::CONSTANT),
            Ptr::to(&mut s.index(0).output_at(0).kind()),
            InstructionOperandKind,
            InstructionOperandKind,
            c"InstructionOperand::CONSTANT",
            c"s[0]->OutputAt(0)->kind()",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            196
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_floating_point_eq::<f32, u32, 6>(c"kValue".p(), c"s.ToFloat32(s[0]->OutputAt(0))".p(), value, s.to_float32(s.index(0).output_at(0))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".p(),
                        197,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut ArchOpcode::ArchRet),
            Ptr::to(&mut s.index(1).arch_opcode()),
            ArchOpcode,
            ArchOpcode,
            c"kArchRet",
            c"s[1]->arch_opcode()",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            198
        );
        expect_eq_2!(
            Ptr::to(&mut 2),
            Ptr::to(&mut s.index(1).input_count()),
            u32,
            usize,
            c"2U",
            c"s[1]->InputCount()",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            199
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftInstructionSelectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReturnFloat32Constant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 189)).0), get_type_id_turboshaft_instruction_selector_test(), SuiteApiResolver::<TurboshaftInstructionSelectorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".p(), 189), SuiteApiResolver::<TurboshaftInstructionSelectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".p(), 189), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftInstructionSelectorTestReturnFloat32ConstantTest>(TestFactoryImpl::<TurboshaftInstructionSelectorTestReturnFloat32ConstantTest>::new_turboshaft_instruction_selector_test_return_float32_constant_test())).0).release().cast())
    };
}

impl TurboshaftInstructionSelectorTestReturnFloat32ConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TurboshaftInstructionSelectorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_RETURN_FLOAT32_CONSTANT_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // Return.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TurboshaftInstructionSelectorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTestReturnFloat32ConstantTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftInstructionSelectorTestReturnFloat32ConstantTest),
    pub delete: unsafe fn(*mut TurboshaftInstructionSelectorTestReturnFloat32ConstantTest),
    pub set_up: unsafe fn(*mut TurboshaftInstructionSelectorTestReturnFloat32ConstantTest),
    pub tear_down: unsafe fn(*mut TurboshaftInstructionSelectorTestReturnFloat32ConstantTest),
    pub test_body: unsafe fn(*mut TurboshaftInstructionSelectorTestReturnFloat32ConstantTest),
    pub setup: unsafe fn(
        *mut TurboshaftInstructionSelectorTestReturnFloat32ConstantTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_RETURN_FLOAT32_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorTestReturnFloat32ConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftInstructionSelectorTestReturnFloat32ConstantTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTestReturnParameterTest {
    pub base: TurboshaftInstructionSelectorTest,
}

rt::derives!(TurboshaftInstructionSelectorTestReturnParameterTest, base: TurboshaftInstructionSelectorTest);

impl TurboshaftInstructionSelectorTestReturnParameterTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            m = StreamBuilder::construct_with_return_type_and_parameter0_type(
                self.p().cast(),
                MachineType::Int32(),
                MachineType::Int32()
            )
        );
        m.base_reducer_stack.return_(m.parameter(0));
        rt::object!(
            TurboshaftInstructionSelectorTestStream,
            s = m.build_stream_builder_mode(StreamBuilderMode::AllInstructions)
        );
        assert_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut s.size()),
            u32,
            usize,
            c"2U",
            c"s.size()",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            206
        );
        expect_eq!(
            Ptr::to(&mut ArchOpcode::ArchNop),
            Ptr::to(&mut s.index(0).arch_opcode()),
            ArchOpcode,
            ArchOpcode,
            c"kArchNop",
            c"s[0]->arch_opcode()",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            207
        );
        assert_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut s.index(0).output_count()),
            u32,
            usize,
            c"1U",
            c"s[0]->OutputCount()",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            208
        );
        expect_eq!(
            Ptr::to(&mut ArchOpcode::ArchRet),
            Ptr::to(&mut s.index(1).arch_opcode()),
            ArchOpcode,
            ArchOpcode,
            c"kArchRet",
            c"s[1]->arch_opcode()",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            209
        );
        expect_eq_2!(
            Ptr::to(&mut 2),
            Ptr::to(&mut s.index(1).input_count()),
            u32,
            usize,
            c"2U",
            c"s[1]->InputCount()",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            210
        );
    }
}

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_RETURN_PARAMETER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_instruction_selector_test_return_parameter_test_test_info() {
    *TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_RETURN_PARAMETER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftInstructionSelectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReturnParameter".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 202)).0), get_type_id_turboshaft_instruction_selector_test(), SuiteApiResolver::<TurboshaftInstructionSelectorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".p(), 202), SuiteApiResolver::<TurboshaftInstructionSelectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".p(), 202), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftInstructionSelectorTestReturnParameterTest>(TestFactoryImpl::<TurboshaftInstructionSelectorTestReturnParameterTest>::new_turboshaft_instruction_selector_test_return_parameter_test())).0).release().cast())
    };
}

impl TurboshaftInstructionSelectorTestReturnParameterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TurboshaftInstructionSelectorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_RETURN_PARAMETER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TurboshaftInstructionSelectorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTestReturnParameterTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftInstructionSelectorTestReturnParameterTest),
    pub delete: unsafe fn(*mut TurboshaftInstructionSelectorTestReturnParameterTest),
    pub set_up: unsafe fn(*mut TurboshaftInstructionSelectorTestReturnParameterTest),
    pub tear_down: unsafe fn(*mut TurboshaftInstructionSelectorTestReturnParameterTest),
    pub test_body: unsafe fn(*mut TurboshaftInstructionSelectorTestReturnParameterTest),
    pub setup:
        unsafe fn(*mut TurboshaftInstructionSelectorTestReturnParameterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_RETURN_PARAMETER_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorTestReturnParameterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftInstructionSelectorTestReturnParameterTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTestReturnZeroTest {
    pub base: TurboshaftInstructionSelectorTest,
}

rt::derives!(TurboshaftInstructionSelectorTestReturnZeroTest, base: TurboshaftInstructionSelectorTest);

impl TurboshaftInstructionSelectorTestReturnZeroTest {
    pub unsafe fn test_body(&self) {
        rt::object!(m = StreamBuilder::construct_with_return_type(self.p().cast(), MachineType::Int32()));
        m.base_reducer_stack.return_(m.int32_constant(0).base);
        rt::object!(
            TurboshaftInstructionSelectorTestStream,
            s = m.build_stream_builder_mode(StreamBuilderMode::AllInstructions)
        );
        assert_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut s.size()),
            u32,
            usize,
            c"2U",
            c"s.size()",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            217
        );
        expect_eq!(
            Ptr::to(&mut ArchOpcode::ArchNop),
            Ptr::to(&mut s.index(0).arch_opcode()),
            ArchOpcode,
            ArchOpcode,
            c"kArchNop",
            c"s[0]->arch_opcode()",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            218
        );
        assert_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut s.index(0).output_count()),
            u32,
            usize,
            c"1U",
            c"s[0]->OutputCount()",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            219
        );
        expect_eq!(
            Ptr::to(&mut InstructionOperandKind::CONSTANT),
            Ptr::to(&mut s.index(0).output_at(0).kind()),
            InstructionOperandKind,
            InstructionOperandKind,
            c"InstructionOperand::CONSTANT",
            c"s[0]->OutputAt(0)->kind()",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            220
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut s.to_int32(s.index(0).output_at(0))),
            i32,
            i32,
            c"0",
            c"s.ToInt32(s[0]->OutputAt(0))",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            221
        );
        expect_eq!(
            Ptr::to(&mut ArchOpcode::ArchRet),
            Ptr::to(&mut s.index(1).arch_opcode()),
            ArchOpcode,
            ArchOpcode,
            c"kArchRet",
            c"s[1]->arch_opcode()",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            222
        );
        expect_eq_2!(
            Ptr::to(&mut 2),
            Ptr::to(&mut s.index(1).input_count()),
            u32,
            usize,
            c"2U",
            c"s[1]->InputCount()",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            223
        );
    }
}

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_RETURN_ZERO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_instruction_selector_test_return_zero_test_test_info() {
    *TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_RETURN_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftInstructionSelectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReturnZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 213)).0), get_type_id_turboshaft_instruction_selector_test(), SuiteApiResolver::<TurboshaftInstructionSelectorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".p(), 213), SuiteApiResolver::<TurboshaftInstructionSelectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".p(), 213), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftInstructionSelectorTestReturnZeroTest>(TestFactoryImpl::<TurboshaftInstructionSelectorTestReturnZeroTest>::new_turboshaft_instruction_selector_test_return_zero_test())).0).release().cast())
    };
}

impl TurboshaftInstructionSelectorTestReturnZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TurboshaftInstructionSelectorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_RETURN_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TurboshaftInstructionSelectorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTestReturnZeroTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftInstructionSelectorTestReturnZeroTest),
    pub delete: unsafe fn(*mut TurboshaftInstructionSelectorTestReturnZeroTest),
    pub set_up: unsafe fn(*mut TurboshaftInstructionSelectorTestReturnZeroTest),
    pub tear_down: unsafe fn(*mut TurboshaftInstructionSelectorTestReturnZeroTest),
    pub test_body: unsafe fn(*mut TurboshaftInstructionSelectorTestReturnZeroTest),
    pub setup: unsafe fn(*mut TurboshaftInstructionSelectorTestReturnZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_RETURN_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorTestReturnZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftInstructionSelectorTestReturnZeroTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

// -----------------------------------------------------------------------------
// Conversions.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTestTruncateFloat64ToWord32WithParameterTest {
    pub base: TurboshaftInstructionSelectorTest,
}

rt::derives!(TurboshaftInstructionSelectorTestTruncateFloat64ToWord32WithParameterTest, base: TurboshaftInstructionSelectorTest);

impl TurboshaftInstructionSelectorTestTruncateFloat64ToWord32WithParameterTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            m = StreamBuilder::construct_with_return_type_and_parameter0_type(
                self.p().cast(),
                MachineType::Int32(),
                MachineType::Float64()
            )
        );
        m.base_reducer_stack
            .return_(m.base_reducer_stack.js_truncate_float64_to_word32(ConstOrV::from_op_index(m.parameter(0))).base);
        rt::object!(
            TurboshaftInstructionSelectorTestStream,
            s = m.build_stream_builder_mode(StreamBuilderMode::AllInstructions)
        );
        assert_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut s.size()),
            u32,
            usize,
            c"3U",
            c"s.size()",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            234
        );
        expect_eq!(
            Ptr::to(&mut ArchOpcode::ArchNop),
            Ptr::to(&mut s.index(0).arch_opcode()),
            ArchOpcode,
            ArchOpcode,
            c"kArchNop",
            c"s[0]->arch_opcode()",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            235
        );
        expect_eq!(
            Ptr::to(&mut ArchOpcode::ArchTruncateDoubleToI),
            Ptr::to(&mut s.index(1).arch_opcode()),
            ArchOpcode,
            ArchOpcode,
            c"kArchTruncateDoubleToI",
            c"s[1]->arch_opcode()",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            236
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut s.index(1).input_count()),
            u32,
            usize,
            c"1U",
            c"s[1]->InputCount()",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            237
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut s.index(1).output_count()),
            u32,
            usize,
            c"1U",
            c"s[1]->OutputCount()",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            238
        );
        expect_eq_2!(
            Ptr::to(&mut ArchOpcode::ArchRet),
            Ptr::to(&mut s.index(2).arch_opcode()),
            ArchOpcode,
            ArchOpcode,
            c"kArchRet",
            c"s[2]->arch_opcode()",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            239
        );
    }
}

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_TRUNCATE_FLOAT64_TO_WORD32_WITH_PARAMETER_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_instruction_selector_test_truncate_float64_to_word32_with_parameter_test_test_info() {
    *TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_TRUNCATE_FLOAT64_TO_WORD32_WITH_PARAMETER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftInstructionSelectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"TruncateFloat64ToWord32WithParameter".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 230)).0), get_type_id_turboshaft_instruction_selector_test(), SuiteApiResolver::<TurboshaftInstructionSelectorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".p(), 230), SuiteApiResolver::<TurboshaftInstructionSelectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".p(), 230), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftInstructionSelectorTestTruncateFloat64ToWord32WithParameterTest>(TestFactoryImpl::<TurboshaftInstructionSelectorTestTruncateFloat64ToWord32WithParameterTest>::new_turboshaft_instruction_selector_test_truncate_float64_to_word32_with_parameter_test())).0).release().cast())
    };
}

impl TurboshaftInstructionSelectorTestTruncateFloat64ToWord32WithParameterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TurboshaftInstructionSelectorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_TRUNCATE_FLOAT64_TO_WORD32_WITH_PARAMETER_TEST_VTABLE
        ));
        // -----------------------------------------------------------------------------
        // Conversions.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TurboshaftInstructionSelectorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTestTruncateFloat64ToWord32WithParameterTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftInstructionSelectorTestTruncateFloat64ToWord32WithParameterTest),
    pub delete: unsafe fn(*mut TurboshaftInstructionSelectorTestTruncateFloat64ToWord32WithParameterTest),
    pub set_up: unsafe fn(*mut TurboshaftInstructionSelectorTestTruncateFloat64ToWord32WithParameterTest),
    pub tear_down: unsafe fn(*mut TurboshaftInstructionSelectorTestTruncateFloat64ToWord32WithParameterTest),
    pub test_body: unsafe fn(*mut TurboshaftInstructionSelectorTestTruncateFloat64ToWord32WithParameterTest),
    pub setup: unsafe fn(
        *mut TurboshaftInstructionSelectorTestTruncateFloat64ToWord32WithParameterTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_TRUNCATE_FLOAT64_TO_WORD32_WITH_PARAMETER_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorTestTruncateFloat64ToWord32WithParameterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftInstructionSelectorTestTruncateFloat64ToWord32WithParameterTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

// -----------------------------------------------------------------------------
// Parameters.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTestDoubleParameterTest {
    pub base: TurboshaftInstructionSelectorTest,
}

rt::derives!(TurboshaftInstructionSelectorTestDoubleParameterTest, base: TurboshaftInstructionSelectorTest);

impl TurboshaftInstructionSelectorTestDoubleParameterTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            m = StreamBuilder::construct_with_return_type_and_parameter0_type(
                self.p().cast(),
                MachineType::Float64(),
                MachineType::Float64()
            )
        );
        let param = m.parameter(0);
        m.base_reducer_stack.return_(param);
        rt::object!(
            TurboshaftInstructionSelectorTestStream,
            s = m.build_stream_builder_mode(StreamBuilderMode::AllInstructions)
        );
        expect_true_2!(
            s.is_double(param),
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            c"s.IsDouble(param)",
            250
        );
    }
}

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_DOUBLE_PARAMETER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_instruction_selector_test_double_parameter_test_test_info() {
    *TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_DOUBLE_PARAMETER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftInstructionSelectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DoubleParameter".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 245)).0), get_type_id_turboshaft_instruction_selector_test(), SuiteApiResolver::<TurboshaftInstructionSelectorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".p(), 245), SuiteApiResolver::<TurboshaftInstructionSelectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".p(), 245), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftInstructionSelectorTestDoubleParameterTest>(TestFactoryImpl::<TurboshaftInstructionSelectorTestDoubleParameterTest>::new_turboshaft_instruction_selector_test_double_parameter_test())).0).release().cast())
    };
}

impl TurboshaftInstructionSelectorTestDoubleParameterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TurboshaftInstructionSelectorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_DOUBLE_PARAMETER_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // Parameters.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TurboshaftInstructionSelectorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTestDoubleParameterTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftInstructionSelectorTestDoubleParameterTest),
    pub delete: unsafe fn(*mut TurboshaftInstructionSelectorTestDoubleParameterTest),
    pub set_up: unsafe fn(*mut TurboshaftInstructionSelectorTestDoubleParameterTest),
    pub tear_down: unsafe fn(*mut TurboshaftInstructionSelectorTestDoubleParameterTest),
    pub test_body: unsafe fn(*mut TurboshaftInstructionSelectorTestDoubleParameterTest),
    pub setup:
        unsafe fn(*mut TurboshaftInstructionSelectorTestDoubleParameterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_DOUBLE_PARAMETER_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorTestDoubleParameterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftInstructionSelectorTestDoubleParameterTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTestReferenceParameterTest {
    pub base: TurboshaftInstructionSelectorTest,
}

rt::derives!(TurboshaftInstructionSelectorTestReferenceParameterTest, base: TurboshaftInstructionSelectorTest);

impl TurboshaftInstructionSelectorTestReferenceParameterTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            m = StreamBuilder::construct_with_return_type_and_parameter0_type(
                self.p().cast(),
                MachineType::AnyTagged(),
                MachineType::AnyTagged()
            )
        );
        let param = m.parameter(0);
        m.base_reducer_stack.return_(param);
        rt::object!(
            TurboshaftInstructionSelectorTestStream,
            s = m.build_stream_builder_mode(StreamBuilderMode::AllInstructions)
        );
        expect_true_2!(
            s.is_reference(param),
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            c"s.IsReference(param)",
            258
        );
    }
}

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_REFERENCE_PARAMETER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_instruction_selector_test_reference_parameter_test_test_info() {
    *TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_REFERENCE_PARAMETER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftInstructionSelectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReferenceParameter".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 253)).0), get_type_id_turboshaft_instruction_selector_test(), SuiteApiResolver::<TurboshaftInstructionSelectorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".p(), 253), SuiteApiResolver::<TurboshaftInstructionSelectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".p(), 253), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftInstructionSelectorTestReferenceParameterTest>(TestFactoryImpl::<TurboshaftInstructionSelectorTestReferenceParameterTest>::new_turboshaft_instruction_selector_test_reference_parameter_test())).0).release().cast())
    };
}

impl TurboshaftInstructionSelectorTestReferenceParameterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TurboshaftInstructionSelectorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_REFERENCE_PARAMETER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TurboshaftInstructionSelectorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTestReferenceParameterTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftInstructionSelectorTestReferenceParameterTest),
    pub delete: unsafe fn(*mut TurboshaftInstructionSelectorTestReferenceParameterTest),
    pub set_up: unsafe fn(*mut TurboshaftInstructionSelectorTestReferenceParameterTest),
    pub tear_down: unsafe fn(*mut TurboshaftInstructionSelectorTestReferenceParameterTest),
    pub test_body: unsafe fn(*mut TurboshaftInstructionSelectorTestReferenceParameterTest),
    pub setup:
        unsafe fn(*mut TurboshaftInstructionSelectorTestReferenceParameterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_REFERENCE_PARAMETER_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorTestReferenceParameterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftInstructionSelectorTestReferenceParameterTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorPhiTestDoublenessTest {
    pub base: TurboshaftInstructionSelectorTestWithParam<MachineType>,
}

rt::derives!(TurboshaftInstructionSelectorPhiTestDoublenessTest, base: TurboshaftInstructionSelectorTestWithParam<MachineType>);

impl TurboshaftInstructionSelectorPhiTestDoublenessTest {
    pub unsafe fn test_body(&self) {
        let type_ = *WithParamInterface::<MachineType>::get_param();
        rt::object!(
            m = StreamBuilder::construct_with_return_type_and_parameter0_type_and_parameter1_type(
                self.p().cast(),
                type_,
                type_,
                type_
            )
        );
        let param0 = m.parameter(0);
        let param1 = m.parameter(1);
        let a = m.new_block();
        let b = m.new_block();
        let c = m.new_block();
        m.base_reducer_stack.branch_word32(m.int32_constant(0), a, b, BranchHint::None);
        m.bind(a);
        m.base_reducer_stack.goto(c);
        m.bind(b);
        m.base_reducer_stack.goto(c);
        m.bind(c);
        let phi = m.phi_op_index(type_.representation(), param0, param1);
        m.base_reducer_stack.return_(phi);
        rt::object!(
            TurboshaftInstructionSelectorTestStream,
            s = m.build_stream_builder_mode(StreamBuilderMode::AllInstructions)
        );
        expect_eq!(
            Ptr::to(&mut s.is_double(phi)),
            Ptr::to(&mut s.is_double(param0)),
            bool,
            bool,
            c"s.IsDouble(phi)",
            c"s.IsDouble(param0)",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            282
        );
        expect_eq_2!(
            Ptr::to(&mut s.is_double(phi)),
            Ptr::to(&mut s.is_double(param1)),
            bool,
            bool,
            c"s.IsDouble(phi)",
            c"s.IsDouble(param1)",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            283
        );
    }
}

pub static GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_registering_dummy() {
    *GTEST_REGISTERING_DUMMY.p().m() = TurboshaftInstructionSelectorPhiTestDoublenessTest::add_to_registry();
}

impl TurboshaftInstructionSelectorPhiTestDoublenessTest {
    #[inline]
    pub unsafe fn destroy(&self) { TurboshaftInstructionSelectorTestWithParam::<MachineType>::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_machine_type(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"TurboshaftInstructionSelectorPhiTest".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                    .p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        267,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"TurboshaftInstructionSelectorPhiTest".p(),
                c"Doubleness".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, MachineType>>())
                        .cast::<TestMetaFactory<Self, MachineType>>(),
                    TestMetaFactory::<Self, MachineType>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                    .p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        267,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TurboshaftInstructionSelectorTestWithParam::<MachineType>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_DOUBLENESS_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_DOUBLENESS_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorPhiTestDoublenessTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftInstructionSelectorPhiTestDoublenessTest),
    pub delete: unsafe fn(*mut TurboshaftInstructionSelectorPhiTestDoublenessTest),
    pub set_up: unsafe fn(*mut TurboshaftInstructionSelectorPhiTestDoublenessTest),
    pub tear_down: unsafe fn(*mut TurboshaftInstructionSelectorPhiTestDoublenessTest),
    pub test_body: unsafe fn(*mut TurboshaftInstructionSelectorPhiTestDoublenessTest),
    pub setup: unsafe fn(*mut TurboshaftInstructionSelectorPhiTestDoublenessTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_DOUBLENESS_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorPhiTestDoublenessTestVtable>,
    rt::VTable<WithParamInterfaceVtable<MachineType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TurboshaftInstructionSelectorPhiTestDoublenessTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TurboshaftInstructionSelectorPhiTestDoublenessTest, base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<MachineType> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TurboshaftInstructionSelectorPhiTestDoublenessTest, base.base_with_param_interface))
                    .cast::<TurboshaftInstructionSelectorPhiTestDoublenessTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TurboshaftInstructionSelectorPhiTestDoublenessTest, base.base_with_param_interface))
                    .cast::<TurboshaftInstructionSelectorPhiTestDoublenessTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            TurboshaftInstructionSelectorPhiTestDoublenessTest,
                            base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorPhiTestReferencenessTest {
    pub base: TurboshaftInstructionSelectorTestWithParam<MachineType>,
}

rt::derives!(TurboshaftInstructionSelectorPhiTestReferencenessTest, base: TurboshaftInstructionSelectorTestWithParam<MachineType>);

impl TurboshaftInstructionSelectorPhiTestReferencenessTest {
    pub unsafe fn test_body(&self) {
        let type_ = *WithParamInterface::<MachineType>::get_param();
        rt::object!(
            m = StreamBuilder::construct_with_return_type_and_parameter0_type_and_parameter1_type(
                self.p().cast(),
                type_,
                type_,
                type_
            )
        );
        let param0 = m.parameter(0);
        let param1 = m.parameter(1);
        let a = m.new_block();
        let b = m.new_block();
        let c = m.new_block();
        m.base_reducer_stack.branch_word32(m.int32_constant(1), a, b, BranchHint::None);
        m.bind(a);
        m.base_reducer_stack.goto(c);
        m.bind(b);
        m.base_reducer_stack.goto(c);
        m.bind(c);
        let phi = m.phi_op_index(type_.representation(), param0, param1);
        m.base_reducer_stack.return_(phi);
        rt::object!(
            TurboshaftInstructionSelectorTestStream,
            s = m.build_stream_builder_mode(StreamBuilderMode::AllInstructions)
        );
        expect_eq!(
            Ptr::to(&mut s.is_reference(phi)),
            Ptr::to(&mut s.is_reference(param0)),
            bool,
            bool,
            c"s.IsReference(phi)",
            c"s.IsReference(param0)",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            301
        );
        expect_eq_2!(
            Ptr::to(&mut s.is_reference(phi)),
            Ptr::to(&mut s.is_reference(param1)),
            bool,
            bool,
            c"s.IsReference(phi)",
            c"s.IsReference(param1)",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            302
        );
    }
}

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_REFERENCENESS_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_turboshaft_instruction_selector_phi_test_referenceness_test_gtest_registering_dummy() {
    *TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_REFERENCENESS_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        TurboshaftInstructionSelectorPhiTestReferencenessTest::add_to_registry();
}

impl TurboshaftInstructionSelectorPhiTestReferencenessTest {
    #[inline]
    pub unsafe fn destroy(&self) { TurboshaftInstructionSelectorTestWithParam::<MachineType>::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_machine_type(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"TurboshaftInstructionSelectorPhiTest".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                    .p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        286,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"TurboshaftInstructionSelectorPhiTest".p(),
                c"Referenceness".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, MachineType>>())
                        .cast::<TestMetaFactory<Self, MachineType>>(),
                    TestMetaFactory::<Self, MachineType>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                    .p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        286,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TurboshaftInstructionSelectorTestWithParam::<MachineType>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_REFERENCENESS_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_REFERENCENESS_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorPhiTestReferencenessTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftInstructionSelectorPhiTestReferencenessTest),
    pub delete: unsafe fn(*mut TurboshaftInstructionSelectorPhiTestReferencenessTest),
    pub set_up: unsafe fn(*mut TurboshaftInstructionSelectorPhiTestReferencenessTest),
    pub tear_down: unsafe fn(*mut TurboshaftInstructionSelectorPhiTestReferencenessTest),
    pub test_body: unsafe fn(*mut TurboshaftInstructionSelectorPhiTestReferencenessTest),
    pub setup:
        unsafe fn(*mut TurboshaftInstructionSelectorPhiTestReferencenessTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_REFERENCENESS_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorPhiTestReferencenessTestVtable>,
    rt::VTable<WithParamInterfaceVtable<MachineType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TurboshaftInstructionSelectorPhiTestReferencenessTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TurboshaftInstructionSelectorPhiTestReferencenessTest,
            base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<MachineType> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        TurboshaftInstructionSelectorPhiTestReferencenessTest,
                        base.base_with_param_interface
                    ))
                    .cast::<TurboshaftInstructionSelectorPhiTestReferencenessTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        TurboshaftInstructionSelectorPhiTestReferencenessTest,
                        base.base_with_param_interface
                    ))
                    .cast::<TurboshaftInstructionSelectorPhiTestReferencenessTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            TurboshaftInstructionSelectorPhiTestReferencenessTest,
                            base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorPhiTestSingleInputTest {
    pub base: TurboshaftInstructionSelectorTestWithParam<MachineType>,
}

rt::derives!(TurboshaftInstructionSelectorPhiTestSingleInputTest, base: TurboshaftInstructionSelectorTestWithParam<MachineType>);

impl TurboshaftInstructionSelectorPhiTestSingleInputTest {
    pub unsafe fn test_body(&self) {
        let type_ = *WithParamInterface::<MachineType>::get_param();
        rt::object!(m = StreamBuilder::construct_with_return_type_and_parameter0_type(self.p().cast(), type_, type_));
        let param0 = m.parameter(0);
        let a = m.new_block();
        m.base_reducer_stack.goto(a);
        m.bind(a);
        let phi = m.phi_void(type_.representation(), param0);
        m.base_reducer_stack.return_(phi);
        rt::object!(
            TurboshaftInstructionSelectorTestStream,
            s = m.build_stream_builder_mode(StreamBuilderMode::AllInstructions)
        );
        expect_true!(
            s.block_at(1).phis().empty(),
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            c"s.BlockAt(1)->phis().empty()",
            315
        );
        assert_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut s.size()),
            u32,
            usize,
            c"3U",
            c"s.size()",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            316
        );
        expect_eq!(
            Ptr::to(&mut ArchOpcode::ArchNop),
            Ptr::to(&mut s.index(0).arch_opcode()),
            ArchOpcode,
            ArchOpcode,
            c"kArchNop",
            c"s[0]->arch_opcode()",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            317
        );
        assert_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut s.index(0).output_count()),
            u32,
            usize,
            c"1U",
            c"s[0]->OutputCount()",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            318
        );
        expect_eq!(
            Ptr::to(&mut s.to_vreg_op_index(param0)),
            Ptr::to(&mut s.to_vreg(s.index(0).output_at(0))),
            i32,
            i32,
            c"s.ToVreg(param0)",
            c"s.ToVreg(s[0]->OutputAt(0))",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            319
        );
        expect_eq!(
            Ptr::to(&mut ArchOpcode::ArchJmp),
            Ptr::to(&mut s.index(1).arch_opcode()),
            ArchOpcode,
            ArchOpcode,
            c"kArchJmp",
            c"s[1]->arch_opcode()",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            320
        );
        expect_eq!(
            Ptr::to(&mut ArchOpcode::ArchRet),
            Ptr::to(&mut s.index(2).arch_opcode()),
            ArchOpcode,
            ArchOpcode,
            c"kArchRet",
            c"s[2]->arch_opcode()",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            321
        );
        assert_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut s.index(2).input_count()),
            u32,
            usize,
            c"2U",
            c"s[2]->InputCount()",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            322
        );
        expect_eq_2!(
            Ptr::to(&mut s.to_vreg_op_index(param0)),
            Ptr::to(&mut s.to_vreg(s.index(2).input_at(1))),
            i32,
            i32,
            c"s.ToVreg(param0)",
            c"s.ToVreg(s[2]->InputAt(1))",
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc",
            323
        );
    }
}

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_SINGLE_INPUT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_turboshaft_instruction_selector_phi_test_single_input_test_gtest_registering_dummy() {
    *TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_SINGLE_INPUT_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        TurboshaftInstructionSelectorPhiTestSingleInputTest::add_to_registry();
}

impl TurboshaftInstructionSelectorPhiTestSingleInputTest {
    #[inline]
    pub unsafe fn destroy(&self) { TurboshaftInstructionSelectorTestWithParam::<MachineType>::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_machine_type(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"TurboshaftInstructionSelectorPhiTest".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                    .p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        305,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"TurboshaftInstructionSelectorPhiTest".p(),
                c"SingleInput".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, MachineType>>())
                        .cast::<TestMetaFactory<Self, MachineType>>(),
                    TestMetaFactory::<Self, MachineType>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                    .p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        305,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TurboshaftInstructionSelectorTestWithParam::<MachineType>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_SINGLE_INPUT_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_SINGLE_INPUT_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorPhiTestSingleInputTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftInstructionSelectorPhiTestSingleInputTest),
    pub delete: unsafe fn(*mut TurboshaftInstructionSelectorPhiTestSingleInputTest),
    pub set_up: unsafe fn(*mut TurboshaftInstructionSelectorPhiTestSingleInputTest),
    pub tear_down: unsafe fn(*mut TurboshaftInstructionSelectorPhiTestSingleInputTest),
    pub test_body: unsafe fn(*mut TurboshaftInstructionSelectorPhiTestSingleInputTest),
    pub setup:
        unsafe fn(*mut TurboshaftInstructionSelectorPhiTestSingleInputTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_SINGLE_INPUT_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorPhiTestSingleInputTestVtable>,
    rt::VTable<WithParamInterfaceVtable<MachineType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TurboshaftInstructionSelectorPhiTestSingleInputTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut TurboshaftInstructionSelectorTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TurboshaftInstructionSelectorPhiTestSingleInputTest, base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<MachineType> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        TurboshaftInstructionSelectorPhiTestSingleInputTest,
                        base.base_with_param_interface
                    ))
                    .cast::<TurboshaftInstructionSelectorPhiTestSingleInputTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        TurboshaftInstructionSelectorPhiTestSingleInputTest,
                        base.base_with_param_interface
                    ))
                    .cast::<TurboshaftInstructionSelectorPhiTestSingleInputTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            TurboshaftInstructionSelectorPhiTestSingleInputTest,
                            base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub unsafe fn gtest_turboshaft_instruction_selector_test_turboshaft_instruction_selector_phi_test_eval_generate_name_plain(
    p0: *mut string,
    p1: *const TestParamInfo<MachineType>,
) {
    gtest_turboshaft_instruction_selector_test_turboshaft_instruction_selector_phi_test_eval_generate_name_(
        Ptr::new(p0),
        Ptr::new(p1),
    )
}

pub unsafe fn gtest_turboshaft_instruction_selector_test_turboshaft_instruction_selector_phi_test_eval_generate_name_(
    ret: Ptr<string>,
    info: Ptr<TestParamInfo<MachineType>>,
) {
    always_false();
    default_param_name_2(ret, *info);
}

pub unsafe fn gtest_turboshaft_instruction_selector_test_turboshaft_instruction_selector_phi_test_eval_generator_plain(
    p0: *mut ParamGenerator<MachineType>,
) {
    gtest_turboshaft_instruction_selector_test_turboshaft_instruction_selector_phi_test_eval_generator_(Ptr::new(p0))
}

pub unsafe fn gtest_turboshaft_instruction_selector_test_turboshaft_instruction_selector_phi_test_eval_generator_(
    ret: Ptr<ParamGenerator<MachineType>>,
) {
    values_with_11_args(
        MachineType::Float64(),
        MachineType::Int8(),
        MachineType::Uint8(),
        MachineType::Int16(),
        MachineType::Uint16(),
        MachineType::Int32(),
        MachineType::Uint32(),
        MachineType::Int64(),
        MachineType::Uint64(),
        MachineType::Pointer(),
        MachineType::AnyTagged(),
    )
    .to_param_generator(ret);
}

pub static GTEST_TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_turboshaft_instruction_selector_test_turboshaft_instruction_selector_phi_test_dummy() {
    *GTEST_TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_DUMMY.p().m() = {
        UnitTest::get_instance().parameterized_test_registry().get_test_suite_pattern_holder_machine_type(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftInstructionSelectorPhiTest".p(), rt::zeroed!(allocator<i8>))).0), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 333)).0)).add_test_suite_instantiation(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftInstructionSelectorTest".p(), rt::zeroed!(allocator<i8>))).0), Some(gtest_turboshaft_instruction_selector_test_turboshaft_instruction_selector_phi_test_eval_generator_plain), Some(gtest_turboshaft_instruction_selector_test_turboshaft_instruction_selector_phi_test_eval_generate_name_plain), c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".p(), 333)
    };
}

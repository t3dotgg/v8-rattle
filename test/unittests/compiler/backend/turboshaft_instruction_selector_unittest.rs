// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc, test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.h

use crate::lib::map;
use crate::lib::deque::deque;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{MapConstant, MapI32U32, __map_const_iterator, __map_iterator, eq_tree_const_iterator, ne};
use crate::lib::memory::{
    UniquePtrPipelineData, UniquePtrTurboshaftInstructionSelectorTestDoubleParameterTest,
    UniquePtrTurboshaftInstructionSelectorTestReferenceParameterTest,
    UniquePtrTurboshaftInstructionSelectorTestReturnFloat32ConstantTest,
    UniquePtrTurboshaftInstructionSelectorTestReturnParameterTest,
    UniquePtrTurboshaftInstructionSelectorTestReturnZeroTest,
    UniquePtrTurboshaftInstructionSelectorTestTruncateFloat64ToWord32WithParameterTest, allocator, make_unique,
};
use crate::lib::ostream::{basic_ostream, shl};
use crate::lib::set::SetI32Allocator;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{
    TreeConstIteratorI32ValueTypeConstant, TreeConstIteratorU32ValueTypeI32, TreeIteratorI32U32, TreeNodeConstant,
    TreeNodeI32U32, __tree_node_2, ne_tree_const_iterator,
};
use crate::lib::utility::make_pair;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::Flags;
use crate::src::base::logging::check;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::vector_of;
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::cpu_features::CpuFeature;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, element_size_in_bytes};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::signature::{Signature, SignatureBuilderLocationSignature, SignatureBuilderMachineSignature};
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::{
    BranchHint, INVALID_WASM_SIGNATURE_HASH, NO_SOURCE_POSITION, SYSTEM_POINTER_SIZE, kDontAdaptArgumentsSentinel,
};
use crate::src::compiler::backend::instruction::{
    Constant, ConstantOperand, DeoptimizationEntry, FrameStateDescriptor, ImmediateOperand, ImmediateType, Instruction,
    InstructionBlock, InstructionOperand, InstructionOperandKind, InstructionSequence, PhiInstruction,
    UnallocatedOperand, print_instruction_sequence,
};
use crate::src::compiler::backend::instruction_codes::ArchOpcode;
use crate::src::compiler::backend::instruction_selector::{
    EnableRootsRelativeAddressing, EnableScheduling, EnableSwitchJumpTable, EnableTraceTurboJson,
    EnsureDeterministicNan, InstructionSelector, SourcePositionMode,
};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::frame::Frame;
use crate::src::compiler::frame_states::{FrameStateFunctionInfo, FrameStateType};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, CallDescriptorKind, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
    ReducerBase,
};
use crate::src::compiler::turboshaft::graph::{Graph, GraphOrigin, print_graph};
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrVFloat32, ConstOrVFloat64, ConstOrVWord32, ConstOrVWord64, OpIndex, OptionalOpIndex, V, WordWithBits,
};
use crate::src::compiler::turboshaft::instruction_selection_phase::{TurboshaftSpecialRPONumberer, propagate_deferred};
use crate::src::compiler::turboshaft::operations::{
    LoadOpKind, MakeTupleOp, Operation, OperationT, Simd128BinopOpKind, Simd128ShiftOpKind, Simd128SplatOpKind,
    Simd128UnaryOpKind,
};
use crate::src::compiler::turboshaft::phase::{PipelineData, TurboshaftPipelineKind};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::copies::lib::ostream::endl;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::sandbox::code_entrypoint_tag::CODE_ENTRYPOINT_TAG_FOR_TESTING;
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
use crate::test_::unittests::copies::lib::memory::make_unique_0_pipeline_data;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_floating_point_eq, cmp_helper_lt_usize_usize, cmp_helper_ne_instruction_operand_kind,
    cmp_helper_ne_usize_u32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_turboshaft_instruction_selector_test;
use crate::test_::unittests::test_utils::{WithInternalIsolateMixinTestWithContext, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, UnitTest, WithParamInterface,
    WithParamInterface_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::values_2;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, always_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, ParameterizedTestSuiteInfoMachineType, ParameterizedTestSuiteRegistry, TestMetaFactoryBase,
    TestMetaFactoryVtable, TestParamInfo, ValueArray_4, default_param_name_2,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use rt::offset_of;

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
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
    pub zone_stats: ZoneStats,
    pub rng: RandomNumberGenerator,
    pub isolate: *mut Isolate,
    pub pipeline_data: UniquePtrPipelineData,
}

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
    pub test: *mut TurboshaftInstructionSelectorTest,
    pub call_descriptor: *mut CallDescriptor,
}

impl StreamBuilder {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        test: *mut TurboshaftInstructionSelectorTest,
        call_descriptor: *mut CallDescriptor,
    ) {
        AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::construct(
            this as *mut AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            TurboshaftInstructionSelectorTest::data(test),
            TurboshaftInstructionSelectorTest::graph(test),
            TurboshaftInstructionSelectorTest::graph(test),
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                test as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        (*this).test = test;
        (*this).call_descriptor = call_descriptor;
        Self::init(this);
    }

    #[inline]
    pub unsafe fn construct_with_return_type(
        this: *mut Self,
        test: *mut TurboshaftInstructionSelectorTest,
        return_type: MachineType,
    ) {
        AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::construct(
            this as *mut AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            TurboshaftInstructionSelectorTest::data(test),
            TurboshaftInstructionSelectorTest::graph(test),
            TurboshaftInstructionSelectorTest::graph(test),
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                test as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        (*this).test = test;
        (*this).call_descriptor = Self::make_call_descriptor(
            this,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                test as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            return_type,
        );
        Self::init(this);
    }

    #[inline]
    pub unsafe fn construct_with_return_type_and_parameter0_type(
        this: *mut Self,
        test: *mut TurboshaftInstructionSelectorTest,
        return_type: MachineType,
        parameter0_type: MachineType,
    ) {
        AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::construct(
            this as *mut AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            TurboshaftInstructionSelectorTest::data(test),
            TurboshaftInstructionSelectorTest::graph(test),
            TurboshaftInstructionSelectorTest::graph(test),
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                test as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        (*this).test = test;
        (*this).call_descriptor = Self::make_call_descriptor_machine_type(
            this,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                test as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            return_type,
            parameter0_type,
        );
        Self::init(this);
    }

    #[inline]
    pub unsafe fn construct_with_return_type_and_parameter0_type_and_parameter1_type(
        this: *mut Self,
        test: *mut TurboshaftInstructionSelectorTest,
        return_type: MachineType,
        parameter0_type: MachineType,
        parameter1_type: MachineType,
    ) {
        AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::construct(
            this as *mut AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            TurboshaftInstructionSelectorTest::data(test),
            TurboshaftInstructionSelectorTest::graph(test),
            TurboshaftInstructionSelectorTest::graph(test),
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                test as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        (*this).test = test;
        (*this).call_descriptor = Self::make_call_descriptor_zone(
            this,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                test as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            return_type,
            parameter0_type,
            parameter1_type,
        );
        Self::init(this);
    }

    #[inline]
    pub unsafe fn construct_with_return_type_and_parameter0_type_and_parameter1_type_and_parameter2_type(
        this: *mut Self,
        test: *mut TurboshaftInstructionSelectorTest,
        return_type: MachineType,
        parameter0_type: MachineType,
        parameter1_type: MachineType,
        parameter2_type: MachineType,
    ) {
        AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::construct(
            this as *mut AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            TurboshaftInstructionSelectorTest::data(test),
            TurboshaftInstructionSelectorTest::graph(test),
            TurboshaftInstructionSelectorTest::graph(test),
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                test as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        (*this).test = test;
        (*this).call_descriptor = Self::make_call_descriptor_machine_type_machine_type(
            this,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                test as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            return_type,
            parameter0_type,
            parameter1_type,
            parameter2_type,
        );
        Self::init(this);
    }

    #[inline]
    pub unsafe fn construct_with_return_type_and_parameter0_type_and_parameter1_type_and_parameter2_type_and_parameter3_type(
        this: *mut Self,
        test: *mut TurboshaftInstructionSelectorTest,
        return_type: MachineType,
        parameter0_type: MachineType,
        parameter1_type: MachineType,
        parameter2_type: MachineType,
        parameter3_type: MachineType,
    ) {
        AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::construct(
            this as *mut AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            TurboshaftInstructionSelectorTest::data(test),
            TurboshaftInstructionSelectorTest::graph(test),
            TurboshaftInstructionSelectorTest::graph(test),
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                test as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
        );
        (*this).test = test;
        (*this).call_descriptor = Self::make_call_descriptor_machine_type_zone(
            this,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                test as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            return_type,
            parameter0_type,
            parameter1_type,
            parameter2_type,
            parameter3_type,
        );
        Self::init(this);
    }

    #[inline]
    pub unsafe fn build(ret: *mut TurboshaftInstructionSelectorTestStream, this: *mut Self, feature: CpuFeature) {
        Self::build_cpu_feature_set(
            ret,
            this,
            EnumSet::<CpuFeature, u32>::from_initializer_list(initializer_list::<CpuFeature> {
                __begin: &[feature] as *const [CpuFeature; 1] as *const CpuFeature,
                __size: 1,
            }),
            StreamBuilderMode::TargetInstructions,
            SourcePositionMode::AllSourcePositions,
            EnableScheduling::DisableScheduling,
        );
    }

    #[inline]
    pub unsafe fn build_stream_builder_mode(
        ret: *mut TurboshaftInstructionSelectorTestStream,
        this: *mut Self,
        mode: StreamBuilderMode,
    ) {
        Self::build_cpu_feature_set(
            ret,
            this,
            EnumSet::<CpuFeature, u32>::new_cpu_feature(),
            mode,
            SourcePositionMode::AllSourcePositions,
            EnableScheduling::DisableScheduling,
        );
    }

    /// Create a simple call descriptor for testing.
    #[inline]
    pub unsafe fn make_simple_call_descriptor(
        zone: *mut Zone,
        msig: *mut Signature<MachineType>,
    ) -> *mut CallDescriptor {
        let mut locations = SignatureBuilderLocationSignature::new(
            zone,
            Signature::<MachineType>::return_count(msig),
            Signature::<MachineType>::parameter_count(msig),
        );
        // Add return location(s).
        let return_count = Signature::<MachineType>::return_count(msig) as i32;
        for i in 0..return_count {
            SignatureBuilderLocationSignature::add_return_location_signature(
                &raw mut locations,
                LinkageLocation::for_caller_frame_slot(-1 - i, Signature::<MachineType>::get_return(msig, i as usize)),
            );
        }
        // Just put all parameters on the stack.
        let parameter_count = Signature::<MachineType>::parameter_count(msig) as i32;
        let mut slot_index: u32 = u32::MAX;
        for i in 0..parameter_count {
            SignatureBuilderLocationSignature::add_param_location_signature(
                &raw mut locations,
                LinkageLocation::for_caller_frame_slot(
                    slot_index as i32,
                    Signature::<MachineType>::get_param(msig, i as usize),
                ),
            );
            // Slots are SYSTEM_POINTER_SIZE sized. This reserves enough for space
            // for types that might be bigger, eg. Simd128.
            slot_index = slot_index.wrapping_sub(
                (element_size_in_bytes(Signature::<MachineType>::get_param(msig, i as usize).representation())
                    / SYSTEM_POINTER_SIZE)
                    .max(1) as u32,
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
        Zone::make_call_descriptor_2(
            zone,
            CallDescriptorKind::CallAddress,
            CODE_ENTRYPOINT_TAG_FOR_TESTING,
            target_type,
            target_loc,
            SignatureBuilderLocationSignature::get(&raw const locations),
            0,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* properties */ OperatorProperty::NoProperties,
            ),
            callee_save_registers,
            callee_save_fp_registers,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                /* flags */ CallDescriptorFlag::NoFlags,
            ),
            c"iselect-test-call".as_ptr(),
            RegListBase::<Register>::new(),
            0,
            INVALID_WASM_SIGNATURE_HASH,
            kDontAdaptArgumentsSentinel,
        )
    }

    #[inline]
    pub unsafe fn call_descriptor(this: *mut Self) -> *mut CallDescriptor { (*this).call_descriptor }

    #[inline]
    pub unsafe fn emit(this: *mut Self, op: TSBinop, left: OpIndex, right: OpIndex) -> OpIndex {
        match op {
            TSBinop::I8x16Eq => {
                Self::i8x16_eq(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I8x16Ne => {
                Self::i8x16_ne(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I8x16GtS => {
                Self::i8x16_gt_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I8x16GtU => {
                Self::i8x16_gt_u(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I8x16GeS => {
                Self::i8x16_ge_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I8x16GeU => {
                Self::i8x16_ge_u(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I16x8Eq => {
                Self::i16x8_eq(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I16x8Ne => {
                Self::i16x8_ne(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I16x8GtS => {
                Self::i16x8_gt_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I16x8GtU => {
                Self::i16x8_gt_u(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I16x8GeS => {
                Self::i16x8_ge_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I16x8GeU => {
                Self::i16x8_ge_u(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I32x4Eq => {
                Self::i32x4_eq(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I32x4Ne => {
                Self::i32x4_ne(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I32x4GtS => {
                Self::i32x4_gt_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I32x4GtU => {
                Self::i32x4_gt_u(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I32x4GeS => {
                Self::i32x4_ge_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I32x4GeU => {
                Self::i32x4_ge_u(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F32x4Eq => {
                Self::f32x4_eq(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F32x4Ne => {
                Self::f32x4_ne(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F32x4Lt => {
                Self::f32x4_lt(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F32x4Le => {
                Self::f32x4_le(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F64x2Eq => {
                Self::f64x2_eq(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F64x2Ne => {
                Self::f64x2_ne(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F64x2Lt => {
                Self::f64x2_lt(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F64x2Le => {
                Self::f64x2_le(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::S128And => {
                Self::s128_and(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::S128AndNot => {
                Self::s128_and_not(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::S128Or => {
                Self::s128_or(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::S128Xor => {
                Self::s128_xor(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I8x16SConvertI16x8 => {
                Self::i8x16_s_convert_i16x8(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I8x16UConvertI16x8 => {
                Self::i8x16_u_convert_i16x8(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I8x16Add => {
                Self::i8x16_add(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I8x16AddSatS => {
                Self::i8x16_add_sat_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I8x16AddSatU => {
                Self::i8x16_add_sat_u(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I8x16Sub => {
                Self::i8x16_sub(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I8x16SubSatS => {
                Self::i8x16_sub_sat_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I8x16SubSatU => {
                Self::i8x16_sub_sat_u(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I8x16MinS => {
                Self::i8x16_min_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I8x16MinU => {
                Self::i8x16_min_u(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I8x16MaxS => {
                Self::i8x16_max_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I8x16MaxU => {
                Self::i8x16_max_u(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I8x16RoundingAverageU => {
                Self::i8x16_rounding_average_u(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I16x8Q15MulRSatS => {
                Self::i16x8_q15_mul_r_sat_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I16x8SConvertI32x4 => {
                Self::i16x8_s_convert_i32x4(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I16x8UConvertI32x4 => {
                Self::i16x8_u_convert_i32x4(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I16x8Add => {
                Self::i16x8_add(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I16x8AddSatS => {
                Self::i16x8_add_sat_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I16x8AddSatU => {
                Self::i16x8_add_sat_u(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I16x8Sub => {
                Self::i16x8_sub(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I16x8SubSatS => {
                Self::i16x8_sub_sat_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I16x8SubSatU => {
                Self::i16x8_sub_sat_u(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I16x8Mul => {
                Self::i16x8_mul(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I16x8MinS => {
                Self::i16x8_min_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I16x8MinU => {
                Self::i16x8_min_u(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I16x8MaxS => {
                Self::i16x8_max_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I16x8MaxU => {
                Self::i16x8_max_u(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I16x8RoundingAverageU => {
                Self::i16x8_rounding_average_u(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I32x4Add => {
                Self::i32x4_add(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I32x4Sub => {
                Self::i32x4_sub(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I32x4Mul => {
                Self::i32x4_mul(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I32x4MinS => {
                Self::i32x4_min_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I32x4MinU => {
                Self::i32x4_min_u(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I32x4MaxS => {
                Self::i32x4_max_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I32x4MaxU => {
                Self::i32x4_max_u(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I32x4DotI16x8S => {
                Self::i32x4_dot_i16x8_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I64x2Add => {
                Self::i64x2_add(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I64x2Sub => {
                Self::i64x2_sub(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I64x2Mul => {
                Self::i64x2_mul(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I64x2Eq => {
                Self::i64x2_eq(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I64x2Ne => {
                Self::i64x2_ne(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I64x2GtS => {
                Self::i64x2_gt_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I64x2GeS => {
                Self::i64x2_ge_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F32x4Add => {
                Self::f32x4_add(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F32x4Sub => {
                Self::f32x4_sub(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F32x4Mul => {
                Self::f32x4_mul(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F32x4Div => {
                Self::f32x4_div(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F32x4Min => {
                Self::f32x4_min(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F32x4Max => {
                Self::f32x4_max(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F32x4Pmin => {
                Self::f32x4_pmin(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F32x4Pmax => {
                Self::f32x4_pmax(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F64x2Add => {
                Self::f64x2_add(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F64x2Sub => {
                Self::f64x2_sub(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F64x2Mul => {
                Self::f64x2_mul(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F64x2Div => {
                Self::f64x2_div(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F64x2Min => {
                Self::f64x2_min(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F64x2Max => {
                Self::f64x2_max(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F64x2Pmin => {
                Self::f64x2_pmin(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F64x2Pmax => {
                Self::f64x2_pmax(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F32x4RelaxedMin => {
                Self::f32x4_relaxed_min(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F32x4RelaxedMax => {
                Self::f32x4_relaxed_max(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F64x2RelaxedMin => {
                Self::f64x2_relaxed_min(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F64x2RelaxedMax => {
                Self::f64x2_relaxed_max(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I16x8RelaxedQ15MulRS => {
                Self::i16x8_relaxed_q15_mul_rs(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I16x8DotI8x16I7x16S => {
                Self::i16x8_dot_i8x16_i7x16_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I16x8ExtMulLowI8x16S => {
                Self::i16x8_ext_mul_low_i8x16_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I16x8ExtMulHighI8x16S => {
                Self::i16x8_ext_mul_high_i8x16_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I16x8ExtMulLowI8x16U => {
                Self::i16x8_ext_mul_low_i8x16_u(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I16x8ExtMulHighI8x16U => {
                Self::i16x8_ext_mul_high_i8x16_u(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I32x4ExtMulLowI16x8S => {
                Self::i32x4_ext_mul_low_i16x8_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I32x4ExtMulHighI16x8S => {
                Self::i32x4_ext_mul_high_i16x8_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I32x4ExtMulLowI16x8U => {
                Self::i32x4_ext_mul_low_i16x8_u(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I32x4ExtMulHighI16x8U => {
                Self::i32x4_ext_mul_high_i16x8_u(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I64x2ExtMulLowI32x4S => {
                Self::i64x2_ext_mul_low_i32x4_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I64x2ExtMulHighI32x4S => {
                Self::i64x2_ext_mul_high_i32x4_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I64x2ExtMulLowI32x4U => {
                Self::i64x2_ext_mul_low_i32x4_u(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I64x2ExtMulHighI32x4U => {
                Self::i64x2_ext_mul_high_i32x4_u(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I8x16Swizzle => {
                Self::i8x16_swizzle(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I8x16RelaxedSwizzle => {
                Self::i8x16_relaxed_swizzle(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F16x8Add => {
                Self::f16x8_add(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F16x8Sub => {
                Self::f16x8_sub(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F16x8Mul => {
                Self::f16x8_mul(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F16x8Div => {
                Self::f16x8_div(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F16x8Min => {
                Self::f16x8_min(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F16x8Max => {
                Self::f16x8_max(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F16x8Pmin => {
                Self::f16x8_pmin(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F16x8Pmax => {
                Self::f16x8_pmax(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F16x8Eq => {
                Self::f16x8_eq(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F16x8Ne => {
                Self::f16x8_ne(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F16x8Lt => {
                Self::f16x8_lt(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::F16x8Le => {
                Self::f16x8_le(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I32x4AddPairwise => {
                Self::i32x4_add_pairwise(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I32x4DotI8x16S => {
                Self::i32x4_dot_i8x16_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<128>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I8x16Shl => {
                Self::i8x16_shl(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<32>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I8x16ShrS => {
                Self::i8x16_shr_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<32>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I8x16ShrU => {
                Self::i8x16_shr_u(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<32>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I16x8Shl => {
                Self::i16x8_shl(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<32>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I16x8ShrS => {
                Self::i16x8_shr_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<32>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I16x8ShrU => {
                Self::i16x8_shr_u(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<32>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I32x4Shl => {
                Self::i32x4_shl(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<32>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I32x4ShrS => {
                Self::i32x4_shr_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<32>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I32x4ShrU => {
                Self::i32x4_shr_u(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<32>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I64x2Shl => {
                Self::i64x2_shl(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<32>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I64x2ShrS => {
                Self::i64x2_shr_s(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<32>>::from_op_index(right),
                )
                .base
            }
            TSBinop::I64x2ShrU => {
                Self::i64x2_shr_u(
                    this,
                    V::<WordWithBits<128>>::from_op_index(left),
                    V::<WordWithBits<32>>::from_op_index(right),
                )
                .base
            }
            TSBinop::Word32BitwiseAnd => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::word32_bitwise_and(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord32::from_op_index(left),
                    ConstOrVWord32::from_op_index(right),
                )
                .base
            }
            TSBinop::Word64BitwiseAnd => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::word64_bitwise_and(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord64::from_op_index(left),
                    ConstOrVWord64::from_op_index(right),
                )
                .base
            }
            TSBinop::Word32BitwiseOr => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::word32_bitwise_or(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord32::from_op_index(left),
                    ConstOrVWord32::from_op_index(right),
                )
                .base
            }
            TSBinop::Word64BitwiseOr => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::word64_bitwise_or(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord64::from_op_index(left),
                    ConstOrVWord64::from_op_index(right),
                )
                .base
            }
            TSBinop::Word32BitwiseXor => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::word32_bitwise_xor(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord32::from_op_index(left),
                    ConstOrVWord32::from_op_index(right),
                )
                .base
            }
            TSBinop::Word64BitwiseXor => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::word64_bitwise_xor(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord64::from_op_index(left),
                    ConstOrVWord64::from_op_index(right),
                )
                .base
            }
            TSBinop::Word32Add => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::word32_add(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord32::from_op_index(left),
                    ConstOrVWord32::from_op_index(right),
                )
                .base
            }
            TSBinop::Word64Add => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::word64_add(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord64::from_op_index(left),
                    ConstOrVWord64::from_op_index(right),
                )
                .base
            }
            TSBinop::Word32Sub => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::word32_sub(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord32::from_op_index(left),
                    ConstOrVWord32::from_op_index(right),
                )
                .base
            }
            TSBinop::Word64Sub => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::word64_sub(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord64::from_op_index(left),
                    ConstOrVWord64::from_op_index(right),
                )
                .base
            }
            TSBinop::Word32Mul => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::word32_mul(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord32::from_op_index(left),
                    ConstOrVWord32::from_op_index(right),
                )
                .base
            }
            TSBinop::Word64Mul => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::word64_mul(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord64::from_op_index(left),
                    ConstOrVWord64::from_op_index(right),
                )
                .base
            }
            TSBinop::Int32MulOverflownBits => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::int32_mul_overflown_bits(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord32::from_op_index(left),
                    ConstOrVWord32::from_op_index(right),
                )
                .base
            }
            TSBinop::Int64MulOverflownBits => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::int64_mul_overflown_bits(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord64::from_op_index(left),
                    ConstOrVWord64::from_op_index(right),
                )
                .base
            }
            TSBinop::Int32Div => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::int32_div(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord32::from_op_index(left),
                    ConstOrVWord32::from_op_index(right),
                )
                .base
            }
            TSBinop::Int64Div => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::int64_div(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord64::from_op_index(left),
                    ConstOrVWord64::from_op_index(right),
                )
                .base
            }
            TSBinop::Int32Mod => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::int32_mod(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord32::from_op_index(left),
                    ConstOrVWord32::from_op_index(right),
                )
                .base
            }
            TSBinop::Int64Mod => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::int64_mod(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord64::from_op_index(left),
                    ConstOrVWord64::from_op_index(right),
                )
                .base
            }
            TSBinop::Uint32MulOverflownBits => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::uint32_mul_overflown_bits(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord32::from_op_index(left),
                    ConstOrVWord32::from_op_index(right),
                )
                .base
            }
            TSBinop::Uint64MulOverflownBits => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::uint64_mul_overflown_bits(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord64::from_op_index(left),
                    ConstOrVWord64::from_op_index(right),
                )
                .base
            }
            TSBinop::Uint32Div => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::uint32_div(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord32::from_op_index(left),
                    ConstOrVWord32::from_op_index(right),
                )
                .base
            }
            TSBinop::Uint64Div => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::uint64_div(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord64::from_op_index(left),
                    ConstOrVWord64::from_op_index(right),
                )
                .base
            }
            TSBinop::Uint32Mod => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::uint32_mod(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord32::from_op_index(left),
                    ConstOrVWord32::from_op_index(right),
                )
                .base
            }
            TSBinop::Uint64Mod => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::uint64_mod(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord64::from_op_index(left),
                    ConstOrVWord64::from_op_index(right),
                )
                .base
            }
            TSBinop::Word32ShiftLeft => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::word32_shift_left(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord32::from_op_index(left),
                    ConstOrVWord32::from_op_index(right),
                )
                .base
            }
            TSBinop::Word64ShiftLeft => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::word64_shift_left(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord64::from_op_index(left),
                    ConstOrVWord32::from_op_index(right),
                )
                .base
            }
            TSBinop::Word32ShiftRightLogical => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::word32_shift_right_logical(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord32::from_op_index(left),
                    ConstOrVWord32::from_op_index(right),
                )
                .base
            }
            TSBinop::Word64ShiftRightLogical => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::word64_shift_right_logical(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord64::from_op_index(left),
                    ConstOrVWord32::from_op_index(right),
                )
                .base
            }
            TSBinop::Word32ShiftRightArithmetic => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::word32_shift_right_arithmetic(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord32::from_op_index(left),
                    ConstOrVWord32::from_op_index(right),
                )
                .base
            }
            TSBinop::Word64ShiftRightArithmetic => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::word64_shift_right_arithmetic(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord64::from_op_index(left),
                    ConstOrVWord32::from_op_index(right),
                )
                .base
            }
            TSBinop::Word32RotateRight => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::word32_rotate_right(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord32::from_op_index(left),
                    ConstOrVWord32::from_op_index(right),
                )
                .base
            }
            TSBinop::Word64RotateRight => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::word64_rotate_right(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord64::from_op_index(left),
                    ConstOrVWord32::from_op_index(right),
                )
                .base
            }
            TSBinop::Int32AddCheckOverflow => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::int32_add_check_overflow(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord32::from_op_index(left),
                    ConstOrVWord32::from_op_index(right),
                )
                .base
            }
            TSBinop::Int64AddCheckOverflow => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::int64_add_check_overflow(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord64::from_op_index(left),
                    ConstOrVWord64::from_op_index(right),
                )
                .base
            }
            TSBinop::Int32SubCheckOverflow => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::int32_sub_check_overflow(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord32::from_op_index(left),
                    ConstOrVWord32::from_op_index(right),
                )
                .base
            }
            TSBinop::Int64SubCheckOverflow => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::int64_sub_check_overflow(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord64::from_op_index(left),
                    ConstOrVWord64::from_op_index(right),
                )
                .base
            }
            TSBinop::Int32MulCheckOverflow => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::int32_mul_check_overflow(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord32::from_op_index(left),
                    ConstOrVWord32::from_op_index(right),
                )
                .base
            }
            TSBinop::Int64MulCheckOverflow => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::int64_mul_check_overflow(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord64::from_op_index(left),
                    ConstOrVWord64::from_op_index(right),
                )
                .base
            }
            TSBinop::Word32Equal => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::word32_equal(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord32::from_op_index(left),
                    ConstOrVWord32::from_op_index(right),
                )
                .base
            }
            TSBinop::Word64Equal => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::word64_equal(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord64::from_op_index(left),
                    ConstOrVWord64::from_op_index(right),
                )
                .base
            }
            TSBinop::Word32NotEqual => {
                Self::word32_not_equal(
                    this,
                    V::<WordWithBits<32>>::from_op_index(left),
                    V::<WordWithBits<32>>::from_op_index(right),
                )
                .base
            }
            TSBinop::Word64NotEqual => {
                Self::word64_not_equal(
                    this,
                    V::<WordWithBits<64>>::from_op_index(left),
                    V::<WordWithBits<64>>::from_op_index(right),
                )
                .base
            }
            TSBinop::Int32LessThan => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::int32_less_than(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord32::from_op_index(left),
                    ConstOrVWord32::from_op_index(right),
                )
                .base
            }
            TSBinop::Int32LessThanOrEqual => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::int32_less_than_or_equal(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord32::from_op_index(left),
                    ConstOrVWord32::from_op_index(right),
                )
                .base
            }
            TSBinop::Uint32LessThan => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::uint32_less_than(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord32::from_op_index(left),
                    ConstOrVWord32::from_op_index(right),
                )
                .base
            }
            TSBinop::Uint32LessThanOrEqual => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::uint32_less_than_or_equal(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord32::from_op_index(left),
                    ConstOrVWord32::from_op_index(right),
                )
                .base
            }
            TSBinop::Int32GreaterThanOrEqual => {
                Self::int32_greater_than_or_equal(
                    this,
                    V::<WordWithBits<32>>::from_op_index(left),
                    V::<WordWithBits<32>>::from_op_index(right),
                )
                .base
            }
            TSBinop::Int32GreaterThan => {
                Self::int32_greater_than(
                    this,
                    V::<WordWithBits<32>>::from_op_index(left),
                    V::<WordWithBits<32>>::from_op_index(right),
                )
                .base
            }
            TSBinop::Uint32GreaterThanOrEqual => {
                Self::uint32_greater_than_or_equal(
                    this,
                    V::<WordWithBits<32>>::from_op_index(left),
                    V::<WordWithBits<32>>::from_op_index(right),
                )
                .base
            }
            TSBinop::Uint32GreaterThan => {
                Self::uint32_greater_than(
                    this,
                    V::<WordWithBits<32>>::from_op_index(left),
                    V::<WordWithBits<32>>::from_op_index(right),
                )
                .base
            }
            TSBinop::Int64LessThan => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::int64_less_than(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord64::from_op_index(left),
                    ConstOrVWord64::from_op_index(right),
                )
                .base
            }
            TSBinop::Int64LessThanOrEqual => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::int64_less_than_or_equal(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord64::from_op_index(left),
                    ConstOrVWord64::from_op_index(right),
                )
                .base
            }
            TSBinop::Uint64LessThan => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::uint64_less_than(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord64::from_op_index(left),
                    ConstOrVWord64::from_op_index(right),
                )
                .base
            }
            TSBinop::Uint64LessThanOrEqual => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::uint64_less_than_or_equal(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVWord64::from_op_index(left),
                    ConstOrVWord64::from_op_index(right),
                )
                .base
            }
            TSBinop::Int64GreaterThanOrEqual => {
                Self::int64_greater_than_or_equal(
                    this,
                    V::<WordWithBits<64>>::from_op_index(left),
                    V::<WordWithBits<64>>::from_op_index(right),
                )
                .base
            }
            TSBinop::Int64GreaterThan => {
                Self::int64_greater_than(
                    this,
                    V::<WordWithBits<64>>::from_op_index(left),
                    V::<WordWithBits<64>>::from_op_index(right),
                )
                .base
            }
            TSBinop::Uint64GreaterThanOrEqual => {
                Self::uint64_greater_than_or_equal(
                    this,
                    V::<WordWithBits<64>>::from_op_index(left),
                    V::<WordWithBits<64>>::from_op_index(right),
                )
                .base
            }
            TSBinop::Uint64GreaterThan => {
                Self::uint64_greater_than(
                    this,
                    V::<WordWithBits<64>>::from_op_index(left),
                    V::<WordWithBits<64>>::from_op_index(right),
                )
                .base
            }
            TSBinop::Float64Add => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::float64_add(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVFloat64::from_op_index(left),
                    ConstOrVFloat64::from_op_index(right),
                )
                .base
            }
            TSBinop::Float32Add => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::float32_add(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVFloat32::from_op_index(left),
                    ConstOrVFloat32::from_op_index(right),
                )
                .base
            }
            TSBinop::Float64Sub => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::float64_sub(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVFloat64::from_op_index(left),
                    ConstOrVFloat64::from_op_index(right),
                )
                .base
            }
            TSBinop::Float32Sub => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::float32_sub(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVFloat32::from_op_index(left),
                    ConstOrVFloat32::from_op_index(right),
                )
                .base
            }
            TSBinop::Float64Mul => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::float64_mul(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVFloat64::from_op_index(left),
                    ConstOrVFloat64::from_op_index(right),
                )
                .base
            }
            TSBinop::Float32Mul => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::float32_mul(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVFloat32::from_op_index(left),
                    ConstOrVFloat32::from_op_index(right),
                )
                .base
            }
            TSBinop::Float64Div => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::float64_div(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVFloat64::from_op_index(left),
                    ConstOrVFloat64::from_op_index(right),
                )
                .base
            }
            TSBinop::Float32Div => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::float32_div(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVFloat32::from_op_index(left),
                    ConstOrVFloat32::from_op_index(right),
                )
                .base
            }
            TSBinop::Float64Equal => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::float64_equal(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVFloat64::from_op_index(left),
                    ConstOrVFloat64::from_op_index(right),
                )
                .base
            }
            TSBinop::Float64LessThan => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::float64_less_than(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVFloat64::from_op_index(left),
                    ConstOrVFloat64::from_op_index(right),
                )
                .base
            }
            TSBinop::Float64LessThanOrEqual => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::float64_less_than_or_equal(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVFloat64::from_op_index(left),
                    ConstOrVFloat64::from_op_index(right),
                )
                .base
            }
            TSBinop::Float32Equal => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::float32_equal(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVFloat32::from_op_index(left),
                    ConstOrVFloat32::from_op_index(right),
                )
                .base
            }
            TSBinop::Float32LessThan => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::float32_less_than(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVFloat32::from_op_index(left),
                    ConstOrVFloat32::from_op_index(right),
                )
                .base
            }
            TSBinop::Float32LessThanOrEqual => {
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::float32_less_than_or_equal(
                    &raw mut (*this).base.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                    ConstOrVFloat32::from_op_index(left),
                    ConstOrVFloat32::from_op_index(right),
                )
                .base
            }
        }
    }

    /// Some helpers to have the same interface as the Turbofan instruction
    /// selector test had.
    #[inline]
    pub unsafe fn int32_constant(this: *mut Self, c: i32) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::word32_constant_i32(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            c,
        )
    }

    #[inline]
    pub unsafe fn int64_constant(this: *mut Self, c: isize) -> V<WordWithBits<64>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::word64_constant_isize(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            c,
        )
    }

    #[inline]
    pub unsafe fn word32_binary_not(this: *mut Self, a: V<WordWithBits<32>>) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::word32_equal(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            ConstOrVWord32::from_v(a),
            ConstOrVWord32::new(0),
        )
    }

    #[inline]
    pub unsafe fn word32_not_equal(
        this: *mut Self,
        a: V<WordWithBits<32>>,
        b: V<WordWithBits<32>>,
    ) -> V<WordWithBits<32>> {
        Self::word32_binary_not(
            this,
            AssemblerOpInterface::<
                ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
            >::word32_equal(
                &raw mut (*this).base.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                    >,
                ConstOrVWord32::from_v(a),
                ConstOrVWord32::from_v(b),
            ),
        )
    }

    #[inline]
    pub unsafe fn word64_not_equal(
        this: *mut Self,
        a: V<WordWithBits<64>>,
        b: V<WordWithBits<64>>,
    ) -> V<WordWithBits<32>> {
        Self::word32_binary_not(
            this,
            AssemblerOpInterface::<
                ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
            >::word64_equal(
                &raw mut (*this).base.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                    >,
                ConstOrVWord64::from_v(a),
                ConstOrVWord64::from_v(b),
            ),
        )
    }

    #[inline]
    pub unsafe fn int32_greater_than_or_equal(
        this: *mut Self,
        a: V<WordWithBits<32>>,
        b: V<WordWithBits<32>>,
    ) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::int32_less_than_or_equal(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            ConstOrVWord32::from_v(b),
            ConstOrVWord32::from_v(a),
        )
    }

    #[inline]
    pub unsafe fn uint32_greater_than_or_equal(
        this: *mut Self,
        a: V<WordWithBits<32>>,
        b: V<WordWithBits<32>>,
    ) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::uint32_less_than_or_equal(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            ConstOrVWord32::from_v(b),
            ConstOrVWord32::from_v(a),
        )
    }

    #[inline]
    pub unsafe fn int32_greater_than(
        this: *mut Self,
        a: V<WordWithBits<32>>,
        b: V<WordWithBits<32>>,
    ) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::int32_less_than(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            ConstOrVWord32::from_v(b),
            ConstOrVWord32::from_v(a),
        )
    }

    #[inline]
    pub unsafe fn uint32_greater_than(
        this: *mut Self,
        a: V<WordWithBits<32>>,
        b: V<WordWithBits<32>>,
    ) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::uint32_less_than(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            ConstOrVWord32::from_v(b),
            ConstOrVWord32::from_v(a),
        )
    }

    #[inline]
    pub unsafe fn int64_greater_than_or_equal(
        this: *mut Self,
        a: V<WordWithBits<64>>,
        b: V<WordWithBits<64>>,
    ) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::int64_less_than_or_equal(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            ConstOrVWord64::from_v(b),
            ConstOrVWord64::from_v(a),
        )
    }

    #[inline]
    pub unsafe fn uint64_greater_than_or_equal(
        this: *mut Self,
        a: V<WordWithBits<64>>,
        b: V<WordWithBits<64>>,
    ) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::uint64_less_than_or_equal(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            ConstOrVWord64::from_v(b),
            ConstOrVWord64::from_v(a),
        )
    }

    #[inline]
    pub unsafe fn int64_greater_than(
        this: *mut Self,
        a: V<WordWithBits<64>>,
        b: V<WordWithBits<64>>,
    ) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::int64_less_than(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            ConstOrVWord64::from_v(b),
            ConstOrVWord64::from_v(a),
        )
    }

    #[inline]
    pub unsafe fn uint64_greater_than(
        this: *mut Self,
        a: V<WordWithBits<64>>,
        b: V<WordWithBits<64>>,
    ) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::uint64_less_than(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            ConstOrVWord64::from_v(b),
            ConstOrVWord64::from_v(a),
        )
    }

    #[inline]
    pub unsafe fn parameter(this: *mut Self, index: i32) -> OpIndex {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::parameter_register_representation(
            &raw mut (*(this as *mut AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer))
                .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            index,
            RegisterRepresentation::from_machine_type(CallDescriptor::get_parameter_type(
                Self::call_descriptor(this),
                index as usize,
            )),
            std::ptr::null::<i8>(),
        )
    }

    #[inline]
    pub unsafe fn parameter_word_with_bits<const N: usize>(this: *mut Self, index: i32) -> V<WordWithBits<N>> {
        let rep = RegisterRepresentation::from_machine_type(CallDescriptor::get_parameter_type(
            Self::call_descriptor(this),
            index as usize,
        ));
        V::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::parameter_register_representation(
            &raw mut (*(this as *mut AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer))
                .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            index,
            rep,
            std::ptr::null::<i8>(),
        ))
    }

    #[inline]
    pub unsafe fn phi_op_index(
        this: *mut Self,
        rep: MachineRepresentation,
        inputs: OpIndex,
        inputs_3: OpIndex,
    ) -> OpIndex {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::phi_op_index_initializer_list(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            initializer_list::<OpIndex> {
                __begin: &[inputs, inputs_3] as *const [OpIndex; 2] as *const OpIndex,
                __size: 2,
            },
            RegisterRepresentation::from_machine_representation(rep),
        )
    }

    #[inline]
    pub unsafe fn phi_void(this: *mut Self, rep: MachineRepresentation, inputs: OpIndex) -> OpIndex {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::phi_op_index_initializer_list(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            initializer_list::<OpIndex> { __begin: &[inputs] as *const [OpIndex; 1] as *const OpIndex, __size: 1 },
            RegisterRepresentation::from_machine_representation(rep),
        )
    }

    #[inline]
    pub unsafe fn load_with_index(this: *mut Self, type_: MachineType, base: OpIndex, index: OpIndex) -> OpIndex {
        let mem_rep = MemoryRepresentation::from_machine_type(type_);
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::load_optional_op_index_register_representation(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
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
    pub unsafe fn load(this: *mut Self, type_: MachineType, base: OpIndex) -> OpIndex {
        let mem_rep = MemoryRepresentation::from_machine_type(type_);
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::load(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            base,
            LoadOpKind::raw_aligned(),
            mem_rep,
            0,
        )
    }

    #[inline]
    pub unsafe fn load_immutable(this: *mut Self, type_: MachineType, base: OpIndex, index: OpIndex) -> OpIndex {
        let mem_rep = MemoryRepresentation::from_machine_type(type_);
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::load_optional_op_index(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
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
        this: *mut Self,
        rep: MachineRepresentation,
        base: OpIndex,
        index: OpIndex,
        value: OpIndex,
        write_barrier: WriteBarrierKind,
    ) {
        let mem_rep = MemoryRepresentation::from_machine_representation(rep);
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::store_optional_op_index(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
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
    pub unsafe fn projection(this: *mut Self, input: OpIndex, index: i32) -> OpIndex {
        let input_op = Graph::get_mut(
            AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::output_graph(
                this as *const AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            ),
            input,
        ) as *const Operation;
        let tuple = Operation::try_cast::<MakeTupleOp, { OperationT::<MakeTupleOp>::OPCODE as u8 }>(input_op);
        if !tuple.is_null() {
            return OperationT::<MakeTupleOp>::input_const_usize_2(
                tuple as *const OperationT<MakeTupleOp>,
                index as usize,
            )
            .base;
        }
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::projection_any_any(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            V::<Any>::from_op_index(input),
            index as u16,
            *Operation::outputs_rep(input_op).index(index as usize),
        )
        .base
    }

    #[inline]
    pub unsafe fn i16x8_splat(this: *mut Self, input: OpIndex) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_splat(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            V::<Any>::from_op_index(input),
            Simd128SplatOpKind::I16x8,
        )
    }

    #[inline]
    pub unsafe fn i32x4_splat(this: *mut Self, input: OpIndex) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_splat(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            V::<Any>::from_op_index(input),
            Simd128SplatOpKind::I32x4,
        )
    }

    #[inline]
    pub unsafe fn i64x2_splat(this: *mut Self, input: OpIndex) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_splat(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            V::<Any>::from_op_index(input),
            Simd128SplatOpKind::I64x2,
        )
    }

    #[inline]
    pub unsafe fn i8x16_splat(this: *mut Self, input: OpIndex) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_splat(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            V::<Any>::from_op_index(input),
            Simd128SplatOpKind::I8x16,
        )
    }

    #[inline]
    pub unsafe fn f16x8_add(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F16x8Add,
        )
    }

    #[inline]
    pub unsafe fn f16x8_div(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F16x8Div,
        )
    }

    #[inline]
    pub unsafe fn f16x8_eq(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F16x8Eq,
        )
    }

    #[inline]
    pub unsafe fn f16x8_le(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F16x8Le,
        )
    }

    #[inline]
    pub unsafe fn f16x8_lt(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F16x8Lt,
        )
    }

    #[inline]
    pub unsafe fn f16x8_max(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F16x8Max,
        )
    }

    #[inline]
    pub unsafe fn f16x8_min(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F16x8Min,
        )
    }

    #[inline]
    pub unsafe fn f16x8_mul(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F16x8Mul,
        )
    }

    #[inline]
    pub unsafe fn f16x8_ne(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F16x8Ne,
        )
    }

    #[inline]
    pub unsafe fn f16x8_pmax(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F16x8Pmax,
        )
    }

    #[inline]
    pub unsafe fn f16x8_pmin(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F16x8Pmin,
        )
    }

    #[inline]
    pub unsafe fn f16x8_sub(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F16x8Sub,
        )
    }

    #[inline]
    pub unsafe fn f32x4_add(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F32x4Add,
        )
    }

    #[inline]
    pub unsafe fn f32x4_div(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F32x4Div,
        )
    }

    #[inline]
    pub unsafe fn f32x4_eq(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F32x4Eq,
        )
    }

    #[inline]
    pub unsafe fn f32x4_le(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F32x4Le,
        )
    }

    #[inline]
    pub unsafe fn f32x4_lt(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F32x4Lt,
        )
    }

    #[inline]
    pub unsafe fn f32x4_max(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F32x4Max,
        )
    }

    #[inline]
    pub unsafe fn f32x4_min(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F32x4Min,
        )
    }

    #[inline]
    pub unsafe fn f32x4_mul(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F32x4Mul,
        )
    }

    #[inline]
    pub unsafe fn f32x4_ne(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F32x4Ne,
        )
    }

    #[inline]
    pub unsafe fn f32x4_pmax(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F32x4Pmax,
        )
    }

    #[inline]
    pub unsafe fn f32x4_pmin(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F32x4Pmin,
        )
    }

    #[inline]
    pub unsafe fn f32x4_relaxed_max(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F32x4RelaxedMax,
        )
    }

    #[inline]
    pub unsafe fn f32x4_relaxed_min(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F32x4RelaxedMin,
        )
    }

    #[inline]
    pub unsafe fn f32x4_sub(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F32x4Sub,
        )
    }

    #[inline]
    pub unsafe fn f64x2_add(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F64x2Add,
        )
    }

    #[inline]
    pub unsafe fn f64x2_div(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F64x2Div,
        )
    }

    #[inline]
    pub unsafe fn f64x2_eq(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F64x2Eq,
        )
    }

    #[inline]
    pub unsafe fn f64x2_le(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F64x2Le,
        )
    }

    #[inline]
    pub unsafe fn f64x2_lt(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F64x2Lt,
        )
    }

    #[inline]
    pub unsafe fn f64x2_max(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F64x2Max,
        )
    }

    #[inline]
    pub unsafe fn f64x2_min(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F64x2Min,
        )
    }

    #[inline]
    pub unsafe fn f64x2_mul(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F64x2Mul,
        )
    }

    #[inline]
    pub unsafe fn f64x2_ne(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F64x2Ne,
        )
    }

    #[inline]
    pub unsafe fn f64x2_pmax(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F64x2Pmax,
        )
    }

    #[inline]
    pub unsafe fn f64x2_pmin(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F64x2Pmin,
        )
    }

    #[inline]
    pub unsafe fn f64x2_relaxed_max(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F64x2RelaxedMax,
        )
    }

    #[inline]
    pub unsafe fn f64x2_relaxed_min(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F64x2RelaxedMin,
        )
    }

    #[inline]
    pub unsafe fn f64x2_sub(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::F64x2Sub,
        )
    }

    #[inline]
    pub unsafe fn i16x8_add(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I16x8Add,
        )
    }

    #[inline]
    pub unsafe fn i16x8_add_sat_s(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I16x8AddSatS,
        )
    }

    #[inline]
    pub unsafe fn i16x8_add_sat_u(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I16x8AddSatU,
        )
    }

    #[inline]
    pub unsafe fn i16x8_dot_i8x16_i7x16_s(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I16x8DotI8x16I7x16S,
        )
    }

    #[inline]
    pub unsafe fn i16x8_eq(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I16x8Eq,
        )
    }

    #[inline]
    pub unsafe fn i16x8_ext_mul_high_i8x16_s(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I16x8ExtMulHighI8x16S,
        )
    }

    #[inline]
    pub unsafe fn i16x8_ext_mul_high_i8x16_u(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I16x8ExtMulHighI8x16U,
        )
    }

    #[inline]
    pub unsafe fn i16x8_ext_mul_low_i8x16_s(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I16x8ExtMulLowI8x16S,
        )
    }

    #[inline]
    pub unsafe fn i16x8_ext_mul_low_i8x16_u(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I16x8ExtMulLowI8x16U,
        )
    }

    #[inline]
    pub unsafe fn i16x8_ge_s(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I16x8GeS,
        )
    }

    #[inline]
    pub unsafe fn i16x8_ge_u(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I16x8GeU,
        )
    }

    #[inline]
    pub unsafe fn i16x8_gt_s(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I16x8GtS,
        )
    }

    #[inline]
    pub unsafe fn i16x8_gt_u(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I16x8GtU,
        )
    }

    #[inline]
    pub unsafe fn i16x8_max_s(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I16x8MaxS,
        )
    }

    #[inline]
    pub unsafe fn i16x8_max_u(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I16x8MaxU,
        )
    }

    #[inline]
    pub unsafe fn i16x8_min_s(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I16x8MinS,
        )
    }

    #[inline]
    pub unsafe fn i16x8_min_u(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I16x8MinU,
        )
    }

    #[inline]
    pub unsafe fn i16x8_mul(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I16x8Mul,
        )
    }

    #[inline]
    pub unsafe fn i16x8_ne(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I16x8Ne,
        )
    }

    #[inline]
    pub unsafe fn i16x8_q15_mul_r_sat_s(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I16x8Q15MulRSatS,
        )
    }

    #[inline]
    pub unsafe fn i16x8_relaxed_q15_mul_rs(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I16x8RelaxedQ15MulRS,
        )
    }

    #[inline]
    pub unsafe fn i16x8_rounding_average_u(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I16x8RoundingAverageU,
        )
    }

    #[inline]
    pub unsafe fn i16x8_s_convert_i32x4(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I16x8SConvertI32x4,
        )
    }

    #[inline]
    pub unsafe fn i16x8_sub(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I16x8Sub,
        )
    }

    #[inline]
    pub unsafe fn i16x8_sub_sat_s(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I16x8SubSatS,
        )
    }

    #[inline]
    pub unsafe fn i16x8_sub_sat_u(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I16x8SubSatU,
        )
    }

    #[inline]
    pub unsafe fn i16x8_u_convert_i32x4(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I16x8UConvertI32x4,
        )
    }

    #[inline]
    pub unsafe fn i32x4_add(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I32x4Add,
        )
    }

    #[inline]
    pub unsafe fn i32x4_add_pairwise(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I32x4AddPairwise,
        )
    }

    #[inline]
    pub unsafe fn i32x4_dot_i16x8_s(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I32x4DotI16x8S,
        )
    }

    #[inline]
    pub unsafe fn i32x4_dot_i8x16_s(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I32x4DotI8x16S,
        )
    }

    #[inline]
    pub unsafe fn i32x4_eq(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I32x4Eq,
        )
    }

    #[inline]
    pub unsafe fn i32x4_ext_mul_high_i16x8_s(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I32x4ExtMulHighI16x8S,
        )
    }

    #[inline]
    pub unsafe fn i32x4_ext_mul_high_i16x8_u(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I32x4ExtMulHighI16x8U,
        )
    }

    #[inline]
    pub unsafe fn i32x4_ext_mul_low_i16x8_s(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I32x4ExtMulLowI16x8S,
        )
    }

    #[inline]
    pub unsafe fn i32x4_ext_mul_low_i16x8_u(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I32x4ExtMulLowI16x8U,
        )
    }

    #[inline]
    pub unsafe fn i32x4_ge_s(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I32x4GeS,
        )
    }

    #[inline]
    pub unsafe fn i32x4_ge_u(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I32x4GeU,
        )
    }

    #[inline]
    pub unsafe fn i32x4_gt_s(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I32x4GtS,
        )
    }

    #[inline]
    pub unsafe fn i32x4_gt_u(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I32x4GtU,
        )
    }

    #[inline]
    pub unsafe fn i32x4_max_s(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I32x4MaxS,
        )
    }

    #[inline]
    pub unsafe fn i32x4_max_u(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I32x4MaxU,
        )
    }

    #[inline]
    pub unsafe fn i32x4_min_s(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I32x4MinS,
        )
    }

    #[inline]
    pub unsafe fn i32x4_min_u(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I32x4MinU,
        )
    }

    #[inline]
    pub unsafe fn i32x4_mul(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I32x4Mul,
        )
    }

    #[inline]
    pub unsafe fn i32x4_ne(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I32x4Ne,
        )
    }

    #[inline]
    pub unsafe fn i32x4_sub(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I32x4Sub,
        )
    }

    #[inline]
    pub unsafe fn i64x2_add(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I64x2Add,
        )
    }

    #[inline]
    pub unsafe fn i64x2_eq(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I64x2Eq,
        )
    }

    #[inline]
    pub unsafe fn i64x2_ext_mul_high_i32x4_s(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I64x2ExtMulHighI32x4S,
        )
    }

    #[inline]
    pub unsafe fn i64x2_ext_mul_high_i32x4_u(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I64x2ExtMulHighI32x4U,
        )
    }

    #[inline]
    pub unsafe fn i64x2_ext_mul_low_i32x4_s(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I64x2ExtMulLowI32x4S,
        )
    }

    #[inline]
    pub unsafe fn i64x2_ext_mul_low_i32x4_u(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I64x2ExtMulLowI32x4U,
        )
    }

    #[inline]
    pub unsafe fn i64x2_ge_s(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I64x2GeS,
        )
    }

    #[inline]
    pub unsafe fn i64x2_gt_s(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I64x2GtS,
        )
    }

    #[inline]
    pub unsafe fn i64x2_mul(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I64x2Mul,
        )
    }

    #[inline]
    pub unsafe fn i64x2_ne(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I64x2Ne,
        )
    }

    #[inline]
    pub unsafe fn i64x2_sub(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I64x2Sub,
        )
    }

    #[inline]
    pub unsafe fn i8x16_add(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I8x16Add,
        )
    }

    #[inline]
    pub unsafe fn i8x16_add_sat_s(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I8x16AddSatS,
        )
    }

    #[inline]
    pub unsafe fn i8x16_add_sat_u(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I8x16AddSatU,
        )
    }

    #[inline]
    pub unsafe fn i8x16_eq(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I8x16Eq,
        )
    }

    #[inline]
    pub unsafe fn i8x16_ge_s(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I8x16GeS,
        )
    }

    #[inline]
    pub unsafe fn i8x16_ge_u(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I8x16GeU,
        )
    }

    #[inline]
    pub unsafe fn i8x16_gt_s(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I8x16GtS,
        )
    }

    #[inline]
    pub unsafe fn i8x16_gt_u(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I8x16GtU,
        )
    }

    #[inline]
    pub unsafe fn i8x16_max_s(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I8x16MaxS,
        )
    }

    #[inline]
    pub unsafe fn i8x16_max_u(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I8x16MaxU,
        )
    }

    #[inline]
    pub unsafe fn i8x16_min_s(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I8x16MinS,
        )
    }

    #[inline]
    pub unsafe fn i8x16_min_u(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I8x16MinU,
        )
    }

    #[inline]
    pub unsafe fn i8x16_ne(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I8x16Ne,
        )
    }

    #[inline]
    pub unsafe fn i8x16_relaxed_swizzle(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I8x16RelaxedSwizzle,
        )
    }

    #[inline]
    pub unsafe fn i8x16_rounding_average_u(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I8x16RoundingAverageU,
        )
    }

    #[inline]
    pub unsafe fn i8x16_s_convert_i16x8(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I8x16SConvertI16x8,
        )
    }

    #[inline]
    pub unsafe fn i8x16_sub(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I8x16Sub,
        )
    }

    #[inline]
    pub unsafe fn i8x16_sub_sat_s(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I8x16SubSatS,
        )
    }

    #[inline]
    pub unsafe fn i8x16_sub_sat_u(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I8x16SubSatU,
        )
    }

    #[inline]
    pub unsafe fn i8x16_swizzle(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I8x16Swizzle,
        )
    }

    #[inline]
    pub unsafe fn i8x16_u_convert_i16x8(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::I8x16UConvertI16x8,
        )
    }

    #[inline]
    pub unsafe fn s128_and(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::S128And,
        )
    }

    #[inline]
    pub unsafe fn s128_and_not(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::S128AndNot,
        )
    }

    #[inline]
    pub unsafe fn s128_or(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::S128Or,
        )
    }

    #[inline]
    pub unsafe fn s128_xor(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_binop(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            left,
            right,
            Simd128BinopOpKind::S128Xor,
        )
    }

    #[inline]
    pub unsafe fn f16x8_ceil(this: *mut Self, input: V<WordWithBits<128>>) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_unary(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            input,
            Simd128UnaryOpKind::F16x8Ceil,
        )
    }

    #[inline]
    pub unsafe fn f16x8_floor(this: *mut Self, input: V<WordWithBits<128>>) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_unary(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            input,
            Simd128UnaryOpKind::F16x8Floor,
        )
    }

    #[inline]
    pub unsafe fn f16x8_nearest_int(this: *mut Self, input: V<WordWithBits<128>>) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_unary(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            input,
            Simd128UnaryOpKind::F16x8NearestInt,
        )
    }

    #[inline]
    pub unsafe fn f16x8_sqrt(this: *mut Self, input: V<WordWithBits<128>>) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_unary(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            input,
            Simd128UnaryOpKind::F16x8Sqrt,
        )
    }

    #[inline]
    pub unsafe fn f16x8_trunc(this: *mut Self, input: V<WordWithBits<128>>) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_unary(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            input,
            Simd128UnaryOpKind::F16x8Trunc,
        )
    }

    #[inline]
    pub unsafe fn f32x4_u_convert_i32x4(this: *mut Self, input: V<WordWithBits<128>>) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_unary(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            input,
            Simd128UnaryOpKind::F32x4UConvertI32x4,
        )
    }

    #[inline]
    pub unsafe fn f64x2_promote_low_f32x4(this: *mut Self, input: V<WordWithBits<128>>) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_unary(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            input,
            Simd128UnaryOpKind::F64x2PromoteLowF32x4,
        )
    }

    #[inline]
    pub unsafe fn i32x4_u_convert_i16x8_low(this: *mut Self, input: V<WordWithBits<128>>) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_unary(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            input,
            Simd128UnaryOpKind::I32x4UConvertI16x8Low,
        )
    }

    #[inline]
    pub unsafe fn i16x8_shl(
        this: *mut Self,
        input: V<WordWithBits<128>>,
        shift: V<WordWithBits<32>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_shift(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            input,
            shift,
            Simd128ShiftOpKind::I16x8Shl,
        )
    }

    #[inline]
    pub unsafe fn i16x8_shr_s(
        this: *mut Self,
        input: V<WordWithBits<128>>,
        shift: V<WordWithBits<32>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_shift(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            input,
            shift,
            Simd128ShiftOpKind::I16x8ShrS,
        )
    }

    #[inline]
    pub unsafe fn i16x8_shr_u(
        this: *mut Self,
        input: V<WordWithBits<128>>,
        shift: V<WordWithBits<32>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_shift(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            input,
            shift,
            Simd128ShiftOpKind::I16x8ShrU,
        )
    }

    #[inline]
    pub unsafe fn i32x4_shl(
        this: *mut Self,
        input: V<WordWithBits<128>>,
        shift: V<WordWithBits<32>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_shift(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            input,
            shift,
            Simd128ShiftOpKind::I32x4Shl,
        )
    }

    #[inline]
    pub unsafe fn i32x4_shr_s(
        this: *mut Self,
        input: V<WordWithBits<128>>,
        shift: V<WordWithBits<32>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_shift(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            input,
            shift,
            Simd128ShiftOpKind::I32x4ShrS,
        )
    }

    #[inline]
    pub unsafe fn i32x4_shr_u(
        this: *mut Self,
        input: V<WordWithBits<128>>,
        shift: V<WordWithBits<32>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_shift(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            input,
            shift,
            Simd128ShiftOpKind::I32x4ShrU,
        )
    }

    #[inline]
    pub unsafe fn i64x2_shl(
        this: *mut Self,
        input: V<WordWithBits<128>>,
        shift: V<WordWithBits<32>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_shift(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            input,
            shift,
            Simd128ShiftOpKind::I64x2Shl,
        )
    }

    #[inline]
    pub unsafe fn i64x2_shr_s(
        this: *mut Self,
        input: V<WordWithBits<128>>,
        shift: V<WordWithBits<32>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_shift(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            input,
            shift,
            Simd128ShiftOpKind::I64x2ShrS,
        )
    }

    #[inline]
    pub unsafe fn i64x2_shr_u(
        this: *mut Self,
        input: V<WordWithBits<128>>,
        shift: V<WordWithBits<32>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_shift(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            input,
            shift,
            Simd128ShiftOpKind::I64x2ShrU,
        )
    }

    #[inline]
    pub unsafe fn i8x16_shl(
        this: *mut Self,
        input: V<WordWithBits<128>>,
        shift: V<WordWithBits<32>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_shift(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            input,
            shift,
            Simd128ShiftOpKind::I8x16Shl,
        )
    }

    #[inline]
    pub unsafe fn i8x16_shr_s(
        this: *mut Self,
        input: V<WordWithBits<128>>,
        shift: V<WordWithBits<32>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_shift(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            input,
            shift,
            Simd128ShiftOpKind::I8x16ShrS,
        )
    }

    #[inline]
    pub unsafe fn i8x16_shr_u(
        this: *mut Self,
        input: V<WordWithBits<128>>,
        shift: V<WordWithBits<32>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::simd128_shift(
            &raw mut (*this).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            input,
            shift,
            Simd128ShiftOpKind::I8x16ShrU,
        )
    }

    #[inline]
    pub unsafe fn make_call_descriptor(
        this: *mut Self,
        zone: *mut Zone,
        return_type: MachineType,
    ) -> *mut CallDescriptor {
        let mut builder = SignatureBuilderMachineSignature::new(zone, 1, 0);
        SignatureBuilderMachineSignature::add_return(&raw mut builder, return_type);
        Self::make_simple_call_descriptor(zone, SignatureBuilderMachineSignature::get(&raw const builder))
    }

    #[inline]
    pub unsafe fn make_call_descriptor_machine_type_zone(
        this: *mut Self,
        zone: *mut Zone,
        return_type: MachineType,
        parameter_type: MachineType,
        parameter_type_4: MachineType,
        parameter_type_5: MachineType,
        parameter_type_6: MachineType,
    ) -> *mut CallDescriptor {
        let mut builder = SignatureBuilderMachineSignature::new(zone, 1, 4);
        SignatureBuilderMachineSignature::add_return(&raw mut builder, return_type);
        SignatureBuilderMachineSignature::add_param(&raw mut builder, parameter_type);
        SignatureBuilderMachineSignature::add_param(&raw mut builder, parameter_type_4);
        SignatureBuilderMachineSignature::add_param(&raw mut builder, parameter_type_5);
        SignatureBuilderMachineSignature::add_param(&raw mut builder, parameter_type_6);
        Self::make_simple_call_descriptor(zone, SignatureBuilderMachineSignature::get(&raw const builder))
    }

    #[inline]
    pub unsafe fn make_call_descriptor_machine_type_machine_type(
        this: *mut Self,
        zone: *mut Zone,
        return_type: MachineType,
        parameter_type: MachineType,
        parameter_type_4: MachineType,
        parameter_type_5: MachineType,
    ) -> *mut CallDescriptor {
        let mut builder = SignatureBuilderMachineSignature::new(zone, 1, 3);
        SignatureBuilderMachineSignature::add_return(&raw mut builder, return_type);
        SignatureBuilderMachineSignature::add_param(&raw mut builder, parameter_type);
        SignatureBuilderMachineSignature::add_param(&raw mut builder, parameter_type_4);
        SignatureBuilderMachineSignature::add_param(&raw mut builder, parameter_type_5);
        Self::make_simple_call_descriptor(zone, SignatureBuilderMachineSignature::get(&raw const builder))
    }

    #[inline]
    pub unsafe fn make_call_descriptor_zone(
        this: *mut Self,
        zone: *mut Zone,
        return_type: MachineType,
        parameter_type: MachineType,
        parameter_type_4: MachineType,
    ) -> *mut CallDescriptor {
        let mut builder = SignatureBuilderMachineSignature::new(zone, 1, 2);
        SignatureBuilderMachineSignature::add_return(&raw mut builder, return_type);
        SignatureBuilderMachineSignature::add_param(&raw mut builder, parameter_type);
        SignatureBuilderMachineSignature::add_param(&raw mut builder, parameter_type_4);
        Self::make_simple_call_descriptor(zone, SignatureBuilderMachineSignature::get(&raw const builder))
    }

    #[inline]
    pub unsafe fn make_call_descriptor_machine_type(
        this: *mut Self,
        zone: *mut Zone,
        return_type: MachineType,
        parameter_type: MachineType,
    ) -> *mut CallDescriptor {
        let mut builder = SignatureBuilderMachineSignature::new(zone, 1, 1);
        SignatureBuilderMachineSignature::add_return(&raw mut builder, return_type);
        SignatureBuilderMachineSignature::add_param(&raw mut builder, parameter_type);
        Self::make_simple_call_descriptor(zone, SignatureBuilderMachineSignature::get(&raw const builder))
    }

    #[inline]
    pub unsafe fn init(this: *mut Self) {
        // We reset the graph since the StreamBuilder is meant to create a new
        // fresh graph.
        Graph::reset(TurboshaftInstructionSelectorTest::graph((*this).test));
        // We bind a block right at the start so that test can start emitting
        // operations without always needing to bind a block first.
        let start_block = AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::new_block(
            this as *mut AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        );
        AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::bind(
            this as *mut AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            start_block,
        );
    }
}

impl rt::Destroy for StreamBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut StreamBuilder) { StreamBuilder::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTestStream {
    pub constants: MapConstant,
    pub immediates: MapConstant,
    pub instructions: deque<*mut Instruction>,
    pub instruction_blocks: *mut ZoneVector<*mut InstructionBlock>,
    pub doubles: SetI32Allocator,
    pub references: SetI32Allocator,
    pub virtual_registers: MapI32U32,
    pub deoptimization_entries: deque<*mut FrameStateDescriptor>,
}

impl TurboshaftInstructionSelectorTestStream {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { deque::<*mut Instruction>::size(&raw const (*this).instructions) }

    #[inline]
    pub unsafe fn index(this: *const Self, index: usize) -> *const Instruction {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_usize_usize(
                &raw mut gtest_ar,
                c"index".as_ptr(),
                c"size()".as_ptr(),
                &raw const index,
                &Self::size(this),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.h".as_ptr(),
                        597,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        *deque::<*mut Instruction>::index_const::<64>(&raw const (*this).instructions, index)
    }

    #[inline]
    pub unsafe fn block_at(this: *mut Self, index: usize) -> *const InstructionBlock {
        *ZoneVector::<*mut InstructionBlock>::at((*this).instruction_blocks, index)
    }

    #[inline]
    pub unsafe fn is_double(this: *const Self, index: OpIndex) -> bool {
        Self::is_double_i32(this, Self::to_vreg_op_index(this, index))
    }

    #[inline]
    pub unsafe fn is_reference(this: *const Self, index: OpIndex) -> bool {
        Self::is_reference_i32(this, Self::to_vreg_op_index(this, index))
    }

    #[inline]
    pub unsafe fn to_float32(this: *const Self, operand: *const InstructionOperand) -> f32 {
        Self::to_constant(this, operand).to_float32()
    }

    #[inline]
    pub unsafe fn to_int32(this: *const Self, operand: *const InstructionOperand) -> i32 {
        Self::to_constant(this, operand).to_int32()
    }

    #[inline]
    pub unsafe fn to_vreg(this: *const Self, operand: *const InstructionOperand) -> i32 {
        if (*operand).is_constant() {
            return (*ConstantOperand::cast_2(operand)).virtual_register();
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<InstructionOperandKind, InstructionOperandKind>(
                &raw mut gtest_ar,
                c"InstructionOperand::UNALLOCATED".as_ptr(),
                c"operand->kind()".as_ptr(),
                &InstructionOperandKind::UNALLOCATED,
                &(*operand).kind(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.h".as_ptr(),
                        648,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        (*UnallocatedOperand::cast_2(operand)).virtual_register()
    }

    #[inline]
    pub unsafe fn is_double_i32(this: *const Self, virtual_register: i32) -> bool {
        ne_tree_const_iterator::<i32, __tree_node_2<i32>>(
            SetI32Allocator::find_const_2(&raw const (*this).doubles, &raw const virtual_register),
            SetI32Allocator::end_const_2(&raw const (*this).doubles),
        )
    }

    #[inline]
    pub unsafe fn is_reference_i32(this: *const Self, virtual_register: i32) -> bool {
        ne_tree_const_iterator::<i32, __tree_node_2<i32>>(
            SetI32Allocator::find_const_2(&raw const (*this).references, &raw const virtual_register),
            SetI32Allocator::end_const_2(&raw const (*this).references),
        )
    }

    #[inline]
    pub unsafe fn to_constant(this: *const Self, operand: *const InstructionOperand) -> Constant {
        let i: __map_const_iterator<TreeConstIteratorI32ValueTypeConstant>;
        if (*operand).is_constant() {
            i = MapConstant::find_const(
                &raw const (*this).constants,
                &(*ConstantOperand::cast_2(operand)).virtual_register(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"ConstantOperand::cast(operand)->virtual_register()".as_ptr(),
                    c"i->first".as_ptr(),
                    &(*ConstantOperand::cast_2(operand)).virtual_register(),
                    &raw const (*__map_const_iterator::<TreeConstIteratorI32ValueTypeConstant>::arrow(&raw const i))
                        .first,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.h"
                                .as_ptr(),
                            686,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(eq_tree_const_iterator::<
                            i32,
                            Constant,
                            TreeNodeConstant,
                        >(
                            MapConstant::end_const(&raw const (*this).constants),
                            i
                        )),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data:
                                    c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.h"
                                        .as_ptr(),
                                __size: 80,
                                _of: std::marker::PhantomData,
                            },
                            687,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"constants_.end() == i".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        } else {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<InstructionOperandKind, InstructionOperandKind>(
                    &raw mut gtest_ar,
                    c"InstructionOperand::IMMEDIATE".as_ptr(),
                    c"operand->kind()".as_ptr(),
                    &InstructionOperandKind::IMMEDIATE,
                    &(*operand).kind(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.h"
                                .as_ptr(),
                            689,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            let imm = ImmediateOperand::cast_2(operand);
            if matches!((*imm).type_(), ImmediateType::INLINE_INT32) {
                return {
                    rt::local!(v = Constant::construct((*imm).inline_int32_value()));
                    *v
                };
            } else if matches!((*imm).type_(), ImmediateType::INLINE_INT64) {
                return Constant::new((*imm).inline_int64_value());
            }
            i = MapConstant::find_const(&raw const (*this).immediates, &(*imm).indexed_value());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"imm->indexed_value()".as_ptr(),
                    c"i->first".as_ptr(),
                    &(*imm).indexed_value(),
                    &raw const (*__map_const_iterator::<TreeConstIteratorI32ValueTypeConstant>::arrow(&raw const i))
                        .first,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.h"
                                .as_ptr(),
                            697,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(eq_tree_const_iterator::<
                            i32,
                            Constant,
                            TreeNodeConstant,
                        >(
                            MapConstant::end_const(&raw const (*this).immediates),
                            i
                        )),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data:
                                    c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.h"
                                        .as_ptr(),
                                __size: 80,
                                _of: std::marker::PhantomData,
                            },
                            698,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"immediates_.end() == i".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        (*__map_const_iterator::<TreeConstIteratorI32ValueTypeConstant>::arrow(&raw const i)).second
    }
}

impl rt::Destroy for TurboshaftInstructionSelectorTestStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut TurboshaftInstructionSelectorTestStream) {
        TurboshaftInstructionSelectorTestStream::destroy(this)
    }
}

impl TurboshaftInstructionSelectorTest {
    #[inline]
    pub unsafe fn set_up(this: *mut Self) {
        {
            let mut t = rt::room!(AssemblerOptions);
            let a = AssemblerOptions::default((*this).isolate);
            UniquePtrPipelineData::assign_move_unique_ptr_move(
                &raw mut (*this).pipeline_data,
                &mut rt::scoped(make_unique_0_pipeline_data(
                    &raw mut (*this).zone_stats,
                    TurboshaftPipelineKind::JS,
                    (*this).isolate,
                    std::ptr::null_mut::<OptimizedCompilationInfo>(),
                    {
                        t = { a };
                        &raw const t
                    },
                    NO_SOURCE_POSITION,
                ))
                .0,
            );
        }
        PipelineData::initialize_graph_component(
            (*this).pipeline_data.arrow(),
            std::ptr::null_mut::<SourcePositionTable>(),
            GraphOrigin::PureTurboshaft,
        );
    }

    #[inline]
    pub unsafe fn tear_down(this: *mut Self) {
        UniquePtrPipelineData::reset::<()>(&raw mut (*this).pipeline_data, std::ptr::null_mut::<PipelineData>());
    }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut PipelineData { (*this).pipeline_data.get() }
}

impl StreamBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::destroy(
            this as *mut AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        );
    }
}

impl TurboshaftInstructionSelectorTestStream {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MapConstant::construct(&raw mut (*this).constants);
        MapConstant::construct(&raw mut (*this).immediates);
        (*this).instructions = deque::<*mut Instruction>::new();
        SetI32Allocator::construct(&raw mut (*this).doubles);
        SetI32Allocator::construct(&raw mut (*this).references);
        MapI32U32::construct(&raw mut (*this).virtual_registers);
        (*this).deoptimization_entries = deque::<*mut FrameStateDescriptor>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        deque::<*mut FrameStateDescriptor>::destroy::<64, 64>(&raw mut (*this).deoptimization_entries);
        MapI32U32::destroy::<TreeNodeI32U32, ()>(&raw mut (*this).virtual_registers);
        SetI32Allocator::destroy_2(&raw mut (*this).references);
        SetI32Allocator::destroy_2(&raw mut (*this).doubles);
        deque::<*mut Instruction>::destroy::<64, 64>(&raw mut (*this).instructions);
        MapConstant::destroy_4::<allocator<TreeNodeConstant>>(&raw mut (*this).immediates);
        MapConstant::destroy_4::<allocator<TreeNodeConstant>>(&raw mut (*this).constants);
    }
}

impl TurboshaftInstructionSelectorTest {
    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut Graph { PipelineData::graph((*this).pipeline_data.arrow()) }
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
    type_info: std::ptr::null(),
    slots: TurboshaftInstructionSelectorTestVtable {
        destroy: TurboshaftInstructionSelectorTest::destroy,
        delete: |p0| unsafe {
            TurboshaftInstructionSelectorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: TurboshaftInstructionSelectorTest::set_up,
        tear_down: TurboshaftInstructionSelectorTest::tear_down,
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTestWithParamVtable<T> {
    pub base_turboshaft_instruction_selector_test: TurboshaftInstructionSelectorTest,
    pub base_with_param_interface: WithParamInterface_2<T>,
    pub _of: std::marker::PhantomData<T>,
}

impl TurboshaftInstructionSelectorTestWithParamVtable<MachineType> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TurboshaftInstructionSelectorTest::construct(this as *mut TurboshaftInstructionSelectorTest);
        (*this).base_with_param_interface = WithParamInterface_2::<MachineType>::new();
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_MACHINE_TYPE_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base_with_param_interface.vptr =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_MACHINE_TYPE_VTABLE.0.1.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithParamInterface_2::<MachineType>::destroy(&raw mut (*this).base_with_param_interface);
        TurboshaftInstructionSelectorTest::destroy(this as *mut TurboshaftInstructionSelectorTest);
    }
}

impl TurboshaftInstructionSelectorTestWithParamVtable<BinaryOperation> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TurboshaftInstructionSelectorTest::construct(this as *mut TurboshaftInstructionSelectorTest);
        (*this).base_with_param_interface = WithParamInterface_2::<BinaryOperation>::new();
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_BINARY_OPERATION_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base_with_param_interface.vptr =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_BINARY_OPERATION_VTABLE.0.1.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithParamInterface_2::<BinaryOperation>::destroy(&raw mut (*this).base_with_param_interface);
        TurboshaftInstructionSelectorTest::destroy(this as *mut TurboshaftInstructionSelectorTest);
    }
}

impl TurboshaftInstructionSelectorTestWithParamVtable<LoadWithToInt64Extension> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TurboshaftInstructionSelectorTest::construct(this as *mut TurboshaftInstructionSelectorTest);
        (*this).base_with_param_interface = WithParamInterface_2::<LoadWithToInt64Extension>::new();
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_LOAD_WITH_TO_INT64_EXTENSION_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base_with_param_interface.vptr =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_LOAD_WITH_TO_INT64_EXTENSION_VTABLE.0.1.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithParamInterface_2::<LoadWithToInt64Extension>::destroy(&raw mut (*this).base_with_param_interface);
        TurboshaftInstructionSelectorTest::destroy(this as *mut TurboshaftInstructionSelectorTest);
    }
}

impl TurboshaftInstructionSelectorTestWithParamVtable<MachInst> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TurboshaftInstructionSelectorTest::construct(this as *mut TurboshaftInstructionSelectorTest);
        (*this).base_with_param_interface = WithParamInterface_2::<MachInst>::new();
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_MACH_INST2_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_with_param_interface.vptr =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_MACH_INST2_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithParamInterface_2::<MachInst>::destroy(&raw mut (*this).base_with_param_interface);
        TurboshaftInstructionSelectorTest::destroy(this as *mut TurboshaftInstructionSelectorTest);
    }
}

impl TurboshaftInstructionSelectorTestWithParamVtable<MemoryAccess> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TurboshaftInstructionSelectorTest::construct(this as *mut TurboshaftInstructionSelectorTest);
        (*this).base_with_param_interface = WithParamInterface_2::<MemoryAccess>::new();
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_MEMORY_ACCESS_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base_with_param_interface.vptr =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_MEMORY_ACCESS_VTABLE.0.1.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithParamInterface_2::<MemoryAccess>::destroy(&raw mut (*this).base_with_param_interface);
        TurboshaftInstructionSelectorTest::destroy(this as *mut TurboshaftInstructionSelectorTest);
    }
}

impl TurboshaftInstructionSelectorTestWithParamVtable<AddOrSub128> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TurboshaftInstructionSelectorTest::construct(this as *mut TurboshaftInstructionSelectorTest);
        (*this).base_with_param_interface = WithParamInterface_2::<AddOrSub128>::new();
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_ADD_OR_SUB128_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base_with_param_interface.vptr =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_ADD_OR_SUB128_VTABLE.0.1.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithParamInterface_2::<AddOrSub128>::destroy(&raw mut (*this).base_with_param_interface);
        TurboshaftInstructionSelectorTest::destroy(this as *mut TurboshaftInstructionSelectorTest);
    }
}

impl TurboshaftInstructionSelectorTestWithParamVtable<ArchShuffle> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TurboshaftInstructionSelectorTest::construct(this as *mut TurboshaftInstructionSelectorTest);
        (*this).base_with_param_interface = WithParamInterface_2::<ArchShuffle>::new();
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_ARCH_SHUFFLE_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base_with_param_interface.vptr =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_ARCH_SHUFFLE_VTABLE.0.1.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithParamInterface_2::<ArchShuffle>::destroy(&raw mut (*this).base_with_param_interface);
        TurboshaftInstructionSelectorTest::destroy(this as *mut TurboshaftInstructionSelectorTest);
    }
}

impl TurboshaftInstructionSelectorTestWithParamVtable<OverflowBinopOp> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TurboshaftInstructionSelectorTest::construct(this as *mut TurboshaftInstructionSelectorTest);
        (*this).base_with_param_interface = WithParamInterface_2::<OverflowBinopOp>::new();
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_OVERFLOW_BINOP_OP_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base_with_param_interface.vptr =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_OVERFLOW_BINOP_OP_VTABLE.0.1.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithParamInterface_2::<OverflowBinopOp>::destroy(&raw mut (*this).base_with_param_interface);
        TurboshaftInstructionSelectorTest::destroy(this as *mut TurboshaftInstructionSelectorTest);
    }
}

impl TurboshaftInstructionSelectorTestWithParamVtable<ShuffleWithZeroInput> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TurboshaftInstructionSelectorTest::construct(this as *mut TurboshaftInstructionSelectorTest);
        (*this).base_with_param_interface = WithParamInterface_2::<ShuffleWithZeroInput>::new();
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_SHUFFLE_WITH_ZERO_INPUT_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base_with_param_interface.vptr =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_SHUFFLE_WITH_ZERO_INPUT_VTABLE.0.1.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithParamInterface_2::<ShuffleWithZeroInput>::destroy(&raw mut (*this).base_with_param_interface);
        TurboshaftInstructionSelectorTest::destroy(this as *mut TurboshaftInstructionSelectorTest);
    }
}

impl TurboshaftInstructionSelectorTestWithParamVtable<SwizzleConstants> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TurboshaftInstructionSelectorTest::construct(this as *mut TurboshaftInstructionSelectorTest);
        (*this).base_with_param_interface = WithParamInterface_2::<SwizzleConstants>::new();
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_SWIZZLE_CONSTANTS_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base_with_param_interface.vptr =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_SWIZZLE_CONSTANTS_VTABLE.0.1.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithParamInterface_2::<SwizzleConstants>::destroy(&raw mut (*this).base_with_param_interface);
        TurboshaftInstructionSelectorTest::destroy(this as *mut TurboshaftInstructionSelectorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTestWithParamVtable_2<T> {
    pub destroy: unsafe fn(*mut TurboshaftInstructionSelectorTestWithParamVtable<T>),
    pub delete: unsafe fn(*mut TurboshaftInstructionSelectorTestWithParamVtable<T>),
    pub set_up: unsafe fn(*mut TurboshaftInstructionSelectorTestWithParamVtable<T>),
    pub tear_down: unsafe fn(*mut TurboshaftInstructionSelectorTestWithParamVtable<T>),
    pub test_body: unsafe fn(*mut TurboshaftInstructionSelectorTestWithParamVtable<T>),
    pub setup:
        unsafe fn(*mut TurboshaftInstructionSelectorTestWithParamVtable<T>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<T>,
}

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_MACHINE_TYPE_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorTestWithParamVtable_2<MachineType>>,
    rt::VTable<WithParamInterface<MachineType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftInstructionSelectorTestWithParamVtable_2::<MachineType> {
            destroy: TurboshaftInstructionSelectorTestWithParamVtable::<MachineType>::destroy,
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParamVtable::<MachineType>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                TurboshaftInstructionSelectorTest::set_up(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            tear_down: |p0| unsafe {
                TurboshaftInstructionSelectorTest::tear_down(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TurboshaftInstructionSelectorTestWithParamVtable<MachineType>,
            base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<MachineType> {
            destroy: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParamVtable::<MachineType>::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        TurboshaftInstructionSelectorTestWithParamVtable<MachineType>,
                        base_with_param_interface
                    ),
                )
                    as *mut TurboshaftInstructionSelectorTestWithParamVtable<MachineType>)
            },
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParamVtable::<MachineType>::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        TurboshaftInstructionSelectorTestWithParamVtable<MachineType>,
                        base_with_param_interface
                    ),
                )
                    as *mut TurboshaftInstructionSelectorTestWithParamVtable<MachineType>);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorTestWithParamVtable<MachineType>,
                    base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_BINARY_OPERATION_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorTestWithParamVtable_2<BinaryOperation>>,
    rt::VTable<WithParamInterface<BinaryOperation>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftInstructionSelectorTestWithParamVtable_2::<BinaryOperation> {
            destroy: TurboshaftInstructionSelectorTestWithParamVtable::<BinaryOperation>::destroy,
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParamVtable::<BinaryOperation>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                TurboshaftInstructionSelectorTest::set_up(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            tear_down: |p0| unsafe {
                TurboshaftInstructionSelectorTest::tear_down(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TurboshaftInstructionSelectorTestWithParamVtable<BinaryOperation>,
            base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<BinaryOperation> {
            destroy: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParamVtable::<BinaryOperation>::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        TurboshaftInstructionSelectorTestWithParamVtable<BinaryOperation>,
                        base_with_param_interface
                    ),
                )
                    as *mut TurboshaftInstructionSelectorTestWithParamVtable<BinaryOperation>)
            },
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParamVtable::<BinaryOperation>::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        TurboshaftInstructionSelectorTestWithParamVtable<BinaryOperation>,
                        base_with_param_interface
                    ),
                )
                    as *mut TurboshaftInstructionSelectorTestWithParamVtable<BinaryOperation>);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorTestWithParamVtable<BinaryOperation>,
                    base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_LOAD_WITH_TO_INT64_EXTENSION_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorTestWithParamVtable_2<LoadWithToInt64Extension>>,
    rt::VTable<WithParamInterface<LoadWithToInt64Extension>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftInstructionSelectorTestWithParamVtable_2::<LoadWithToInt64Extension> {
            destroy: TurboshaftInstructionSelectorTestWithParamVtable::<LoadWithToInt64Extension>::destroy,
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParamVtable::<LoadWithToInt64Extension>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                TurboshaftInstructionSelectorTest::set_up(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            tear_down: |p0| unsafe {
                TurboshaftInstructionSelectorTest::tear_down(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TurboshaftInstructionSelectorTestWithParamVtable<LoadWithToInt64Extension>,
            base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<LoadWithToInt64Extension> {
            destroy: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParamVtable::<LoadWithToInt64Extension>::destroy(
                    (p0 as *mut u8).sub(offset_of!(
                        TurboshaftInstructionSelectorTestWithParamVtable<LoadWithToInt64Extension>,
                        base_with_param_interface
                    ))
                        as *mut TurboshaftInstructionSelectorTestWithParamVtable<LoadWithToInt64Extension>,
                )
            },
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParamVtable::<LoadWithToInt64Extension>::destroy(
                    (p0 as *mut u8).sub(offset_of!(
                        TurboshaftInstructionSelectorTestWithParamVtable<LoadWithToInt64Extension>,
                        base_with_param_interface
                    ))
                        as *mut TurboshaftInstructionSelectorTestWithParamVtable<LoadWithToInt64Extension>,
                );
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorTestWithParamVtable<LoadWithToInt64Extension>,
                    base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_MACH_INST2_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorTestWithParamVtable_2<MachInst>>,
    rt::VTable<WithParamInterface<MachInst>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftInstructionSelectorTestWithParamVtable_2::<MachInst> {
            destroy: TurboshaftInstructionSelectorTestWithParamVtable::<MachInst>::destroy,
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParamVtable::<MachInst>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                TurboshaftInstructionSelectorTest::set_up(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            tear_down: |p0| unsafe {
                TurboshaftInstructionSelectorTest::tear_down(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TurboshaftInstructionSelectorTestWithParamVtable<MachInst>,
            base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<MachInst> {
            destroy: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParamVtable::<MachInst>::destroy((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorTestWithParamVtable<MachInst>,
                    base_with_param_interface
                ))
                    as *mut TurboshaftInstructionSelectorTestWithParamVtable<MachInst>)
            },
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParamVtable::<MachInst>::destroy((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorTestWithParamVtable<MachInst>,
                    base_with_param_interface
                ))
                    as *mut TurboshaftInstructionSelectorTestWithParamVtable<MachInst>);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorTestWithParamVtable<MachInst>,
                    base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_MEMORY_ACCESS_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorTestWithParamVtable_2<MemoryAccess>>,
    rt::VTable<WithParamInterface<MemoryAccess>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftInstructionSelectorTestWithParamVtable_2::<MemoryAccess> {
            destroy: TurboshaftInstructionSelectorTestWithParamVtable::<MemoryAccess>::destroy,
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParamVtable::<MemoryAccess>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                TurboshaftInstructionSelectorTest::set_up(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            tear_down: |p0| unsafe {
                TurboshaftInstructionSelectorTest::tear_down(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TurboshaftInstructionSelectorTestWithParamVtable<MemoryAccess>,
            base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<MemoryAccess> {
            destroy: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParamVtable::<MemoryAccess>::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        TurboshaftInstructionSelectorTestWithParamVtable<MemoryAccess>,
                        base_with_param_interface
                    ),
                )
                    as *mut TurboshaftInstructionSelectorTestWithParamVtable<MemoryAccess>)
            },
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParamVtable::<MemoryAccess>::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        TurboshaftInstructionSelectorTestWithParamVtable<MemoryAccess>,
                        base_with_param_interface
                    ),
                )
                    as *mut TurboshaftInstructionSelectorTestWithParamVtable<MemoryAccess>);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorTestWithParamVtable<MemoryAccess>,
                    base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_ADD_OR_SUB128_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorTestWithParamVtable_2<AddOrSub128>>,
    rt::VTable<WithParamInterface<AddOrSub128>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftInstructionSelectorTestWithParamVtable_2::<AddOrSub128> {
            destroy: TurboshaftInstructionSelectorTestWithParamVtable::<AddOrSub128>::destroy,
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParamVtable::<AddOrSub128>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                TurboshaftInstructionSelectorTest::set_up(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            tear_down: |p0| unsafe {
                TurboshaftInstructionSelectorTest::tear_down(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TurboshaftInstructionSelectorTestWithParamVtable<AddOrSub128>,
            base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<AddOrSub128> {
            destroy: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParamVtable::<AddOrSub128>::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        TurboshaftInstructionSelectorTestWithParamVtable<AddOrSub128>,
                        base_with_param_interface
                    ),
                )
                    as *mut TurboshaftInstructionSelectorTestWithParamVtable<AddOrSub128>)
            },
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParamVtable::<AddOrSub128>::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        TurboshaftInstructionSelectorTestWithParamVtable<AddOrSub128>,
                        base_with_param_interface
                    ),
                )
                    as *mut TurboshaftInstructionSelectorTestWithParamVtable<AddOrSub128>);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorTestWithParamVtable<AddOrSub128>,
                    base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_ARCH_SHUFFLE_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorTestWithParamVtable_2<ArchShuffle>>,
    rt::VTable<WithParamInterface<ArchShuffle>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftInstructionSelectorTestWithParamVtable_2::<ArchShuffle> {
            destroy: TurboshaftInstructionSelectorTestWithParamVtable::<ArchShuffle>::destroy,
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParamVtable::<ArchShuffle>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                TurboshaftInstructionSelectorTest::set_up(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            tear_down: |p0| unsafe {
                TurboshaftInstructionSelectorTest::tear_down(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TurboshaftInstructionSelectorTestWithParamVtable<ArchShuffle>,
            base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<ArchShuffle> {
            destroy: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParamVtable::<ArchShuffle>::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        TurboshaftInstructionSelectorTestWithParamVtable<ArchShuffle>,
                        base_with_param_interface
                    ),
                )
                    as *mut TurboshaftInstructionSelectorTestWithParamVtable<ArchShuffle>)
            },
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParamVtable::<ArchShuffle>::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        TurboshaftInstructionSelectorTestWithParamVtable<ArchShuffle>,
                        base_with_param_interface
                    ),
                )
                    as *mut TurboshaftInstructionSelectorTestWithParamVtable<ArchShuffle>);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorTestWithParamVtable<ArchShuffle>,
                    base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_OVERFLOW_BINOP_OP_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorTestWithParamVtable_2<OverflowBinopOp>>,
    rt::VTable<WithParamInterface<OverflowBinopOp>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftInstructionSelectorTestWithParamVtable_2::<OverflowBinopOp> {
            destroy: TurboshaftInstructionSelectorTestWithParamVtable::<OverflowBinopOp>::destroy,
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParamVtable::<OverflowBinopOp>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                TurboshaftInstructionSelectorTest::set_up(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            tear_down: |p0| unsafe {
                TurboshaftInstructionSelectorTest::tear_down(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TurboshaftInstructionSelectorTestWithParamVtable<OverflowBinopOp>,
            base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<OverflowBinopOp> {
            destroy: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParamVtable::<OverflowBinopOp>::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        TurboshaftInstructionSelectorTestWithParamVtable<OverflowBinopOp>,
                        base_with_param_interface
                    ),
                )
                    as *mut TurboshaftInstructionSelectorTestWithParamVtable<OverflowBinopOp>)
            },
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParamVtable::<OverflowBinopOp>::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        TurboshaftInstructionSelectorTestWithParamVtable<OverflowBinopOp>,
                        base_with_param_interface
                    ),
                )
                    as *mut TurboshaftInstructionSelectorTestWithParamVtable<OverflowBinopOp>);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorTestWithParamVtable<OverflowBinopOp>,
                    base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_SHUFFLE_WITH_ZERO_INPUT_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorTestWithParamVtable_2<ShuffleWithZeroInput>>,
    rt::VTable<WithParamInterface<ShuffleWithZeroInput>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftInstructionSelectorTestWithParamVtable_2::<ShuffleWithZeroInput> {
            destroy: TurboshaftInstructionSelectorTestWithParamVtable::<ShuffleWithZeroInput>::destroy,
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParamVtable::<ShuffleWithZeroInput>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                TurboshaftInstructionSelectorTest::set_up(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            tear_down: |p0| unsafe {
                TurboshaftInstructionSelectorTest::tear_down(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TurboshaftInstructionSelectorTestWithParamVtable<ShuffleWithZeroInput>,
            base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<ShuffleWithZeroInput> {
            destroy: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParamVtable::<ShuffleWithZeroInput>::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        TurboshaftInstructionSelectorTestWithParamVtable<ShuffleWithZeroInput>,
                        base_with_param_interface
                    ),
                )
                    as *mut TurboshaftInstructionSelectorTestWithParamVtable<ShuffleWithZeroInput>)
            },
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParamVtable::<ShuffleWithZeroInput>::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        TurboshaftInstructionSelectorTestWithParamVtable<ShuffleWithZeroInput>,
                        base_with_param_interface
                    ),
                )
                    as *mut TurboshaftInstructionSelectorTestWithParamVtable<ShuffleWithZeroInput>);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorTestWithParamVtable<ShuffleWithZeroInput>,
                    base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_WITH_PARAM_SWIZZLE_CONSTANTS_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorTestWithParamVtable_2<SwizzleConstants>>,
    rt::VTable<WithParamInterface<SwizzleConstants>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftInstructionSelectorTestWithParamVtable_2::<SwizzleConstants> {
            destroy: TurboshaftInstructionSelectorTestWithParamVtable::<SwizzleConstants>::destroy,
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParamVtable::<SwizzleConstants>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                TurboshaftInstructionSelectorTest::set_up(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            tear_down: |p0| unsafe {
                TurboshaftInstructionSelectorTest::tear_down(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TurboshaftInstructionSelectorTestWithParamVtable<SwizzleConstants>,
            base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<SwizzleConstants> {
            destroy: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParamVtable::<SwizzleConstants>::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        TurboshaftInstructionSelectorTestWithParamVtable<SwizzleConstants>,
                        base_with_param_interface
                    ),
                )
                    as *mut TurboshaftInstructionSelectorTestWithParamVtable<SwizzleConstants>)
            },
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParamVtable::<SwizzleConstants>::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        TurboshaftInstructionSelectorTestWithParamVtable<SwizzleConstants>,
                        base_with_param_interface
                    ),
                )
                    as *mut TurboshaftInstructionSelectorTestWithParamVtable<SwizzleConstants>);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorTestWithParamVtable<SwizzleConstants>,
                    base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl TurboshaftInstructionSelectorTest {
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
        ZoneStats::construct(
            &raw mut (*this).zone_stats,
            Zone::allocator(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            )),
        );
        RandomNumberGenerator::construct_with_seed(&raw mut (*this).rng, (*V8_FLAGS.p()).random_seed.to_i32() as isize);
        (*this).isolate =
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext);
        (*this).pipeline_data = UniquePtrPipelineData::new();
    }

    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrPipelineData::destroy_2::<()>(&raw mut (*this).pipeline_data);
        ZoneStats::destroy(&raw mut (*this).zone_stats);
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

impl StreamBuilder {
    pub unsafe fn build_cpu_feature_set(
        ret: *mut TurboshaftInstructionSelectorTestStream,
        this: *mut Self,
        features: EnumSet<CpuFeature, u32>,
        mode: StreamBuilderMode,
        source_position_mode: SourcePositionMode,
        scheduling_mode: EnableScheduling,
    ) {
        if (*V8_FLAGS.p()).trace_turbo.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                print_graph(
                    basic_ostream::shl(
                        shl::<StdoutStream, 43>(t.live(), rt::literal(b"=== Graph before instruction selection ===\0"))
                            as *mut basic_ostream,
                        Some(endl),
                    ),
                    AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::output_graph(
                        this as *const AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                    ),
                );
            }
        }
        let node_count = Graph::number_of_operations_for_debugging(
            AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::output_graph(
                this as *const AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            ),
        ) as usize;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"node_count".as_ptr(),
                &0,
                &raw const node_count,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut linkage = Linkage::new(Self::call_descriptor(this));
        let graph = AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::output_graph(
            this as *const AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        );
        // Compute special RPO order....
        rt::scoped!(
            TurboshaftSpecialRPONumberer,
            numberer = TurboshaftSpecialRPONumberer::new(
                graph,
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    (*this).test as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                )
            )
        );
        rt::local!(ZoneVector<u32>, schedule = TurboshaftSpecialRPONumberer::compute_special_rpo(&raw mut numberer));
        Graph::reorder_blocks(graph, vector_of::<ZoneVector<u32>, u32>(schedule));
        // Determine deferred blocks.
        propagate_deferred(graph);
        // Initialize an instruction sequence.
        let instruction_blocks = InstructionSequence::instruction_blocks_for_graph(
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                (*this).test as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            graph,
        );
        let is_wasm = CallDescriptor::is_any_wasm_function_call(Self::call_descriptor(this));
        rt::object!(
            sequence = InstructionSequence::construct(
                if is_wasm {
                    std::ptr::null_mut::<Isolate>()
                } else {
                    WithInternalIsolateMixinTestWithContext::isolate(
                        (*this).test as *const WithInternalIsolateMixinTestWithContext,
                    )
                },
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    (*this).test as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                ),
                instruction_blocks
            )
        );
        let mut tick_counter = TickCounter::new();
        let mut max_unoptimized_frame_height: usize = 0;
        let mut max_pushed_argument_count: usize = 0;
        rt::object!(
            selector = InstructionSelector::for_turboshaft(
                WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                    (*this).test as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
                ),
                Graph::op_id_count(graph) as usize,
                &raw mut linkage,
                sequence,
                graph,
                std::ptr::null_mut::<Frame>(),
                EnableSwitchJumpTable::EnableSwitchJumpTable,
                &raw mut tick_counter,
                std::ptr::null_mut::<JSHeapBroker>(),
                &raw mut max_unoptimized_frame_height,
                &raw mut max_pushed_argument_count,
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
        InstructionSelector::select_instructions(selector);
        if (*V8_FLAGS.p()).trace_turbo.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                print_instruction_sequence(
                    basic_ostream::shl(
                        shl::<StdoutStream, 50>(
                            t.live(),
                            rt::literal(b"=== Code sequence after instruction selection ===\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    ),
                    sequence,
                );
            }
        }
        TurboshaftInstructionSelectorTestStream::construct(ret);
        let _s = rt::guard(ret);
        {
            rt::temp!(t, MapI32U32);
            InstructionSelector::get_virtual_registers_for_testing(t.p(), selector);
            MapI32U32::assign::<()>(&raw mut (*ret).virtual_registers, t.live());
        }
        (*ret).instruction_blocks = instruction_blocks;
        // Map virtual registers.
        for instr in rt::values(InstructionSequence::begin(sequence), InstructionSequence::end(sequence)) {
            if Instruction::opcode(instr) < 0 {
                continue;
            }
            if matches!(mode, StreamBuilderMode::TargetInstructions) {
                match Instruction::arch_opcode(instr) {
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
                    ArchOpcode::X64I8x16Popcnt => {}
                    ArchOpcode::X64Shufps => {}
                    ArchOpcode::X64S32x4Rotate => {}
                    ArchOpcode::X64S32x4Swizzle => {}
                    ArchOpcode::X64S32x4Shuffle => {}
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
                && matches!(Instruction::arch_opcode(instr), ArchOpcode::ArchNop)
            {
                continue;
            }
            let mut i: usize = 0;
            while i < Instruction::output_count(instr) {
                let output = Instruction::output_at_mut(instr, i);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    cmp_helper_ne_instruction_operand_kind(
                        &raw mut gtest_ar,
                        c"InstructionOperand::IMMEDIATE".as_ptr(),
                        c"output->kind()".as_ptr(),
                        &InstructionOperandKind::IMMEDIATE,
                        &(*output).kind(),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                    .as_ptr(),
                                103,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                if (*output).is_constant() {
                    let vreg = (*ConstantOperand::cast(output)).virtual_register();
                    let a = InstructionSequence::get_constant(sequence, vreg);
                    MapConstant::insert(&raw mut (*ret).constants, &mut make_pair::<i32, Constant>(vreg, a));
                }
                i += 1;
            }
            let mut i: usize = 0;
            while i < Instruction::input_count(instr) {
                let input = Instruction::input_at_mut(instr, i);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    cmp_helper_ne_instruction_operand_kind(
                        &raw mut gtest_ar,
                        c"InstructionOperand::CONSTANT".as_ptr(),
                        c"input->kind()".as_ptr(),
                        &InstructionOperandKind::CONSTANT,
                        &(*input).kind(),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                    .as_ptr(),
                                111,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                if (*input).is_immediate() {
                    let imm = ImmediateOperand::cast(input);
                    if matches!((*imm).type_(), ImmediateType::INDEXED_IMM) {
                        let index = (*imm).indexed_value();
                        let a = InstructionSequence::get_immediate(sequence, imm);
                        MapConstant::insert(&raw mut (*ret).immediates, &mut make_pair::<i32, Constant>(index, a));
                    }
                }
                i += 1;
            }
            deque::<*mut Instruction>::push_back::<64>(&raw mut (*ret).instructions, &raw const instr);
        }
        let mut begin = MapI32U32::begin_3(&raw mut (*ret).virtual_registers);
        let end = MapI32U32::end_3(&raw mut (*ret).virtual_registers);
        while ne::<u32, i32, TreeNodeI32U32>(begin, end) {
            let mut i = *__map_iterator::<TreeIteratorI32U32>::deref(&raw const begin);
            let virtual_register = i.second;
            if InstructionSequence::is_fp(sequence, virtual_register) {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(InstructionSequence::is_reference(
                                sequence,
                                virtual_register
                            )),
                            expected_result: false
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(t_3.p(), TestPartResultType::NonFatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(), __size: 81, _of: std::marker::PhantomData }, 126, <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"sequence.IsReference(virtual_register)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                t_2.live()
                            }));
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                SetI32Allocator::insert_4(&raw mut (*ret).doubles, &raw const virtual_register);
            }
            if InstructionSequence::is_reference(sequence, virtual_register) {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(InstructionSequence::is_fp(
                                sequence,
                                virtual_register
                            )),
                            expected_result: false
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(t_3.p(), TestPartResultType::NonFatalFailure, basic_string_view::<i8, CharTraitsI8> { __data: c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(), __size: 81, _of: std::marker::PhantomData }, 130, <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"sequence.IsFP(virtual_register)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                t_2.live()
                            }));
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                SetI32Allocator::insert_4(&raw mut (*ret).references, &raw const virtual_register);
            }
            __map_iterator::<TreeIteratorI32U32>::inc(&raw mut begin);
        }
        let mut i: i32 = 0;
        while i < InstructionSequence::get_deoptimization_entry_count(sequence) {
            deque::<*mut FrameStateDescriptor>::push_back_move::<64>(
                &raw mut (*ret).deoptimization_entries,
                &mut DeoptimizationEntry::descriptor(InstructionSequence::get_deoptimization_entry(sequence, i)),
            );
            i += 1;
        }
        core::mem::forget(_s);
    }
}

impl TurboshaftInstructionSelectorTestStream {
    pub unsafe fn to_vreg_op_index(this: *const Self, index: OpIndex) -> i32 {
        let i = MapI32U32::find_const_u32(&raw const (*this).virtual_registers, &index.id());
        check!(
            map::ne_tree_const_iterator::<u32, i32, TreeNodeI32U32>(
                i,
                MapI32U32::end_const_3(&raw const (*this).virtual_registers)
            ),
            c"i != virtual_registers_.end()"
        );
        (*__map_const_iterator::<TreeConstIteratorU32ValueTypeI32>::arrow(&raw const i)).second
    }

    pub unsafe fn is_fixed(this: *const Self, operand: *const InstructionOperand, reg: Register) -> bool {
        if !(*operand).is_unallocated() {
            return false;
        }
        let unallocated = UnallocatedOperand::cast_2(operand);
        if !(*unallocated).has_fixed_register_policy() {
            return false;
        }
        (*unallocated).fixed_register_index() == reg.base.code() as i32
    }

    pub unsafe fn is_same_as_first(this: *const Self, operand: *const InstructionOperand) -> bool {
        if !(*operand).is_unallocated() {
            return false;
        }
        let unallocated = UnallocatedOperand::cast_2(operand);
        (*unallocated).has_same_as_input_policy()
    }

    pub unsafe fn is_same_as_input(this: *const Self, operand: *const InstructionOperand, input_index: i32) -> bool {
        if !(*operand).is_unallocated() {
            return false;
        }
        let unallocated = UnallocatedOperand::cast_2(operand);
        (*unallocated).has_same_as_input_policy() && (*unallocated).input_index() == input_index
    }

    pub unsafe fn is_used_at_start(this: *const Self, operand: *const InstructionOperand) -> bool {
        if !(*operand).is_unallocated() {
            return false;
        }
        let unallocated = UnallocatedOperand::cast_2(operand);
        (*unallocated).is_used_at_start()
    }
}

impl StreamBuilder {
    pub unsafe fn get_frame_state_function_info(
        this: *mut Self,
        parameter_count: u16,
        local_count: i32,
    ) -> *const FrameStateFunctionInfo {
        let max_arguments: u16 = 0;
        Zone::make::<FrameStateFunctionInfo>(
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                (*this).test as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            FrameStateFunctionInfo::new(
                FrameStateType::UnoptimizedFunction,
                parameter_count,
                max_arguments,
                local_count,
                Handle::<SharedFunctionInfo>::new(),
                MaybeHandle::<BytecodeArray>::from_handle::<BytecodeArray>(Handle::<BytecodeArray>::new()),
                0,
                u32::MAX,
            ),
        )
    }
}

// -----------------------------------------------------------------------------
// Return.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTestReturnFloat32ConstantTest {
    pub base: TurboshaftInstructionSelectorTest,
}

impl TurboshaftInstructionSelectorTestReturnFloat32ConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        let value: f32 = 4.2;
        rt::object!(
            m = StreamBuilder::construct_with_return_type(
                this as *mut TurboshaftInstructionSelectorTest,
                MachineType::Float32()
            )
        );
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::return_(
            &raw mut (*m).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            AssemblerOpInterface::<
                ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
            >::float32_constant_f32(
                &raw mut (*m).base.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                    >,
                value,
            )
            .base,
        );
        rt::object!(
            TurboshaftInstructionSelectorTestStream,
            s = StreamBuilder::build_stream_builder_mode(m, StreamBuilderMode::AllInstructions)
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"s.size()".as_ptr(),
                &2,
                &TurboshaftInstructionSelectorTestStream::size(s),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        194,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ArchOpcode, ArchOpcode>(
                &raw mut gtest_ar,
                c"kArchNop".as_ptr(),
                c"s[0]->arch_opcode()".as_ptr(),
                &ArchOpcode::ArchNop,
                &Instruction::arch_opcode(TurboshaftInstructionSelectorTestStream::index(s, 0)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        195,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<InstructionOperandKind, InstructionOperandKind>(
                &raw mut gtest_ar,
                c"InstructionOperand::CONSTANT".as_ptr(),
                c"s[0]->OutputAt(0)->kind()".as_ptr(),
                &InstructionOperandKind::CONSTANT,
                &(*Instruction::output_at(TurboshaftInstructionSelectorTestStream::index(s, 0), 0)).kind(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        196,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_floating_point_eq(
                &raw mut gtest_ar,
                c"kValue".as_ptr(),
                c"s.ToFloat32(s[0]->OutputAt(0))".as_ptr(),
                value,
                TurboshaftInstructionSelectorTestStream::to_float32(
                    s,
                    Instruction::output_at(TurboshaftInstructionSelectorTestStream::index(s, 0), 0),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        197,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ArchOpcode, ArchOpcode>(
                &raw mut gtest_ar,
                c"kArchRet".as_ptr(),
                c"s[1]->arch_opcode()".as_ptr(),
                &ArchOpcode::ArchRet,
                &Instruction::arch_opcode(TurboshaftInstructionSelectorTestStream::index(s, 1)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        198,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"s[1]->InputCount()".as_ptr(),
                &2,
                &Instruction::input_count(TurboshaftInstructionSelectorTestStream::index(s, 1)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        199,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftInstructionSelectorTestReturnFloat32ConstantTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftInstructionSelectorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ReturnFloat32Constant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    189,
                );
                t_2.live()
            },
            get_type_id_turboshaft_instruction_selector_test(),
            SuiteApiResolver::<TurboshaftInstructionSelectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                189,
            ),
            SuiteApiResolver::<TurboshaftInstructionSelectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                189,
            ),
            UniquePtrTurboshaftInstructionSelectorTestReturnFloat32ConstantTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TurboshaftInstructionSelectorTestReturnFloat32ConstantTest>,
                >(TestFactoryImplVtable::<
                    TurboshaftInstructionSelectorTestReturnFloat32ConstantTest,
                >::new_turboshaft_instruction_selector_test_return_float32_constant_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftInstructionSelectorTestReturnFloat32ConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TurboshaftInstructionSelectorTest::construct(this as *mut TurboshaftInstructionSelectorTest);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_RETURN_FLOAT32_CONSTANT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Return.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TurboshaftInstructionSelectorTest::destroy(this as *mut TurboshaftInstructionSelectorTest);
    }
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
    type_info: std::ptr::null(),
    slots: TurboshaftInstructionSelectorTestReturnFloat32ConstantTestVtable {
        destroy: TurboshaftInstructionSelectorTestReturnFloat32ConstantTest::destroy,
        delete: |p0| unsafe {
            TurboshaftInstructionSelectorTestReturnFloat32ConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { TurboshaftInstructionSelectorTest::set_up(p0 as *mut TurboshaftInstructionSelectorTest) },
        tear_down: |p0| unsafe {
            TurboshaftInstructionSelectorTest::tear_down(p0 as *mut TurboshaftInstructionSelectorTest)
        },
        test_body: TurboshaftInstructionSelectorTestReturnFloat32ConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTestReturnParameterTest {
    pub base: TurboshaftInstructionSelectorTest,
}

impl TurboshaftInstructionSelectorTestReturnParameterTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            m = StreamBuilder::construct_with_return_type_and_parameter0_type(
                this as *mut TurboshaftInstructionSelectorTest,
                MachineType::Int32(),
                MachineType::Int32()
            )
        );
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::return_(
            &raw mut (*m).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            StreamBuilder::parameter(m, 0),
        );
        rt::object!(
            TurboshaftInstructionSelectorTestStream,
            s = StreamBuilder::build_stream_builder_mode(m, StreamBuilderMode::AllInstructions)
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"s.size()".as_ptr(),
                &2,
                &TurboshaftInstructionSelectorTestStream::size(s),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        206,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ArchOpcode, ArchOpcode>(
                &raw mut gtest_ar,
                c"kArchNop".as_ptr(),
                c"s[0]->arch_opcode()".as_ptr(),
                &ArchOpcode::ArchNop,
                &Instruction::arch_opcode(TurboshaftInstructionSelectorTestStream::index(s, 0)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        207,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"s[0]->OutputCount()".as_ptr(),
                &1,
                &Instruction::output_count(TurboshaftInstructionSelectorTestStream::index(s, 0)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        208,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ArchOpcode, ArchOpcode>(
                &raw mut gtest_ar,
                c"kArchRet".as_ptr(),
                c"s[1]->arch_opcode()".as_ptr(),
                &ArchOpcode::ArchRet,
                &Instruction::arch_opcode(TurboshaftInstructionSelectorTestStream::index(s, 1)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        209,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"s[1]->InputCount()".as_ptr(),
                &2,
                &Instruction::input_count(TurboshaftInstructionSelectorTestStream::index(s, 1)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        210,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_RETURN_PARAMETER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_instruction_selector_test_return_parameter_test_test_info() {
    *TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_RETURN_PARAMETER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftInstructionSelectorTestReturnParameterTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftInstructionSelectorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ReturnParameter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    202,
                );
                t_2.live()
            },
            get_type_id_turboshaft_instruction_selector_test(),
            SuiteApiResolver::<TurboshaftInstructionSelectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                202,
            ),
            SuiteApiResolver::<TurboshaftInstructionSelectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                202,
            ),
            UniquePtrTurboshaftInstructionSelectorTestReturnParameterTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TurboshaftInstructionSelectorTestReturnParameterTest>>(TestFactoryImplVtable::<TurboshaftInstructionSelectorTestReturnParameterTest>::new_turboshaft_instruction_selector_test_return_parameter_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftInstructionSelectorTestReturnParameterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TurboshaftInstructionSelectorTest::construct(this as *mut TurboshaftInstructionSelectorTest);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_RETURN_PARAMETER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TurboshaftInstructionSelectorTest::destroy(this as *mut TurboshaftInstructionSelectorTest);
    }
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
    type_info: std::ptr::null(),
    slots: TurboshaftInstructionSelectorTestReturnParameterTestVtable {
        destroy: TurboshaftInstructionSelectorTestReturnParameterTest::destroy,
        delete: |p0| unsafe {
            TurboshaftInstructionSelectorTestReturnParameterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { TurboshaftInstructionSelectorTest::set_up(p0 as *mut TurboshaftInstructionSelectorTest) },
        tear_down: |p0| unsafe {
            TurboshaftInstructionSelectorTest::tear_down(p0 as *mut TurboshaftInstructionSelectorTest)
        },
        test_body: TurboshaftInstructionSelectorTestReturnParameterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTestReturnZeroTest {
    pub base: TurboshaftInstructionSelectorTest,
}

impl TurboshaftInstructionSelectorTestReturnZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            m = StreamBuilder::construct_with_return_type(
                this as *mut TurboshaftInstructionSelectorTest,
                MachineType::Int32()
            )
        );
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::return_(
            &raw mut (*m).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            StreamBuilder::int32_constant(m, 0).base,
        );
        rt::object!(
            TurboshaftInstructionSelectorTestStream,
            s = StreamBuilder::build_stream_builder_mode(m, StreamBuilderMode::AllInstructions)
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"s.size()".as_ptr(),
                &2,
                &TurboshaftInstructionSelectorTestStream::size(s),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        217,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ArchOpcode, ArchOpcode>(
                &raw mut gtest_ar,
                c"kArchNop".as_ptr(),
                c"s[0]->arch_opcode()".as_ptr(),
                &ArchOpcode::ArchNop,
                &Instruction::arch_opcode(TurboshaftInstructionSelectorTestStream::index(s, 0)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        218,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"s[0]->OutputCount()".as_ptr(),
                &1,
                &Instruction::output_count(TurboshaftInstructionSelectorTestStream::index(s, 0)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        219,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<InstructionOperandKind, InstructionOperandKind>(
                &raw mut gtest_ar,
                c"InstructionOperand::CONSTANT".as_ptr(),
                c"s[0]->OutputAt(0)->kind()".as_ptr(),
                &InstructionOperandKind::CONSTANT,
                &(*Instruction::output_at(TurboshaftInstructionSelectorTestStream::index(s, 0), 0)).kind(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        220,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"s.ToInt32(s[0]->OutputAt(0))".as_ptr(),
                &0,
                &TurboshaftInstructionSelectorTestStream::to_int32(
                    s,
                    Instruction::output_at(TurboshaftInstructionSelectorTestStream::index(s, 0), 0),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        221,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ArchOpcode, ArchOpcode>(
                &raw mut gtest_ar,
                c"kArchRet".as_ptr(),
                c"s[1]->arch_opcode()".as_ptr(),
                &ArchOpcode::ArchRet,
                &Instruction::arch_opcode(TurboshaftInstructionSelectorTestStream::index(s, 1)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"s[1]->InputCount()".as_ptr(),
                &2,
                &Instruction::input_count(TurboshaftInstructionSelectorTestStream::index(s, 1)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        223,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_RETURN_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_instruction_selector_test_return_zero_test_test_info() {
    *TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_RETURN_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftInstructionSelectorTestReturnZeroTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftInstructionSelectorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ReturnZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    213,
                );
                t_2.live()
            },
            get_type_id_turboshaft_instruction_selector_test(),
            SuiteApiResolver::<TurboshaftInstructionSelectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                213,
            ),
            SuiteApiResolver::<TurboshaftInstructionSelectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                213,
            ),
            UniquePtrTurboshaftInstructionSelectorTestReturnZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TurboshaftInstructionSelectorTestReturnZeroTest>>(TestFactoryImplVtable::<TurboshaftInstructionSelectorTestReturnZeroTest>::new_turboshaft_instruction_selector_test_return_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftInstructionSelectorTestReturnZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TurboshaftInstructionSelectorTest::construct(this as *mut TurboshaftInstructionSelectorTest);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_RETURN_ZERO_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TurboshaftInstructionSelectorTest::destroy(this as *mut TurboshaftInstructionSelectorTest);
    }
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
    type_info: std::ptr::null(),
    slots: TurboshaftInstructionSelectorTestReturnZeroTestVtable {
        destroy: TurboshaftInstructionSelectorTestReturnZeroTest::destroy,
        delete: |p0| unsafe {
            TurboshaftInstructionSelectorTestReturnZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { TurboshaftInstructionSelectorTest::set_up(p0 as *mut TurboshaftInstructionSelectorTest) },
        tear_down: |p0| unsafe {
            TurboshaftInstructionSelectorTest::tear_down(p0 as *mut TurboshaftInstructionSelectorTest)
        },
        test_body: TurboshaftInstructionSelectorTestReturnZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// Conversions.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTestTruncateFloat64ToWord32WithParameterTest {
    pub base: TurboshaftInstructionSelectorTest,
}

impl TurboshaftInstructionSelectorTestTruncateFloat64ToWord32WithParameterTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            m = StreamBuilder::construct_with_return_type_and_parameter0_type(
                this as *mut TurboshaftInstructionSelectorTest,
                MachineType::Int32(),
                MachineType::Float64()
            )
        );
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::return_(
            &raw mut (*m).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            AssemblerOpInterface::<
                ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
            >::js_truncate_float64_to_word32(
                &raw mut (*m).base.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                    >,
                ConstOrVFloat64::from_op_index(StreamBuilder::parameter(m, 0)),
            )
            .base,
        );
        rt::object!(
            TurboshaftInstructionSelectorTestStream,
            s = StreamBuilder::build_stream_builder_mode(m, StreamBuilderMode::AllInstructions)
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"3U".as_ptr(),
                c"s.size()".as_ptr(),
                &3,
                &TurboshaftInstructionSelectorTestStream::size(s),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        234,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ArchOpcode, ArchOpcode>(
                &raw mut gtest_ar,
                c"kArchNop".as_ptr(),
                c"s[0]->arch_opcode()".as_ptr(),
                &ArchOpcode::ArchNop,
                &Instruction::arch_opcode(TurboshaftInstructionSelectorTestStream::index(s, 0)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        235,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ArchOpcode, ArchOpcode>(
                &raw mut gtest_ar,
                c"kArchTruncateDoubleToI".as_ptr(),
                c"s[1]->arch_opcode()".as_ptr(),
                &ArchOpcode::ArchTruncateDoubleToI,
                &Instruction::arch_opcode(TurboshaftInstructionSelectorTestStream::index(s, 1)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"s[1]->InputCount()".as_ptr(),
                &1,
                &Instruction::input_count(TurboshaftInstructionSelectorTestStream::index(s, 1)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        237,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"s[1]->OutputCount()".as_ptr(),
                &1,
                &Instruction::output_count(TurboshaftInstructionSelectorTestStream::index(s, 1)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        238,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ArchOpcode, ArchOpcode>(
                &raw mut gtest_ar,
                c"kArchRet".as_ptr(),
                c"s[2]->arch_opcode()".as_ptr(),
                &ArchOpcode::ArchRet,
                &Instruction::arch_opcode(TurboshaftInstructionSelectorTestStream::index(s, 2)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_TRUNCATE_FLOAT64_TO_WORD32_WITH_PARAMETER_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_instruction_selector_test_truncate_float64_to_word32_with_parameter_test_test_info() {
    *TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_TRUNCATE_FLOAT64_TO_WORD32_WITH_PARAMETER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftInstructionSelectorTestTruncateFloat64ToWord32WithParameterTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftInstructionSelectorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"TruncateFloat64ToWord32WithParameter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    230,
                );
                t_2.live()
            },
            get_type_id_turboshaft_instruction_selector_test(),
            SuiteApiResolver::<TurboshaftInstructionSelectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                230,
            ),
            SuiteApiResolver::<TurboshaftInstructionSelectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                230,
            ),
            UniquePtrTurboshaftInstructionSelectorTestTruncateFloat64ToWord32WithParameterTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            TurboshaftInstructionSelectorTestTruncateFloat64ToWord32WithParameterTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            TurboshaftInstructionSelectorTestTruncateFloat64ToWord32WithParameterTest,
                        >::new_turboshaft_instruction_selector_test_truncate_float64_to_word32_with_parameter_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftInstructionSelectorTestTruncateFloat64ToWord32WithParameterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TurboshaftInstructionSelectorTest::construct(this as *mut TurboshaftInstructionSelectorTest);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_TRUNCATE_FLOAT64_TO_WORD32_WITH_PARAMETER_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Conversions.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TurboshaftInstructionSelectorTest::destroy(this as *mut TurboshaftInstructionSelectorTest);
    }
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
    type_info: std::ptr::null(),
    slots: TurboshaftInstructionSelectorTestTruncateFloat64ToWord32WithParameterTestVtable {
        destroy: TurboshaftInstructionSelectorTestTruncateFloat64ToWord32WithParameterTest::destroy,
        delete: |p0| unsafe {
            TurboshaftInstructionSelectorTestTruncateFloat64ToWord32WithParameterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { TurboshaftInstructionSelectorTest::set_up(p0 as *mut TurboshaftInstructionSelectorTest) },
        tear_down: |p0| unsafe {
            TurboshaftInstructionSelectorTest::tear_down(p0 as *mut TurboshaftInstructionSelectorTest)
        },
        test_body: TurboshaftInstructionSelectorTestTruncateFloat64ToWord32WithParameterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// -----------------------------------------------------------------------------
// Parameters.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTestDoubleParameterTest {
    pub base: TurboshaftInstructionSelectorTest,
}

impl TurboshaftInstructionSelectorTestDoubleParameterTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            m = StreamBuilder::construct_with_return_type_and_parameter0_type(
                this as *mut TurboshaftInstructionSelectorTest,
                MachineType::Float64(),
                MachineType::Float64()
            )
        );
        let param = StreamBuilder::parameter(m, 0);
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::return_(
            &raw mut (*m).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            param,
        );
        rt::object!(
            TurboshaftInstructionSelectorTestStream,
            s = StreamBuilder::build_stream_builder_mode(m, StreamBuilderMode::AllInstructions)
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(TurboshaftInstructionSelectorTestStream::is_double(
                        s, param
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                    .as_ptr(),
                            __size: 81,
                            _of: std::marker::PhantomData,
                        },
                        250,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"s.IsDouble(param)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_DOUBLE_PARAMETER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_instruction_selector_test_double_parameter_test_test_info() {
    *TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_DOUBLE_PARAMETER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftInstructionSelectorTestDoubleParameterTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftInstructionSelectorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"DoubleParameter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    245,
                );
                t_2.live()
            },
            get_type_id_turboshaft_instruction_selector_test(),
            SuiteApiResolver::<TurboshaftInstructionSelectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                245,
            ),
            SuiteApiResolver::<TurboshaftInstructionSelectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                245,
            ),
            UniquePtrTurboshaftInstructionSelectorTestDoubleParameterTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TurboshaftInstructionSelectorTestDoubleParameterTest>>(TestFactoryImplVtable::<TurboshaftInstructionSelectorTestDoubleParameterTest>::new_turboshaft_instruction_selector_test_double_parameter_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftInstructionSelectorTestDoubleParameterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TurboshaftInstructionSelectorTest::construct(this as *mut TurboshaftInstructionSelectorTest);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_DOUBLE_PARAMETER_TEST_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Parameters.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TurboshaftInstructionSelectorTest::destroy(this as *mut TurboshaftInstructionSelectorTest);
    }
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
    type_info: std::ptr::null(),
    slots: TurboshaftInstructionSelectorTestDoubleParameterTestVtable {
        destroy: TurboshaftInstructionSelectorTestDoubleParameterTest::destroy,
        delete: |p0| unsafe {
            TurboshaftInstructionSelectorTestDoubleParameterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { TurboshaftInstructionSelectorTest::set_up(p0 as *mut TurboshaftInstructionSelectorTest) },
        tear_down: |p0| unsafe {
            TurboshaftInstructionSelectorTest::tear_down(p0 as *mut TurboshaftInstructionSelectorTest)
        },
        test_body: TurboshaftInstructionSelectorTestDoubleParameterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTestReferenceParameterTest {
    pub base: TurboshaftInstructionSelectorTest,
}

impl TurboshaftInstructionSelectorTestReferenceParameterTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            m = StreamBuilder::construct_with_return_type_and_parameter0_type(
                this as *mut TurboshaftInstructionSelectorTest,
                MachineType::AnyTagged(),
                MachineType::AnyTagged()
            )
        );
        let param = StreamBuilder::parameter(m, 0);
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::return_(
            &raw mut (*m).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            param,
        );
        rt::object!(
            TurboshaftInstructionSelectorTestStream,
            s = StreamBuilder::build_stream_builder_mode(m, StreamBuilderMode::AllInstructions)
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        TurboshaftInstructionSelectorTestStream::is_reference(s, param)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                    .as_ptr(),
                            __size: 81,
                            _of: std::marker::PhantomData,
                        },
                        258,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"s.IsReference(param)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_REFERENCE_PARAMETER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_instruction_selector_test_reference_parameter_test_test_info() {
    *TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_REFERENCE_PARAMETER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftInstructionSelectorTestReferenceParameterTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftInstructionSelectorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ReferenceParameter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    253,
                );
                t_2.live()
            },
            get_type_id_turboshaft_instruction_selector_test(),
            SuiteApiResolver::<TurboshaftInstructionSelectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                253,
            ),
            SuiteApiResolver::<TurboshaftInstructionSelectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                253,
            ),
            UniquePtrTurboshaftInstructionSelectorTestReferenceParameterTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TurboshaftInstructionSelectorTestReferenceParameterTest>>(TestFactoryImplVtable::<TurboshaftInstructionSelectorTestReferenceParameterTest>::new_turboshaft_instruction_selector_test_reference_parameter_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftInstructionSelectorTestReferenceParameterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TurboshaftInstructionSelectorTest::construct(this as *mut TurboshaftInstructionSelectorTest);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_REFERENCE_PARAMETER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TurboshaftInstructionSelectorTest::destroy(this as *mut TurboshaftInstructionSelectorTest);
    }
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
    type_info: std::ptr::null(),
    slots: TurboshaftInstructionSelectorTestReferenceParameterTestVtable {
        destroy: TurboshaftInstructionSelectorTestReferenceParameterTest::destroy,
        delete: |p0| unsafe {
            TurboshaftInstructionSelectorTestReferenceParameterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { TurboshaftInstructionSelectorTest::set_up(p0 as *mut TurboshaftInstructionSelectorTest) },
        tear_down: |p0| unsafe {
            TurboshaftInstructionSelectorTest::tear_down(p0 as *mut TurboshaftInstructionSelectorTest)
        },
        test_body: TurboshaftInstructionSelectorTestReferenceParameterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorPhiTestDoublenessTest {
    pub base: TurboshaftInstructionSelectorTestWithParamVtable<MachineType>,
}

impl TurboshaftInstructionSelectorPhiTestDoublenessTest {
    pub unsafe fn test_body(this: *mut Self) {
        let type_ = *WithParamInterface_2::<MachineType>::get_param();
        rt::object!(
            m = StreamBuilder::construct_with_return_type_and_parameter0_type_and_parameter1_type(
                this as *mut TurboshaftInstructionSelectorTest,
                type_,
                type_,
                type_
            )
        );
        let param0 = StreamBuilder::parameter(m, 0);
        let param1 = StreamBuilder::parameter(m, 1);
        let a = AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::new_block(
            m as *mut AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        );
        let b = AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::new_block(
            m as *mut AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        );
        let c = AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::new_block(
            m as *mut AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        );
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::branch_word32(
            &raw mut (*m).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            StreamBuilder::int32_constant(m, 0),
            a,
            b,
            BranchHint::None,
        );
        AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::bind(
            m as *mut AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            a,
        );
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::goto(
            &raw mut (*m).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            c,
        );
        AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::bind(
            m as *mut AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            b,
        );
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::goto(
            &raw mut (*m).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            c,
        );
        AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::bind(
            m as *mut AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            c,
        );
        let phi = StreamBuilder::phi_op_index(m, type_.representation(), param0, param1);
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::return_(
            &raw mut (*m).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            phi,
        );
        rt::object!(
            TurboshaftInstructionSelectorTestStream,
            s = StreamBuilder::build_stream_builder_mode(m, StreamBuilderMode::AllInstructions)
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<bool, bool>(
                &raw mut gtest_ar,
                c"s.IsDouble(phi)".as_ptr(),
                c"s.IsDouble(param0)".as_ptr(),
                &TurboshaftInstructionSelectorTestStream::is_double(s, phi),
                &TurboshaftInstructionSelectorTestStream::is_double(s, param0),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        282,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<bool, bool>(
                &raw mut gtest_ar,
                c"s.IsDouble(phi)".as_ptr(),
                c"s.IsDouble(param1)".as_ptr(),
                &TurboshaftInstructionSelectorTestStream::is_double(s, phi),
                &TurboshaftInstructionSelectorTestStream::is_double(s, param1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        283,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
    }
}

pub static GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_registering_dummy() {
    *GTEST_REGISTERING_DUMMY.p() = TurboshaftInstructionSelectorPhiTestDoublenessTest::add_to_registry();
}

impl TurboshaftInstructionSelectorPhiTestDoublenessTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TurboshaftInstructionSelectorTestWithParamVtable::<MachineType>::destroy(
            this as *mut TurboshaftInstructionSelectorTestWithParamVtable<MachineType>,
        );
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoMachineType::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_machine_type(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"TurboshaftInstructionSelectorPhiTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_3.live()
                            },
                            267,
                        );
                        t_2.live()
                    },
                ),
                c"TurboshaftInstructionSelectorPhiTest".as_ptr(),
                c"Doubleness".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, MachineType>>())
                        as *mut TestMetaFactoryVtable<Self, MachineType>,
                    TestMetaFactoryVtable::<Self, MachineType>::new(),
                ) as *mut TestMetaFactoryBase<MachineType>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                    .as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        267,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TurboshaftInstructionSelectorTestWithParamVtable::<MachineType>::construct(
            this as *mut TurboshaftInstructionSelectorTestWithParamVtable<MachineType>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_DOUBLENESS_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_DOUBLENESS_TEST_VTABLE.0.1.slots as *const rt::Table;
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
    rt::VTable<WithParamInterface<MachineType>>,
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: TurboshaftInstructionSelectorPhiTestDoublenessTestVtable {
                destroy: TurboshaftInstructionSelectorPhiTestDoublenessTest::destroy,
                delete: |p0| unsafe {
                    TurboshaftInstructionSelectorPhiTestDoublenessTest::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                set_up: |p0| unsafe {
                    TurboshaftInstructionSelectorTest::set_up(p0 as *mut TurboshaftInstructionSelectorTest)
                },
                tear_down: |p0| unsafe {
                    TurboshaftInstructionSelectorTest::tear_down(p0 as *mut TurboshaftInstructionSelectorTest)
                },
                test_body: TurboshaftInstructionSelectorPhiTestDoublenessTest::test_body,
                setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(
                TurboshaftInstructionSelectorPhiTestDoublenessTest,
                base.base_with_param_interface
            ) as isize),
            type_info: std::ptr::null(),
            slots: WithParamInterface::<MachineType> {
                destroy: |p0| unsafe {
                    TurboshaftInstructionSelectorPhiTestDoublenessTest::destroy((p0 as *mut u8).sub(offset_of!(
                        TurboshaftInstructionSelectorPhiTestDoublenessTest,
                        base.base_with_param_interface
                    ))
                        as *mut TurboshaftInstructionSelectorPhiTestDoublenessTest)
                },
                delete: |p0| unsafe {
                    TurboshaftInstructionSelectorPhiTestDoublenessTest::destroy((p0 as *mut u8).sub(offset_of!(
                        TurboshaftInstructionSelectorPhiTestDoublenessTest,
                        base.base_with_param_interface
                    ))
                        as *mut TurboshaftInstructionSelectorPhiTestDoublenessTest);
                    rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                        TurboshaftInstructionSelectorPhiTestDoublenessTest,
                        base.base_with_param_interface
                    )) as *mut rt::c_void);
                },
                _of: std::marker::PhantomData,
            },
        },
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorPhiTestReferencenessTest {
    pub base: TurboshaftInstructionSelectorTestWithParamVtable<MachineType>,
}

impl TurboshaftInstructionSelectorPhiTestReferencenessTest {
    pub unsafe fn test_body(this: *mut Self) {
        let type_ = *WithParamInterface_2::<MachineType>::get_param();
        rt::object!(
            m = StreamBuilder::construct_with_return_type_and_parameter0_type_and_parameter1_type(
                this as *mut TurboshaftInstructionSelectorTest,
                type_,
                type_,
                type_
            )
        );
        let param0 = StreamBuilder::parameter(m, 0);
        let param1 = StreamBuilder::parameter(m, 1);
        let a = AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::new_block(
            m as *mut AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        );
        let b = AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::new_block(
            m as *mut AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        );
        let c = AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::new_block(
            m as *mut AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        );
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::branch_word32(
            &raw mut (*m).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            StreamBuilder::int32_constant(m, 1),
            a,
            b,
            BranchHint::None,
        );
        AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::bind(
            m as *mut AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            a,
        );
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::goto(
            &raw mut (*m).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            c,
        );
        AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::bind(
            m as *mut AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            b,
        );
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::goto(
            &raw mut (*m).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            c,
        );
        AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::bind(
            m as *mut AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            c,
        );
        let phi = StreamBuilder::phi_op_index(m, type_.representation(), param0, param1);
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::return_(
            &raw mut (*m).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            phi,
        );
        rt::object!(
            TurboshaftInstructionSelectorTestStream,
            s = StreamBuilder::build_stream_builder_mode(m, StreamBuilderMode::AllInstructions)
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<bool, bool>(
                &raw mut gtest_ar,
                c"s.IsReference(phi)".as_ptr(),
                c"s.IsReference(param0)".as_ptr(),
                &TurboshaftInstructionSelectorTestStream::is_reference(s, phi),
                &TurboshaftInstructionSelectorTestStream::is_reference(s, param0),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        301,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<bool, bool>(
                &raw mut gtest_ar,
                c"s.IsReference(phi)".as_ptr(),
                c"s.IsReference(param1)".as_ptr(),
                &TurboshaftInstructionSelectorTestStream::is_reference(s, phi),
                &TurboshaftInstructionSelectorTestStream::is_reference(s, param1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        302,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
    }
}

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_REFERENCENESS_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_turboshaft_instruction_selector_phi_test_referenceness_test_gtest_registering_dummy() {
    *TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_REFERENCENESS_TEST_GTEST_REGISTERING_DUMMY.p() =
        TurboshaftInstructionSelectorPhiTestReferencenessTest::add_to_registry();
}

impl TurboshaftInstructionSelectorPhiTestReferencenessTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TurboshaftInstructionSelectorTestWithParamVtable::<MachineType>::destroy(
            this as *mut TurboshaftInstructionSelectorTestWithParamVtable<MachineType>,
        );
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoMachineType::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_machine_type(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"TurboshaftInstructionSelectorPhiTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_3.live()
                            },
                            286,
                        );
                        t_2.live()
                    },
                ),
                c"TurboshaftInstructionSelectorPhiTest".as_ptr(),
                c"Referenceness".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, MachineType>>())
                        as *mut TestMetaFactoryVtable<Self, MachineType>,
                    TestMetaFactoryVtable::<Self, MachineType>::new(),
                ) as *mut TestMetaFactoryBase<MachineType>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                    .as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        286,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TurboshaftInstructionSelectorTestWithParamVtable::<MachineType>::construct(
            this as *mut TurboshaftInstructionSelectorTestWithParamVtable<MachineType>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_REFERENCENESS_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_REFERENCENESS_TEST_VTABLE.0.1.slots as *const rt::Table;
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
    rt::VTable<WithParamInterface<MachineType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftInstructionSelectorPhiTestReferencenessTestVtable {
            destroy: TurboshaftInstructionSelectorPhiTestReferencenessTest::destroy,
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorPhiTestReferencenessTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                TurboshaftInstructionSelectorTest::set_up(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            tear_down: |p0| unsafe {
                TurboshaftInstructionSelectorTest::tear_down(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            test_body: TurboshaftInstructionSelectorPhiTestReferencenessTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TurboshaftInstructionSelectorPhiTestReferencenessTest,
            base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<MachineType> {
            destroy: |p0| unsafe {
                TurboshaftInstructionSelectorPhiTestReferencenessTest::destroy((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorPhiTestReferencenessTest,
                    base.base_with_param_interface
                ))
                    as *mut TurboshaftInstructionSelectorPhiTestReferencenessTest)
            },
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorPhiTestReferencenessTest::destroy((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorPhiTestReferencenessTest,
                    base.base_with_param_interface
                ))
                    as *mut TurboshaftInstructionSelectorPhiTestReferencenessTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorPhiTestReferencenessTest,
                    base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorPhiTestSingleInputTest {
    pub base: TurboshaftInstructionSelectorTestWithParamVtable<MachineType>,
}

impl TurboshaftInstructionSelectorPhiTestSingleInputTest {
    pub unsafe fn test_body(this: *mut Self) {
        let type_ = *WithParamInterface_2::<MachineType>::get_param();
        rt::object!(
            m = StreamBuilder::construct_with_return_type_and_parameter0_type(
                this as *mut TurboshaftInstructionSelectorTest,
                type_,
                type_
            )
        );
        let param0 = StreamBuilder::parameter(m, 0);
        let a = AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::new_block(
            m as *mut AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        );
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::goto(
            &raw mut (*m).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            a,
        );
        AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::bind(
            m as *mut AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            a,
        );
        let phi = StreamBuilder::phi_void(m, type_.representation(), param0);
        AssemblerOpInterface::<
            ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
        >::return_(
            &raw mut (*m).base.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >,
            phi,
        );
        rt::object!(
            TurboshaftInstructionSelectorTestStream,
            s = StreamBuilder::build_stream_builder_mode(m, StreamBuilderMode::AllInstructions)
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ZoneVector::<*mut PhiInstruction>::empty(
                        InstructionBlock::phis(TurboshaftInstructionSelectorTestStream::block_at(s, 1))
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                    .as_ptr(),
                            __size: 81,
                            _of: std::marker::PhantomData,
                        },
                        315,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"s.BlockAt(1)->phis().empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"3U".as_ptr(),
                c"s.size()".as_ptr(),
                &3,
                &TurboshaftInstructionSelectorTestStream::size(s),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        316,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ArchOpcode, ArchOpcode>(
                &raw mut gtest_ar,
                c"kArchNop".as_ptr(),
                c"s[0]->arch_opcode()".as_ptr(),
                &ArchOpcode::ArchNop,
                &Instruction::arch_opcode(TurboshaftInstructionSelectorTestStream::index(s, 0)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        317,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"s[0]->OutputCount()".as_ptr(),
                &1,
                &Instruction::output_count(TurboshaftInstructionSelectorTestStream::index(s, 0)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        318,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"s.ToVreg(param0)".as_ptr(),
                c"s.ToVreg(s[0]->OutputAt(0))".as_ptr(),
                &TurboshaftInstructionSelectorTestStream::to_vreg_op_index(s, param0),
                &TurboshaftInstructionSelectorTestStream::to_vreg(
                    s,
                    Instruction::output_at(TurboshaftInstructionSelectorTestStream::index(s, 0), 0),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        319,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ArchOpcode, ArchOpcode>(
                &raw mut gtest_ar,
                c"kArchJmp".as_ptr(),
                c"s[1]->arch_opcode()".as_ptr(),
                &ArchOpcode::ArchJmp,
                &Instruction::arch_opcode(TurboshaftInstructionSelectorTestStream::index(s, 1)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        320,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ArchOpcode, ArchOpcode>(
                &raw mut gtest_ar,
                c"kArchRet".as_ptr(),
                c"s[2]->arch_opcode()".as_ptr(),
                &ArchOpcode::ArchRet,
                &Instruction::arch_opcode(TurboshaftInstructionSelectorTestStream::index(s, 2)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        321,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"s[2]->InputCount()".as_ptr(),
                &2,
                &Instruction::input_count(TurboshaftInstructionSelectorTestStream::index(s, 2)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        322,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"s.ToVreg(param0)".as_ptr(),
                c"s.ToVreg(s[2]->InputAt(1))".as_ptr(),
                &TurboshaftInstructionSelectorTestStream::to_vreg_op_index(s, param0),
                &TurboshaftInstructionSelectorTestStream::to_vreg(
                    s,
                    Instruction::input_at(TurboshaftInstructionSelectorTestStream::index(s, 2), 1),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        323,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
    }
}

pub static TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_SINGLE_INPUT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_turboshaft_instruction_selector_phi_test_single_input_test_gtest_registering_dummy() {
    *TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_SINGLE_INPUT_TEST_GTEST_REGISTERING_DUMMY.p() =
        TurboshaftInstructionSelectorPhiTestSingleInputTest::add_to_registry();
}

impl TurboshaftInstructionSelectorPhiTestSingleInputTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TurboshaftInstructionSelectorTestWithParamVtable::<MachineType>::destroy(
            this as *mut TurboshaftInstructionSelectorTestWithParamVtable<MachineType>,
        );
    }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoMachineType::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_machine_type(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"TurboshaftInstructionSelectorPhiTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_3.live()
                            },
                            305,
                        );
                        t_2.live()
                    },
                ),
                c"TurboshaftInstructionSelectorPhiTest".as_ptr(),
                c"SingleInput".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, MachineType>>())
                        as *mut TestMetaFactoryVtable<Self, MachineType>,
                    TestMetaFactoryVtable::<Self, MachineType>::new(),
                ) as *mut TestMetaFactoryBase<MachineType>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                    .as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        305,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TurboshaftInstructionSelectorTestWithParamVtable::<MachineType>::construct(
            this as *mut TurboshaftInstructionSelectorTestWithParamVtable<MachineType>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_SINGLE_INPUT_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_SINGLE_INPUT_TEST_VTABLE.0.1.slots as *const rt::Table;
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
    rt::VTable<WithParamInterface<MachineType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftInstructionSelectorPhiTestSingleInputTestVtable {
            destroy: TurboshaftInstructionSelectorPhiTestSingleInputTest::destroy,
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorPhiTestSingleInputTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                TurboshaftInstructionSelectorTest::set_up(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            tear_down: |p0| unsafe {
                TurboshaftInstructionSelectorTest::tear_down(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            test_body: TurboshaftInstructionSelectorPhiTestSingleInputTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TurboshaftInstructionSelectorPhiTestSingleInputTest, base.base_with_param_interface)
            as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<MachineType> {
            destroy: |p0| unsafe {
                TurboshaftInstructionSelectorPhiTestSingleInputTest::destroy((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorPhiTestSingleInputTest,
                    base.base_with_param_interface
                ))
                    as *mut TurboshaftInstructionSelectorPhiTestSingleInputTest)
            },
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorPhiTestSingleInputTest::destroy((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorPhiTestSingleInputTest,
                    base.base_with_param_interface
                ))
                    as *mut TurboshaftInstructionSelectorPhiTestSingleInputTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorPhiTestSingleInputTest,
                    base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub unsafe fn gtest_turboshaft_instruction_selector_test_turboshaft_instruction_selector_phi_test_eval_generate_name_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfo<MachineType>,
) {
    always_false();
    default_param_name_2::<MachineType>(ret, *info);
}

pub unsafe fn gtest_turboshaft_instruction_selector_test_turboshaft_instruction_selector_phi_test_eval_generator_(
    ret: *mut ParamGenerator<MachineType>,
) {
    ValueArray_4::<MachineType, MachineType>::to_machine_type_param_generator(
        ret,
        &values_2::<MachineType, MachineType>(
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
        ),
    );
}

pub static GTEST_TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_turboshaft_instruction_selector_test_turboshaft_instruction_selector_phi_test_dummy() {
    *GTEST_TURBOSHAFT_INSTRUCTION_SELECTOR_TEST_TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_DUMMY.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfoMachineType::add_test_suite_instantiation(
            ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_machine_type(
                UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"TurboshaftInstructionSelectorPhiTest".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                    .as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        333,
                    );
                    t_2.live()
                },
            ),
            {
                <basic_string<i8>>::construct_with_s(
                    t_4.p(),
                    c"TurboshaftInstructionSelectorTest".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_4.live()
            },
            Some(gtest_turboshaft_instruction_selector_test_turboshaft_instruction_selector_phi_test_eval_generator_),
            Some(
                gtest_turboshaft_instruction_selector_test_turboshaft_instruction_selector_phi_test_eval_generate_name_,
            ),
            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
            333,
        )
    };
}

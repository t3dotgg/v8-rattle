// Copyright 2024 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/reducer-test.cc, test/unittests/compiler/turboshaft/reducer-test.h

use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__memory::unique_ptr::{
    unique_ptr_Assembler_VariableReducer, unique_ptr_OptimizedCompilationInfo, unique_ptr_PipelineData,
    unique_ptr_ofstream,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__Cr___tree_node_51565, __Cr_op_ne_T_T_76893, __tree_const_iterator_OpIndex_202a};
use crate::lib::initializer_list::initializer_list;
use crate::lib::set::set_OpIndex;
use crate::lib::sstream::stringstream;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::flags::Flags;
use crate::src::base::iterator::iterator_range;
use crate::src::base::small_map::{SmallMap_fb36, SmallMap_fb36_const_iterator, SmallMap_fb36_iterator};
use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_b0ac7};
use crate::src::base::vector::base_Vector_d161b;
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::signature::Signature;
use crate::src::common::globals::kNoSourcePosition;
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::frame_states::{
    FrameStateFunctionInfo, FrameStateInfo, OutputFrameStateCombine, frame_state_type,
};
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, Assembler_GraphVisitor, EmitProjectionReducer, EmitProjectionReducer_1d92,
    EmitProjectionReducer_31bb, EmitProjectionReducer_3397, EmitProjectionReducer_4497, EmitProjectionReducer_5868,
    EmitProjectionReducer_6235, EmitProjectionReducer_6aec, EmitProjectionReducer_89b7, EmitProjectionReducer_a2c5,
    EmitProjectionReducer_a72d, EmitProjectionReducer_c39a, EmitProjectionReducer_cfa1, GraphEmitter_c6a5, ReducerBase,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::copying_phase::{GraphVisitor, GraphVisitor_e067};
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::deopt_data::FrameStateData_Builder;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
use crate::src::compiler::turboshaft::graph::{Graph, Graph_OpIndexIterator, Graph_OperationIterator, graph_origin};
use crate::src::compiler::turboshaft::index::{OpIndex, V, WordWithBits};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::turboshaft_LateLoadEliminationReducer_5058f;
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{Opcode, Operation};
use crate::src::compiler::turboshaft::phase::{PipelineData, TurboshaftPipelineKind, turboshaft_pipeline_kind};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducer;
use crate::src::compiler::turboshaft::sidetable::GrowingOpIndexSidetable;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_c194;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationReducer;
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{Handle, indirect_handle};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKind, code_kind};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::compiler::turboshaft::call_runtime_unittest::CallRuntimeTest_OptionalArguments_Test_TestBody_Lambda;
use crate::test_::unittests::compiler::turboshaft::control_flow_unittest::{
    ControlFlowTest_BranchElimination_Test_TestBody_Lambda, ControlFlowTest_DCEGoto_Test_TestBody_Lambda,
    ControlFlowTest_DefaultBlockInlining_Test_TestBody_Lambda,
    ControlFlowTest_LoopPeelingSingleInputPhi_Test_TestBody_Lambda, ControlFlowTest_LoopVar_Test_TestBody_Lambda,
    ControlFlowTest_SelectLoweringMergeFolding_Test_TestBody_Lambda,
    ControlFlowTest_SelectLoweringReturnMergeFolding_Test_TestBody_Lambda,
};
use crate::test_::unittests::compiler::turboshaft::duplication_optimization_reducer_unittest::{
    DuplicationOptimizationReducerTest_KeepComparisonInBranchBlock_Test_TestBody_Lambda,
    DuplicationOptimizationReducerTest_KeepComparisonNotInPredecessor_Test_TestBody_Lambda,
    DuplicationOptimizationReducerTest_KeepComparisonOutOfLoopHeader_Test_TestBody_Lambda,
    DuplicationOptimizationReducerTest_KeepComparisonWithEarlierUse_Test_TestBody_Lambda,
    DuplicationOptimizationReducerTest_SinkComparisonIntoBranchBlock_Test_TestBody_Lambda,
    DuplicationOptimizationReducerTest_SinkComparisonIntoSelectBlock_Test_TestBody_Lambda,
    DuplicationOptimizationReducerTest_SinkComparisonWithSharedInput_Test_TestBody_Lambda,
};
use crate::test_::unittests::compiler::turboshaft::late_load_elimination_reducer_unittest::{
    LateLoadEliminationReducerTest_CreateSimpleStoreLoadTest_Lambda,
    LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test_TestBody_Lambda_537,
    LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test_TestBody_Lambda_564,
    LateLoadEliminationReducerTest_IndexedStore_Invalidates_Offset_On_Other_Object_Test_TestBody_Lambda,
    LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacedByOtherLoad_Test_TestBody_Lambda,
    LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacingOtherLoad_Test_TestBody_Lambda,
    LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_Test_TestBody_Lambda,
    LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse_Test_TestBody_Lambda,
    LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalUse_Test_TestBody_Lambda,
    LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad_Test_TestBody_Lambda,
    LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad_Test_TestBody_Lambda,
    WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test_TestBody_Lambda,
    WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test_TestBody_Lambda,
    WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test_TestBody_Lambda,
    WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test_TestBody_Lambda,
    WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test_TestBody_Lambda,
    WasmLoadEliminationReducerTest_WasmAtomicStructGetNoElimination_Test_TestBody_Lambda,
    WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStore_Test_TestBody_Lambda,
    WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStructSet_Test_TestBody_Lambda,
    WasmLoadEliminationReducerTest_WasmStructGetInterveningStructSetOnFreshStruct_Test_TestBody_Lambda,
    WasmLoadEliminationReducerTest_WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet_Test_TestBody_Lambda,
    WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructAfterSupertypeStructSet_Test_TestBody_Lambda,
    WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructEscapedViaAssertNotNull_Test_TestBody_Lambda,
    WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructWithTypeCastAndAnnotation_Test_TestBody_Lambda,
    WasmLoadEliminationReducerTest_WasmStructGetOnNonSharedStructInterveningAtomicStructSet_Test_TestBody_Lambda,
    WasmLoadEliminationReducerTest_WasmTriviallyEliminatedStructGet_Test_TestBody_Lambda,
};
use crate::test_::unittests::compiler::turboshaft::load_store_address_hoisting_unittest::{
    ReducerTest_SimplifyAtomicStoreScaledIndexAndOffset_Test_TestBody_Lambda,
    ReducerTest_SimplifyAtomicStoreTaggedBaseZeroOffset_Test_TestBody_Lambda,
    ReducerTest_SimplifyAtomicStoreUnencodableOffset_Test_TestBody_Lambda,
};
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{
    LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test_TestBody_Lambda,
    LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test_TestBody_Lambda,
    LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test_TestBody_Lambda,
    LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test_TestBody_Lambda,
};
use crate::test_::unittests::compiler::turboshaft::machine_optimization_reducer_unittest::{
    MachineOptimizationReducerTest_DropRedundantShiftAmountMask_Test_TestBody_Lambda,
    MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test_TestBody_Lambda_570,
    MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test_TestBody_Lambda_588,
    MachineOptimizationReducerTest_KeepNarrowingShiftAmountMask_Test_TestBody_Lambda,
    MachineOptimizationReducerTest_MakeTupleOpExcludedFromUseCountAndUseMap_Test_TestBody_Lambda,
    MachineOptimizationReducerTest_ReduceNestedWord64Add128ToWord64Add3_Test_TestBody_Lambda,
    MachineOptimizationReducerTest_ReduceToWord32RorWithOrChain_Test_TestBody_Lambda,
    MachineOptimizationReducerTest_ReduceToWord32RorWithOrTreeMoreThan8Operands_Test_TestBody_Lambda,
    MachineOptimizationReducerTest_ReduceToWord32RorWithXorChain_Test_TestBody_Lambda,
    MachineOptimizationReducerTest_ReduceToWord32RorWithXorTreeMoreThan8Operands_Test_TestBody_Lambda,
    MachineOptimizationReducerTest_ReduceToWord32RorWithXorTree_Test_TestBody_Lambda,
    MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test_TestBody_Lambda_443,
    MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test_TestBody_Lambda_474,
    MachineOptimizationReducerTest_SelfComparisonLessThan_Test_TestBody_Lambda_507,
    MachineOptimizationReducerTest_SelfComparisonLessThan_Test_TestBody_Lambda_537,
};
use crate::test_::unittests::compiler::turboshaft::store_store_elimination_reducer_unittest::StoreStoreEliminationReducerTest_MergeObjectInitialzationStore_Test_TestBody_Lambda;
use crate::test_::unittests::compiler::turboshaft::typeswitch_unittest::TypeswitchTest_Simple_Test_TestBody_Lambda;
use crate::test_::unittests::compiler::turboshaft::wasm_simd_unittest::{
    WasmSimdTest_AddPairwiseMulI8Dot_Test_TestBody_Lambda,
    WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test_TestBody_Lambda,
    WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test_TestBody_Lambda,
    WasmSimdTest_FailureCaseDuplicateInputs2I32x4AddReduce_Test_TestBody_Lambda,
    WasmSimdTest_FailureCaseDuplicateInputsI32x4AddReduce_Test_TestBody_Lambda,
    WasmSimdTest_FailureCaseMixedInputsI32x4AddReduce_Test_TestBody_Lambda,
    WasmSimdTest_OptimizationCaseAsymmetricalI32x4AddReduce_Test_TestBody_Lambda,
    WasmSimdTest_OptimizationCaseSymmetricalI32x4AddReduce_Test_TestBody_Lambda,
    WasmSimdTest_PairwiseF32x4AddReduce_Test_TestBody_Lambda,
    WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test_TestBody_Lambda,
    WasmSimdTest_Simd128ConstantValueNumbering_Test_TestBody_Lambda,
    WasmSimdTest_Simd128ShuffleValueNumbering_Test_TestBody_Lambda,
    WasmSimdTest_Simd256ConstantValueNumbering_Test_TestBody_Lambda,
    WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test_TestBody_Lambda,
    WasmSimdTest_SingleExtMulI8Dot_Test_TestBody_Lambda, WasmSimdTest_UpperToLowerF32x4AddReduce_Test_TestBody_Lambda,
    WasmSimdTest_UpperToLowerI32x4AddReduce_Test_TestBody_Lambda,
};
use crate::test_::unittests::copies::lib::__algorithm::count_if::count_if_68a1;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::make_unique_Assembler_VariableReducer_0;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    Assembler_GraphVisitor_01e4, Assembler_GraphVisitor_04bb, Assembler_GraphVisitor_1320, Assembler_GraphVisitor_4f84,
    Assembler_GraphVisitor_79d5, Assembler_GraphVisitor_7f3a, Assembler_GraphVisitor_LoopPeelingReducer,
    Assembler_GraphVisitor_accf, Assembler_GraphVisitor_d259, Assembler_GraphVisitor_d67f, Assembler_GraphVisitor_edd0,
    Assembler_GraphVisitor_f472, Assembler_GraphVisitor_f4d1, Assembler_GraphVisitor_fe30, Assembler_VariableReducer,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducer_ec23;
use crate::test_::unittests::test_utils::{
    TestWithIsolate, TestWithNativeContextAndZone, WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp, UnitTest,
};

impl TestInstance {
    pub unsafe fn CompileWithBuiltinPipeline(this: *mut Self, call_descriptor: *mut CallDescriptor) -> Handle<Code> {
        let test_info = UnitTest::current_test_info(UnitTest::GetInstance());
        let code = Pipeline::GenerateCodeForTesting_PipelineData_ptr(
            (*this).data_,
            call_descriptor,
            TestInfo::name(test_info),
        );
        code.ToHandleChecked()
    }

    pub unsafe fn CompileAsJSBuiltin(this: *mut Self) -> Handle<Code> {
        let parameter_count = <base_SmallVector_fb147<OpIndex, 4>>::size(&raw const (*this).parameters_) as i32;
        let call_descriptor = Linkage::GetJSCallDescriptor(
            Self::zone(this),
            false,
            parameter_count,
            <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
        );
        Self::CompileWithBuiltinPipeline(this, call_descriptor)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestInstance {
    pub data_: *mut PipelineData,
    pub assembler_: unique_ptr_Assembler_VariableReducer,
    pub graph_: *mut Graph,
    pub stream_: unique_ptr_ofstream,
    pub isolate_: *mut Isolate,
    pub zone_: *mut Zone,
    pub context_: Handle<Context>,
    pub captured_operations_: SmallMap_fb36,
    pub parameters_: base_SmallVector_fb147<OpIndex, 4>,
}

impl rt::Destroy for TestInstance {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestInstance) { TestInstance::dtor(this) }
}

impl TestInstance {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <base_SmallVector_fb147<OpIndex, 4>>::base_dtor_3888b(&raw mut (*this).parameters_);
        SmallMap_fb36::base_dtor_bb526(&raw mut (*this).captured_operations_);
        unique_ptr_ofstream::__Cr_dtor_95312(&raw mut (*this).stream_);
        unique_ptr_Assembler_VariableReducer::__Cr_dtor_aa150(&raw mut (*this).assembler_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestInstance_CapturedOperation {
    pub instance: *mut TestInstance,
    pub input: OpIndex,
    pub generated_output: set_OpIndex,
}

impl rt::Destroy for TestInstance_CapturedOperation {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestInstance_CapturedOperation) { TestInstance_CapturedOperation::dtor(this) }
}

impl TestInstance_CapturedOperation {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).input = OpIndex::new();
        set_OpIndex::ctor(&raw mut (*this).generated_output);
    }

    #[inline]
    pub unsafe fn ctor_CapturedOperation_ref(this: *mut Self, p1: *mut Self) {
        (*this).instance = (*p1).instance;
        (*this).input = (*p1).input;
        set_OpIndex::ctor_T(&raw mut (*this).generated_output, &raw mut (*p1).generated_output);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).instance = (*p1).instance;
        (*this).input = (*p1).input;
        set_OpIndex::op_assign_set_OpIndex_ref(&raw mut (*this).generated_output, &raw mut (*p1).generated_output);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { set_OpIndex::__Cr_dtor_92975(&raw mut (*this).generated_output); }

    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        set_OpIndex::__Cr_empty_const_bcfa1(&raw const (*this).generated_output)
    }

    #[inline]
    pub unsafe fn Is(this: *const Self, index: OpIndex) -> bool {
        set_OpIndex::__Cr_size_const_35003(&raw const (*this).generated_output) == 1
            && set_OpIndex::contains_OpIndex_ref(&raw const (*this).generated_output, &raw const index)
    }

    #[inline]
    pub unsafe fn GetFirst<Op: Copy, const N: u8>(this: *const Self) -> *const Op {
        let mut begin_1 =
            set_OpIndex::__Cr_begin_const_c3da7::<__Cr___tree_node_51565<OpIndex>>(&raw const (*this).generated_output);
        let end_1 =
            set_OpIndex::__Cr_end_const_3a711::<__Cr___tree_node_51565<OpIndex>>(&raw const (*this).generated_output);
        while __Cr_op_ne_T_T_76893::<OpIndex, __Cr___tree_node_51565<OpIndex>>(begin_1, end_1) {
            let o = *__tree_const_iterator_OpIndex_202a::__Cr_op_deref_const_d92db(&raw const begin_1);
            let result =
                Operation::turboshaft_TryCast_1029_2b969::<Op, N>(Graph::Get(TestInstance::graph((*this).instance), o));
            if !result.is_null() {
                return result;
            }
            __tree_const_iterator_OpIndex_202a::op_inc(&raw mut begin_1);
        }
        std::ptr::null::<Op>()
    }

    #[inline]
    pub unsafe fn GetAs<Op: Copy, const N: u8>(this: *const Self) -> *const Op { Self::GetFirst::<Op, N>(this) }

    #[inline]
    pub unsafe fn Get(this: *const Self) -> *const Operation {
        Graph::Get(
            TestInstance::graph((*this).instance),
            *__tree_const_iterator_OpIndex_202a::__Cr_op_deref_const_d92db(&set_OpIndex::__Cr_begin_const_c3da7::<
                __Cr___tree_node_51565<OpIndex>,
            >(
                &raw const (*this).generated_output
            )),
        )
    }
}

impl TestInstance {
    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_400ad(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const CallRuntimeTest_OptionalArguments_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        CallRuntimeTest_OptionalArguments_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_969bb(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const ControlFlowTest_LoopPeelingSingleInputPhi_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        ControlFlowTest_LoopPeelingSingleInputPhi_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_5cc14(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const ControlFlowTest_DCEGoto_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        ControlFlowTest_DCEGoto_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_5da1a(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const ControlFlowTest_LoopVar_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        ControlFlowTest_LoopVar_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_39fdb(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const ControlFlowTest_DefaultBlockInlining_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        ControlFlowTest_DefaultBlockInlining_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_05cf9(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const ControlFlowTest_BranchElimination_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        ControlFlowTest_BranchElimination_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_d0cb1(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmLoadEliminationReducerTest_WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmLoadEliminationReducerTest_WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_d8ab5(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructEscapedViaAssertNotNull_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructEscapedViaAssertNotNull_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_bf77c(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructWithTypeCastAndAnnotation_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructWithTypeCastAndAnnotation_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_9504f(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_Test_TestBody_Lambda::call_TestInstance(
            builder, ret,
        );
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_09fae(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalUse_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalUse_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_4a5cb(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_7d690(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacingOtherLoad_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacingOtherLoad_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_26b78(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_1ed55(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacedByOtherLoad_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacedByOtherLoad_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_ffac3(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_78493(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test_TestBody_Lambda_537,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test_TestBody_Lambda_537::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_deec6(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test_TestBody_Lambda_564,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test_TestBody_Lambda_564::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_10d21(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test_TestBody_Lambda::call_TestInstance(
            builder, ret,
        );
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_36ba3(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test_TestBody_Lambda::call_TestInstance(
            builder, ret,
        );
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_96b15(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test_TestBody_Lambda::call_TestInstance(
            builder, ret,
        );
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_105de(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test_TestBody_Lambda::call_TestInstance(
            builder, ret,
        );
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_64a24(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test_TestBody_Lambda::call_TestInstance(
            builder, ret,
        );
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_fa5e4(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmLoadEliminationReducerTest_WasmTriviallyEliminatedStructGet_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmLoadEliminationReducerTest_WasmTriviallyEliminatedStructGet_Test_TestBody_Lambda::call_TestInstance(
            builder, ret,
        );
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_864c8(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmLoadEliminationReducerTest_WasmAtomicStructGetNoElimination_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmLoadEliminationReducerTest_WasmAtomicStructGetNoElimination_Test_TestBody_Lambda::call_TestInstance(
            builder, ret,
        );
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_fdfe3(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStructSet_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStructSet_Test_TestBody_Lambda::call_TestInstance(
            builder, ret,
        );
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_6eb6b(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmLoadEliminationReducerTest_WasmStructGetOnNonSharedStructInterveningAtomicStructSet_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmLoadEliminationReducerTest_WasmStructGetOnNonSharedStructInterveningAtomicStructSet_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_e57c5(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmLoadEliminationReducerTest_WasmStructGetInterveningStructSetOnFreshStruct_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmLoadEliminationReducerTest_WasmStructGetInterveningStructSetOnFreshStruct_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_bc856(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructAfterSupertypeStructSet_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructAfterSupertypeStructSet_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_647b3(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const ReducerTest_SimplifyAtomicStoreTaggedBaseZeroOffset_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        ReducerTest_SimplifyAtomicStoreTaggedBaseZeroOffset_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_0fcd5(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const ReducerTest_SimplifyAtomicStoreScaledIndexAndOffset_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        ReducerTest_SimplifyAtomicStoreScaledIndexAndOffset_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_37c36(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const ReducerTest_SimplifyAtomicStoreUnencodableOffset_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        ReducerTest_SimplifyAtomicStoreUnencodableOffset_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_49916(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_bf362(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_c5167(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_71b44(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_fe19d(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const StoreStoreEliminationReducerTest_MergeObjectInitialzationStore_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        StoreStoreEliminationReducerTest_MergeObjectInitialzationStore_Test_TestBody_Lambda::call_TestInstance(
            builder, ret,
        );
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_17238(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const TypeswitchTest_Simple_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        TypeswitchTest_Simple_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_68068(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmSimdTest_PairwiseF32x4AddReduce_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmSimdTest_PairwiseF32x4AddReduce_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_b0da4(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_5ea85(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmSimdTest_SingleExtMulI8Dot_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmSimdTest_SingleExtMulI8Dot_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_3386b(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmSimdTest_AddPairwiseMulI8Dot_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmSimdTest_AddPairwiseMulI8Dot_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_51fe5(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmSimdTest_UpperToLowerF32x4AddReduce_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmSimdTest_UpperToLowerF32x4AddReduce_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_d9f5e(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_a72f4(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmSimdTest_OptimizationCaseAsymmetricalI32x4AddReduce_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmSimdTest_OptimizationCaseAsymmetricalI32x4AddReduce_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_9e567(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmSimdTest_OptimizationCaseSymmetricalI32x4AddReduce_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmSimdTest_OptimizationCaseSymmetricalI32x4AddReduce_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_beb6b(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmSimdTest_FailureCaseDuplicateInputsI32x4AddReduce_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmSimdTest_FailureCaseDuplicateInputsI32x4AddReduce_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_ce574(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmSimdTest_FailureCaseDuplicateInputs2I32x4AddReduce_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmSimdTest_FailureCaseDuplicateInputs2I32x4AddReduce_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_06dcb(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmSimdTest_FailureCaseMixedInputsI32x4AddReduce_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmSimdTest_FailureCaseMixedInputsI32x4AddReduce_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_7ad48(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmSimdTest_Simd128ConstantValueNumbering_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmSimdTest_Simd128ConstantValueNumbering_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_fa2ed(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_14091(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmSimdTest_Simd128ShuffleValueNumbering_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmSimdTest_Simd128ShuffleValueNumbering_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_886b8(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_61710(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmSimdTest_Simd256ConstantValueNumbering_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmSimdTest_Simd256ConstantValueNumbering_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_66cd9(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const WasmSimdTest_UpperToLowerI32x4AddReduce_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_count {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        }
        WasmSimdTest_UpperToLowerI32x4AddReduce_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_46ba8(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const ControlFlowTest_SelectLoweringMergeFolding_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_reps.size() {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i as i32, *parameter_reps.op_index(i), std::ptr::null::<i8>()));
        }
        ControlFlowTest_SelectLoweringMergeFolding_Test_TestBody_Lambda::call(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_5ee1c(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const ControlFlowTest_SelectLoweringReturnMergeFolding_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_reps.size() {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i as i32, *parameter_reps.op_index(i), std::ptr::null::<i8>()));
        }
        ControlFlowTest_SelectLoweringReturnMergeFolding_Test_TestBody_Lambda::call(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_a82de(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const DuplicationOptimizationReducerTest_KeepComparisonInBranchBlock_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_reps.size() {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i as i32, *parameter_reps.op_index(i), std::ptr::null::<i8>()));
        }
        DuplicationOptimizationReducerTest_KeepComparisonInBranchBlock_Test_TestBody_Lambda::call_TestInstance(
            builder, ret,
        );
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_90b2e(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const DuplicationOptimizationReducerTest_KeepComparisonNotInPredecessor_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_reps.size() {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i as i32, *parameter_reps.op_index(i), std::ptr::null::<i8>()));
        }
        DuplicationOptimizationReducerTest_KeepComparisonNotInPredecessor_Test_TestBody_Lambda::call_TestInstance(
            builder, ret,
        );
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_26673(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const DuplicationOptimizationReducerTest_SinkComparisonWithSharedInput_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_reps.size() {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i as i32, *parameter_reps.op_index(i), std::ptr::null::<i8>()));
        }
        DuplicationOptimizationReducerTest_SinkComparisonWithSharedInput_Test_TestBody_Lambda::call_TestInstance(
            builder, ret,
        );
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_30061(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const DuplicationOptimizationReducerTest_KeepComparisonOutOfLoopHeader_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_reps.size() {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i as i32, *parameter_reps.op_index(i), std::ptr::null::<i8>()));
        }
        DuplicationOptimizationReducerTest_KeepComparisonOutOfLoopHeader_Test_TestBody_Lambda::call_TestInstance(
            builder, ret,
        );
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_09666(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const DuplicationOptimizationReducerTest_KeepComparisonWithEarlierUse_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_reps.size() {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i as i32, *parameter_reps.op_index(i), std::ptr::null::<i8>()));
        }
        DuplicationOptimizationReducerTest_KeepComparisonWithEarlierUse_Test_TestBody_Lambda::call_TestInstance(
            builder, ret,
        );
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_4ef04(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const DuplicationOptimizationReducerTest_SinkComparisonIntoBranchBlock_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_reps.size() {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i as i32, *parameter_reps.op_index(i), std::ptr::null::<i8>()));
        }
        DuplicationOptimizationReducerTest_SinkComparisonIntoBranchBlock_Test_TestBody_Lambda::call_TestInstance(
            builder, ret,
        );
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_b8845(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const DuplicationOptimizationReducerTest_SinkComparisonIntoSelectBlock_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_reps.size() {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i as i32, *parameter_reps.op_index(i), std::ptr::null::<i8>()));
        }
        DuplicationOptimizationReducerTest_SinkComparisonIntoSelectBlock_Test_TestBody_Lambda::call_TestInstance(
            builder, ret,
        );
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_cdd56(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStore_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_reps.size() {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i as i32, *parameter_reps.op_index(i), std::ptr::null::<i8>()));
        }
        WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStore_Test_TestBody_Lambda::call_TestInstance(
            builder, ret,
        );
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_d1f43(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const LateLoadEliminationReducerTest_IndexedStore_Invalidates_Offset_On_Other_Object_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_reps.size() {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i as i32, *parameter_reps.op_index(i), std::ptr::null::<i8>()));
        }
        LateLoadEliminationReducerTest_IndexedStore_Invalidates_Offset_On_Other_Object_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn CreateFromGraph<const N: usize>(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const LateLoadEliminationReducerTest_CreateSimpleStoreLoadTest_Lambda<WordWithBits<N>>,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_reps.size() {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i as i32, *parameter_reps.op_index(i), std::ptr::null::<i8>()));
        }
        LateLoadEliminationReducerTest_CreateSimpleStoreLoadTest_Lambda::<WordWithBits<N>>::call(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn GetParameter<T: Copy>(this: *mut Self, index: i32) -> V<T> {
        V::<T>::new_OpIndex(*<base_SmallVector_fb147<OpIndex, 4>>::op_index(
            &raw mut (*this).parameters_,
            index as usize,
        ))
    }

    #[inline]
    pub unsafe fn Capture_T<T: Copy>(this: *mut Self, input: V<T>, key: *const basic_string<i8>) -> V<T> {
        V::<T>::Cast(Self::Capture(this, input.base, key))
    }

    #[inline]
    pub unsafe fn GetCapturedAs<Op: Copy, const N: u8>(this: *const Self, key: *const basic_string<i8>) -> *const Op {
        TestInstance_CapturedOperation::GetAs::<Op, N>(Self::GetCapture(this, key))
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_98354(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const MachineOptimizationReducerTest_ReduceToWord32RorWithXorTreeMoreThan8Operands_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_reps.size() {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i as i32, *parameter_reps.op_index(i), std::ptr::null::<i8>()));
        }
        MachineOptimizationReducerTest_ReduceToWord32RorWithXorTreeMoreThan8Operands_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_3636b(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const MachineOptimizationReducerTest_ReduceToWord32RorWithXorChain_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_reps.size() {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i as i32, *parameter_reps.op_index(i), std::ptr::null::<i8>()));
        }
        MachineOptimizationReducerTest_ReduceToWord32RorWithXorChain_Test_TestBody_Lambda::call_TestInstance(
            builder, ret,
        );
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_06609(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const MachineOptimizationReducerTest_ReduceToWord32RorWithOrTreeMoreThan8Operands_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_reps.size() {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i as i32, *parameter_reps.op_index(i), std::ptr::null::<i8>()));
        }
        MachineOptimizationReducerTest_ReduceToWord32RorWithOrTreeMoreThan8Operands_Test_TestBody_Lambda::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_afe71(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const MachineOptimizationReducerTest_DropRedundantShiftAmountMask_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_reps.size() {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i as i32, *parameter_reps.op_index(i), std::ptr::null::<i8>()));
        }
        MachineOptimizationReducerTest_DropRedundantShiftAmountMask_Test_TestBody_Lambda::call_TestInstance(
            builder, ret,
        );
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_41e64(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const MachineOptimizationReducerTest_KeepNarrowingShiftAmountMask_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_reps.size() {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i as i32, *parameter_reps.op_index(i), std::ptr::null::<i8>()));
        }
        MachineOptimizationReducerTest_KeepNarrowingShiftAmountMask_Test_TestBody_Lambda::call_TestInstance(
            builder, ret,
        );
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_166e9(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const MachineOptimizationReducerTest_MakeTupleOpExcludedFromUseCountAndUseMap_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_reps.size() {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i as i32, *parameter_reps.op_index(i), std::ptr::null::<i8>()));
        }
        MachineOptimizationReducerTest_MakeTupleOpExcludedFromUseCountAndUseMap_Test_TestBody_Lambda::call_TestInstance(
            builder, ret,
        );
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_2d986(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const MachineOptimizationReducerTest_ReduceNestedWord64Add128ToWord64Add3_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_reps.size() {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i as i32, *parameter_reps.op_index(i), std::ptr::null::<i8>()));
        }
        MachineOptimizationReducerTest_ReduceNestedWord64Add128ToWord64Add3_Test_TestBody_Lambda::call_TestInstance(
            builder, ret,
        );
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_d272b(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test_TestBody_Lambda_443,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_reps.size() {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i as i32, *parameter_reps.op_index(i), std::ptr::null::<i8>()));
        }
        MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test_TestBody_Lambda_443::call_TestInstance(
            builder, ret,
        );
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_5aacc(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test_TestBody_Lambda_474,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_reps.size() {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i as i32, *parameter_reps.op_index(i), std::ptr::null::<i8>()));
        }
        MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test_TestBody_Lambda_474::call_TestInstance(
            builder, ret,
        );
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_e0fec(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const MachineOptimizationReducerTest_SelfComparisonLessThan_Test_TestBody_Lambda_507,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_reps.size() {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i as i32, *parameter_reps.op_index(i), std::ptr::null::<i8>()));
        }
        MachineOptimizationReducerTest_SelfComparisonLessThan_Test_TestBody_Lambda_507::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_b486b(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const MachineOptimizationReducerTest_SelfComparisonLessThan_Test_TestBody_Lambda_537,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_reps.size() {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i as i32, *parameter_reps.op_index(i), std::ptr::null::<i8>()));
        }
        MachineOptimizationReducerTest_SelfComparisonLessThan_Test_TestBody_Lambda_537::call_TestInstance(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_a0968(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test_TestBody_Lambda_570,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_reps.size() {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i as i32, *parameter_reps.op_index(i), std::ptr::null::<i8>()));
        }
        MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test_TestBody_Lambda_570::call_TestInstance(
            builder, ret,
        );
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_fd970(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test_TestBody_Lambda_588,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_reps.size() {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i as i32, *parameter_reps.op_index(i), std::ptr::null::<i8>()));
        }
        MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test_TestBody_Lambda_588::call_TestInstance(
            builder, ret,
        );
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_0ea75(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const MachineOptimizationReducerTest_ReduceToWord32RorWithOrChain_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_reps.size() {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i as i32, *parameter_reps.op_index(i), std::ptr::null::<i8>()));
        }
        MachineOptimizationReducerTest_ReduceToWord32RorWithOrChain_Test_TestBody_Lambda::call_TestInstance(
            builder, ret,
        );
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_43a06(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const MachineOptimizationReducerTest_ReduceToWord32RorWithXorTree_Test_TestBody_Lambda,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::ctor(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = Assembler_VariableReducer::NewBlock(Self::Asm(ret));
        Assembler_VariableReducer::Bind(Self::Asm(ret), start_block, SourceLocation::CurrentIfDebug());
        for i in 0..parameter_reps.size() {
            <base_SmallVector_fb147<OpIndex, 4>>::base_push_back_T_935c9(&raw mut (*ret).parameters_, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_a0604(&raw mut (*Self::Asm(ret)).base_VariableReducer_c677.base.base.base.base, i as i32, *parameter_reps.op_index(i), std::ptr::null::<i8>()));
        }
        MachineOptimizationReducerTest_ReduceToWord32RorWithXorTree_Test_TestBody_Lambda::call_TestInstance(
            builder, ret,
        );
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::ClearAssembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_VariableReducer { (*this).assembler_.op_deref() }

    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut Graph { (*this).graph_ }

    #[inline]
    pub unsafe fn factory(this: *mut Self) -> *mut Factory { Isolate::factory((*this).isolate_) }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone_ }

    #[inline]
    pub unsafe fn context(this: *mut Self) -> V<Context> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::HeapConstantNoHole::<Context>(
            &raw mut (*Self::Asm(this)).base_VariableReducer_c677.base.base.base.base,
            (*this).context_,
        )
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> *mut Assembler_VariableReducer { Self::Asm(this) }

    #[inline]
    pub unsafe fn ClearAssembler(this: *mut Self) {
        unique_ptr_Assembler_VariableReducer::reset_Assembler_VariableReducer_ptr(
            &raw mut (*this).assembler_,
            std::ptr::null_mut::<Assembler_VariableReducer>(),
        );
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, trace_reductions: bool) {
        rt::local!(phase, Assembler_GraphVisitor);
        Assembler_GraphVisitor::ctor(
            phase,
            (*this).data_,
            Self::graph(this),
            Graph::GetOrCreateCompanion(Self::graph(this)),
            (*this).zone_,
        );
        let _phase = rt::guard(phase);
        GraphVisitor::<EmitProjectionReducer_cfa1>::turboshaft_VisitGraph_0_118_3ee69(
            &raw mut (*phase).base_GraphVisitor_8ec1,
        );
        // Map all captured inputs.
        let mut begin_1 = SmallMap_fb36::base_begin_cb9fb(&raw mut (*this).captured_operations_);
        let end_1 = SmallMap_fb36::base_end_fbda3(&raw mut (*this).captured_operations_);
        while !SmallMap_fb36_iterator::base_op_eq_iterator_ref_const_965ef(&raw const begin_1, end_1) {
            {
                let parts = SmallMap_fb36_iterator::base_op_deref_const_335bd(&raw const begin_1);
                let captured = &raw mut (*parts).second;
                rt::local!(temp, set_OpIndex);
                set_OpIndex::ctor_T(temp, &raw mut (*captured).generated_output);
                let _temp = rt::guard(temp);
                let range_2 = Graph::AllOperationIndices((*this).graph_);
                let mut begin_2 = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const range_2);
                let end_2 = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const range_2);
                while begin_2.op_ne(end_2) {
                    let index = begin_2.op_deref();
                    let origin = *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
                        Graph::operation_origins((*this).graph_),
                        index,
                    );
                    if set_OpIndex::contains_OpIndex_ref(temp, &raw const origin) {
                        set_OpIndex::__Cr_insert_OpIndex_ref_5b300(
                            &raw mut (*captured).generated_output,
                            &raw const index,
                        );
                    }
                    Graph_OpIndexIterator::op_inc(&raw mut begin_2);
                }
            }
            SmallMap_fb36_iterator::base_op_inc_20aad(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn Run_1f74(this: *mut Self, trace_reductions: bool) {
        rt::local!(phase, Assembler_GraphVisitor_edd0);
        Assembler_GraphVisitor_edd0::ctor(
            phase,
            (*this).data_,
            Self::graph(this),
            Graph::GetOrCreateCompanion(Self::graph(this)),
            (*this).zone_,
        );
        let _phase = rt::guard(phase);
        GraphVisitor_e067::turboshaft_VisitGraph_0_118_a60e5(&raw mut (*phase).base_GraphVisitor_e067);
        // Map all captured inputs.
        let mut begin_1 = SmallMap_fb36::base_begin_cb9fb(&raw mut (*this).captured_operations_);
        let end_1 = SmallMap_fb36::base_end_fbda3(&raw mut (*this).captured_operations_);
        while !SmallMap_fb36_iterator::base_op_eq_iterator_ref_const_965ef(&raw const begin_1, end_1) {
            {
                let parts = SmallMap_fb36_iterator::base_op_deref_const_335bd(&raw const begin_1);
                let captured = &raw mut (*parts).second;
                rt::local!(temp, set_OpIndex);
                set_OpIndex::ctor_T(temp, &raw mut (*captured).generated_output);
                let _temp = rt::guard(temp);
                let range_2 = Graph::AllOperationIndices((*this).graph_);
                let mut begin_2 = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const range_2);
                let end_2 = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const range_2);
                while begin_2.op_ne(end_2) {
                    let index = begin_2.op_deref();
                    let origin = *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
                        Graph::operation_origins((*this).graph_),
                        index,
                    );
                    if set_OpIndex::contains_OpIndex_ref(temp, &raw const origin) {
                        set_OpIndex::__Cr_insert_OpIndex_ref_5b300(
                            &raw mut (*captured).generated_output,
                            &raw const index,
                        );
                    }
                    Graph_OpIndexIterator::op_inc(&raw mut begin_2);
                }
            }
            SmallMap_fb36_iterator::base_op_inc_20aad(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn Run_BranchEliminationReducer(this: *mut Self, trace_reductions: bool) {
        rt::local!(phase, Assembler_GraphVisitor_d67f);
        Assembler_GraphVisitor_d67f::ctor(
            phase,
            (*this).data_,
            Self::graph(this),
            Graph::GetOrCreateCompanion(Self::graph(this)),
            (*this).zone_,
        );
        let _phase = rt::guard(phase);
        GraphVisitor::<BranchEliminationReducer<EmitProjectionReducer_a72d>>::turboshaft_VisitGraph_0_118_a902d(
            &raw mut (*phase).base_GraphVisitor_cea6,
        );
        // Map all captured inputs.
        let mut begin_1 = SmallMap_fb36::base_begin_cb9fb(&raw mut (*this).captured_operations_);
        let end_1 = SmallMap_fb36::base_end_fbda3(&raw mut (*this).captured_operations_);
        while !SmallMap_fb36_iterator::base_op_eq_iterator_ref_const_965ef(&raw const begin_1, end_1) {
            {
                let parts = SmallMap_fb36_iterator::base_op_deref_const_335bd(&raw const begin_1);
                let captured = &raw mut (*parts).second;
                rt::local!(temp, set_OpIndex);
                set_OpIndex::ctor_T(temp, &raw mut (*captured).generated_output);
                let _temp = rt::guard(temp);
                let range_2 = Graph::AllOperationIndices((*this).graph_);
                let mut begin_2 = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const range_2);
                let end_2 = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const range_2);
                while begin_2.op_ne(end_2) {
                    let index = begin_2.op_deref();
                    let origin = *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
                        Graph::operation_origins((*this).graph_),
                        index,
                    );
                    if set_OpIndex::contains_OpIndex_ref(temp, &raw const origin) {
                        set_OpIndex::__Cr_insert_OpIndex_ref_5b300(
                            &raw mut (*captured).generated_output,
                            &raw const index,
                        );
                    }
                    Graph_OpIndexIterator::op_inc(&raw mut begin_2);
                }
            }
            SmallMap_fb36_iterator::base_op_inc_20aad(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn Run_DeadCodeEliminationReducer(this: *mut Self, trace_reductions: bool) {
        rt::local!(phase, Assembler_GraphVisitor_1320);
        Assembler_GraphVisitor_1320::ctor(
            phase,
            (*this).data_,
            Self::graph(this),
            Graph::GetOrCreateCompanion(Self::graph(this)),
            (*this).zone_,
        );
        let _phase = rt::guard(phase);
        GraphVisitor::<DeadCodeEliminationReducer<EmitProjectionReducer_6aec>>::turboshaft_VisitGraph_0_118_9e05c(
            &raw mut (*phase).base_GraphVisitor_a699,
        );
        // Map all captured inputs.
        let mut begin_1 = SmallMap_fb36::base_begin_cb9fb(&raw mut (*this).captured_operations_);
        let end_1 = SmallMap_fb36::base_end_fbda3(&raw mut (*this).captured_operations_);
        while !SmallMap_fb36_iterator::base_op_eq_iterator_ref_const_965ef(&raw const begin_1, end_1) {
            {
                let parts = SmallMap_fb36_iterator::base_op_deref_const_335bd(&raw const begin_1);
                let captured = &raw mut (*parts).second;
                rt::local!(temp, set_OpIndex);
                set_OpIndex::ctor_T(temp, &raw mut (*captured).generated_output);
                let _temp = rt::guard(temp);
                let range_2 = Graph::AllOperationIndices((*this).graph_);
                let mut begin_2 = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const range_2);
                let end_2 = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const range_2);
                while begin_2.op_ne(end_2) {
                    let index = begin_2.op_deref();
                    let origin = *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
                        Graph::operation_origins((*this).graph_),
                        index,
                    );
                    if set_OpIndex::contains_OpIndex_ref(temp, &raw const origin) {
                        set_OpIndex::__Cr_insert_OpIndex_ref_5b300(
                            &raw mut (*captured).generated_output,
                            &raw const index,
                        );
                    }
                    Graph_OpIndexIterator::op_inc(&raw mut begin_2);
                }
            }
            SmallMap_fb36_iterator::base_op_inc_20aad(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn Run_DuplicationOptimizationReducer(this: *mut Self, trace_reductions: bool) {
        rt::local!(phase, Assembler_GraphVisitor_7f3a);
        Assembler_GraphVisitor_7f3a::ctor(
            phase,
            (*this).data_,
            Self::graph(this),
            Graph::GetOrCreateCompanion(Self::graph(this)),
            (*this).zone_,
        );
        let _phase = rt::guard(phase);
        GraphVisitor::<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>::turboshaft_VisitGraph_0_118_02aa7(
            &raw mut (*phase).base_GraphVisitor_2609,
        );
        // Map all captured inputs.
        let mut begin_1 = SmallMap_fb36::base_begin_cb9fb(&raw mut (*this).captured_operations_);
        let end_1 = SmallMap_fb36::base_end_fbda3(&raw mut (*this).captured_operations_);
        while !SmallMap_fb36_iterator::base_op_eq_iterator_ref_const_965ef(&raw const begin_1, end_1) {
            {
                let parts = SmallMap_fb36_iterator::base_op_deref_const_335bd(&raw const begin_1);
                let captured = &raw mut (*parts).second;
                rt::local!(temp, set_OpIndex);
                set_OpIndex::ctor_T(temp, &raw mut (*captured).generated_output);
                let _temp = rt::guard(temp);
                let range_2 = Graph::AllOperationIndices((*this).graph_);
                let mut begin_2 = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const range_2);
                let end_2 = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const range_2);
                while begin_2.op_ne(end_2) {
                    let index = begin_2.op_deref();
                    let origin = *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
                        Graph::operation_origins((*this).graph_),
                        index,
                    );
                    if set_OpIndex::contains_OpIndex_ref(temp, &raw const origin) {
                        set_OpIndex::__Cr_insert_OpIndex_ref_5b300(
                            &raw mut (*captured).generated_output,
                            &raw const index,
                        );
                    }
                    Graph_OpIndexIterator::op_inc(&raw mut begin_2);
                }
            }
            SmallMap_fb36_iterator::base_op_inc_20aad(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn Run_e7b4(this: *mut Self, trace_reductions: bool) {
        rt::local!(phase, Assembler_GraphVisitor_f472);
        Assembler_GraphVisitor_f472::ctor(
            phase,
            (*this).data_,
            Self::graph(this),
            Graph::GetOrCreateCompanion(Self::graph(this)),
            (*this).zone_,
        );
        let _phase = rt::guard(phase);
        GraphVisitor::<InstructionSelectionNormalizationReducer<EmitProjectionReducer_3397>>::turboshaft_VisitGraph_0_118_68e05(&raw mut (*phase).base_GraphVisitor_2a23);
        // Map all captured inputs.
        let mut begin_1 = SmallMap_fb36::base_begin_cb9fb(&raw mut (*this).captured_operations_);
        let end_1 = SmallMap_fb36::base_end_fbda3(&raw mut (*this).captured_operations_);
        while !SmallMap_fb36_iterator::base_op_eq_iterator_ref_const_965ef(&raw const begin_1, end_1) {
            {
                let parts = SmallMap_fb36_iterator::base_op_deref_const_335bd(&raw const begin_1);
                let captured = &raw mut (*parts).second;
                rt::local!(temp, set_OpIndex);
                set_OpIndex::ctor_T(temp, &raw mut (*captured).generated_output);
                let _temp = rt::guard(temp);
                let range_2 = Graph::AllOperationIndices((*this).graph_);
                let mut begin_2 = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const range_2);
                let end_2 = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const range_2);
                while begin_2.op_ne(end_2) {
                    let index = begin_2.op_deref();
                    let origin = *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
                        Graph::operation_origins((*this).graph_),
                        index,
                    );
                    if set_OpIndex::contains_OpIndex_ref(temp, &raw const origin) {
                        set_OpIndex::__Cr_insert_OpIndex_ref_5b300(
                            &raw mut (*captured).generated_output,
                            &raw const index,
                        );
                    }
                    Graph_OpIndexIterator::op_inc(&raw mut begin_2);
                }
            }
            SmallMap_fb36_iterator::base_op_inc_20aad(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn Run_LateLoadEliminationReducer(this: *mut Self, trace_reductions: bool) {
        rt::local!(phase, Assembler_GraphVisitor_accf);
        Assembler_GraphVisitor_accf::ctor(
            phase,
            (*this).data_,
            Self::graph(this),
            Graph::GetOrCreateCompanion(Self::graph(this)),
            (*this).zone_,
        );
        let _phase = rt::guard(phase);
        GraphVisitor::<turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>>::turboshaft_VisitGraph_0_118_06513(&raw mut (*phase).base_GraphVisitor_a230);
        // Map all captured inputs.
        let mut begin_1 = SmallMap_fb36::base_begin_cb9fb(&raw mut (*this).captured_operations_);
        let end_1 = SmallMap_fb36::base_end_fbda3(&raw mut (*this).captured_operations_);
        while !SmallMap_fb36_iterator::base_op_eq_iterator_ref_const_965ef(&raw const begin_1, end_1) {
            {
                let parts = SmallMap_fb36_iterator::base_op_deref_const_335bd(&raw const begin_1);
                let captured = &raw mut (*parts).second;
                rt::local!(temp, set_OpIndex);
                set_OpIndex::ctor_T(temp, &raw mut (*captured).generated_output);
                let _temp = rt::guard(temp);
                let range_2 = Graph::AllOperationIndices((*this).graph_);
                let mut begin_2 = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const range_2);
                let end_2 = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const range_2);
                while begin_2.op_ne(end_2) {
                    let index = begin_2.op_deref();
                    let origin = *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
                        Graph::operation_origins((*this).graph_),
                        index,
                    );
                    if set_OpIndex::contains_OpIndex_ref(temp, &raw const origin) {
                        set_OpIndex::__Cr_insert_OpIndex_ref_5b300(
                            &raw mut (*captured).generated_output,
                            &raw const index,
                        );
                    }
                    Graph_OpIndexIterator::op_inc(&raw mut begin_2);
                }
            }
            SmallMap_fb36_iterator::base_op_inc_20aad(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn Run_LoadStoreSimplificationReducer(this: *mut Self, trace_reductions: bool) {
        rt::local!(phase, Assembler_GraphVisitor_fe30);
        Assembler_GraphVisitor_fe30::ctor(
            phase,
            (*this).data_,
            Self::graph(this),
            Graph::GetOrCreateCompanion(Self::graph(this)),
            (*this).zone_,
        );
        let _phase = rt::guard(phase);
        GraphVisitor::<LoadStoreSimplificationReducer<EmitProjectionReducer_5868>>::turboshaft_VisitGraph_0_118_6032f(
            &raw mut (*phase).base_GraphVisitor_3294,
        );
        // Map all captured inputs.
        let mut begin_1 = SmallMap_fb36::base_begin_cb9fb(&raw mut (*this).captured_operations_);
        let end_1 = SmallMap_fb36::base_end_fbda3(&raw mut (*this).captured_operations_);
        while !SmallMap_fb36_iterator::base_op_eq_iterator_ref_const_965ef(&raw const begin_1, end_1) {
            {
                let parts = SmallMap_fb36_iterator::base_op_deref_const_335bd(&raw const begin_1);
                let captured = &raw mut (*parts).second;
                rt::local!(temp, set_OpIndex);
                set_OpIndex::ctor_T(temp, &raw mut (*captured).generated_output);
                let _temp = rt::guard(temp);
                let range_2 = Graph::AllOperationIndices((*this).graph_);
                let mut begin_2 = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const range_2);
                let end_2 = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const range_2);
                while begin_2.op_ne(end_2) {
                    let index = begin_2.op_deref();
                    let origin = *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
                        Graph::operation_origins((*this).graph_),
                        index,
                    );
                    if set_OpIndex::contains_OpIndex_ref(temp, &raw const origin) {
                        set_OpIndex::__Cr_insert_OpIndex_ref_5b300(
                            &raw mut (*captured).generated_output,
                            &raw const index,
                        );
                    }
                    Graph_OpIndexIterator::op_inc(&raw mut begin_2);
                }
            }
            SmallMap_fb36_iterator::base_op_inc_20aad(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn Run_LoopPeelingReducer(this: *mut Self, trace_reductions: bool) {
        rt::local!(phase, Assembler_GraphVisitor_LoopPeelingReducer);
        Assembler_GraphVisitor_LoopPeelingReducer::ctor(
            phase,
            (*this).data_,
            Self::graph(this),
            Graph::GetOrCreateCompanion(Self::graph(this)),
            (*this).zone_,
        );
        let _phase = rt::guard(phase);
        GraphVisitor::<LoopPeelingReducer_ec23>::turboshaft_VisitGraph_0_118_765dd(
            &raw mut (*phase).base_GraphVisitor_d639,
        );
        // Map all captured inputs.
        let mut begin_1 = SmallMap_fb36::base_begin_cb9fb(&raw mut (*this).captured_operations_);
        let end_1 = SmallMap_fb36::base_end_fbda3(&raw mut (*this).captured_operations_);
        while !SmallMap_fb36_iterator::base_op_eq_iterator_ref_const_965ef(&raw const begin_1, end_1) {
            {
                let parts = SmallMap_fb36_iterator::base_op_deref_const_335bd(&raw const begin_1);
                let captured = &raw mut (*parts).second;
                rt::local!(temp, set_OpIndex);
                set_OpIndex::ctor_T(temp, &raw mut (*captured).generated_output);
                let _temp = rt::guard(temp);
                let range_2 = Graph::AllOperationIndices((*this).graph_);
                let mut begin_2 = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const range_2);
                let end_2 = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const range_2);
                while begin_2.op_ne(end_2) {
                    let index = begin_2.op_deref();
                    let origin = *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
                        Graph::operation_origins((*this).graph_),
                        index,
                    );
                    if set_OpIndex::contains_OpIndex_ref(temp, &raw const origin) {
                        set_OpIndex::__Cr_insert_OpIndex_ref_5b300(
                            &raw mut (*captured).generated_output,
                            &raw const index,
                        );
                    }
                    Graph_OpIndexIterator::op_inc(&raw mut begin_2);
                }
            }
            SmallMap_fb36_iterator::base_op_inc_20aad(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn Run_MachineLoweringReducer(this: *mut Self, trace_reductions: bool) {
        rt::local!(phase, Assembler_GraphVisitor_04bb);
        Assembler_GraphVisitor_04bb::ctor(
            phase,
            (*this).data_,
            Self::graph(this),
            Graph::GetOrCreateCompanion(Self::graph(this)),
            (*this).zone_,
        );
        let _phase = rt::guard(phase);
        GraphVisitor::<MachineLoweringReducer<EmitProjectionReducer_4497>>::turboshaft_VisitGraph_0_118_98260(
            &raw mut (*phase).base_GraphVisitor_24f2,
        );
        // Map all captured inputs.
        let mut begin_1 = SmallMap_fb36::base_begin_cb9fb(&raw mut (*this).captured_operations_);
        let end_1 = SmallMap_fb36::base_end_fbda3(&raw mut (*this).captured_operations_);
        while !SmallMap_fb36_iterator::base_op_eq_iterator_ref_const_965ef(&raw const begin_1, end_1) {
            {
                let parts = SmallMap_fb36_iterator::base_op_deref_const_335bd(&raw const begin_1);
                let captured = &raw mut (*parts).second;
                rt::local!(temp, set_OpIndex);
                set_OpIndex::ctor_T(temp, &raw mut (*captured).generated_output);
                let _temp = rt::guard(temp);
                let range_2 = Graph::AllOperationIndices((*this).graph_);
                let mut begin_2 = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const range_2);
                let end_2 = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const range_2);
                while begin_2.op_ne(end_2) {
                    let index = begin_2.op_deref();
                    let origin = *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
                        Graph::operation_origins((*this).graph_),
                        index,
                    );
                    if set_OpIndex::contains_OpIndex_ref(temp, &raw const origin) {
                        set_OpIndex::__Cr_insert_OpIndex_ref_5b300(
                            &raw mut (*captured).generated_output,
                            &raw const index,
                        );
                    }
                    Graph_OpIndexIterator::op_inc(&raw mut begin_2);
                }
            }
            SmallMap_fb36_iterator::base_op_inc_20aad(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn Run_MachineOptimizationReducer(this: *mut Self, trace_reductions: bool) {
        rt::local!(phase, Assembler_GraphVisitor_01e4);
        Assembler_GraphVisitor_01e4::ctor(
            phase,
            (*this).data_,
            Self::graph(this),
            Graph::GetOrCreateCompanion(Self::graph(this)),
            (*this).zone_,
        );
        let _phase = rt::guard(phase);
        GraphVisitor::<MachineOptimizationReducer<EmitProjectionReducer_c39a>>::turboshaft_VisitGraph_0_118_45022(
            &raw mut (*phase).base_GraphVisitor_161e,
        );
        // Map all captured inputs.
        let mut begin_1 = SmallMap_fb36::base_begin_cb9fb(&raw mut (*this).captured_operations_);
        let end_1 = SmallMap_fb36::base_end_fbda3(&raw mut (*this).captured_operations_);
        while !SmallMap_fb36_iterator::base_op_eq_iterator_ref_const_965ef(&raw const begin_1, end_1) {
            {
                let parts = SmallMap_fb36_iterator::base_op_deref_const_335bd(&raw const begin_1);
                let captured = &raw mut (*parts).second;
                rt::local!(temp, set_OpIndex);
                set_OpIndex::ctor_T(temp, &raw mut (*captured).generated_output);
                let _temp = rt::guard(temp);
                let range_2 = Graph::AllOperationIndices((*this).graph_);
                let mut begin_2 = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const range_2);
                let end_2 = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const range_2);
                while begin_2.op_ne(end_2) {
                    let index = begin_2.op_deref();
                    let origin = *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
                        Graph::operation_origins((*this).graph_),
                        index,
                    );
                    if set_OpIndex::contains_OpIndex_ref(temp, &raw const origin) {
                        set_OpIndex::__Cr_insert_OpIndex_ref_5b300(
                            &raw mut (*captured).generated_output,
                            &raw const index,
                        );
                    }
                    Graph_OpIndexIterator::op_inc(&raw mut begin_2);
                }
            }
            SmallMap_fb36_iterator::base_op_inc_20aad(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn Run_SelectLoweringReducer(this: *mut Self, trace_reductions: bool) {
        rt::local!(phase, Assembler_GraphVisitor_4f84);
        Assembler_GraphVisitor_4f84::ctor(
            phase,
            (*this).data_,
            Self::graph(this),
            Graph::GetOrCreateCompanion(Self::graph(this)),
            (*this).zone_,
        );
        let _phase = rt::guard(phase);
        GraphVisitor::<SelectLoweringReducer<EmitProjectionReducer_31bb>>::turboshaft_VisitGraph_0_118_9a425(
            &raw mut (*phase).base_GraphVisitor_f4f1,
        );
        // Map all captured inputs.
        let mut begin_1 = SmallMap_fb36::base_begin_cb9fb(&raw mut (*this).captured_operations_);
        let end_1 = SmallMap_fb36::base_end_fbda3(&raw mut (*this).captured_operations_);
        while !SmallMap_fb36_iterator::base_op_eq_iterator_ref_const_965ef(&raw const begin_1, end_1) {
            {
                let parts = SmallMap_fb36_iterator::base_op_deref_const_335bd(&raw const begin_1);
                let captured = &raw mut (*parts).second;
                rt::local!(temp, set_OpIndex);
                set_OpIndex::ctor_T(temp, &raw mut (*captured).generated_output);
                let _temp = rt::guard(temp);
                let range_2 = Graph::AllOperationIndices((*this).graph_);
                let mut begin_2 = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const range_2);
                let end_2 = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const range_2);
                while begin_2.op_ne(end_2) {
                    let index = begin_2.op_deref();
                    let origin = *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
                        Graph::operation_origins((*this).graph_),
                        index,
                    );
                    if set_OpIndex::contains_OpIndex_ref(temp, &raw const origin) {
                        set_OpIndex::__Cr_insert_OpIndex_ref_5b300(
                            &raw mut (*captured).generated_output,
                            &raw const index,
                        );
                    }
                    Graph_OpIndexIterator::op_inc(&raw mut begin_2);
                }
            }
            SmallMap_fb36_iterator::base_op_inc_20aad(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn Run_StoreStoreEliminationReducer(this: *mut Self, trace_reductions: bool) {
        rt::local!(phase, Assembler_GraphVisitor_79d5);
        Assembler_GraphVisitor_79d5::ctor(
            phase,
            (*this).data_,
            Self::graph(this),
            Graph::GetOrCreateCompanion(Self::graph(this)),
            (*this).zone_,
        );
        let _phase = rt::guard(phase);
        GraphVisitor::<StoreStoreEliminationReducer<EmitProjectionReducer_89b7>>::turboshaft_VisitGraph_0_118_bbbf3(
            &raw mut (*phase).base_GraphVisitor_eef9,
        );
        // Map all captured inputs.
        let mut begin_1 = SmallMap_fb36::base_begin_cb9fb(&raw mut (*this).captured_operations_);
        let end_1 = SmallMap_fb36::base_end_fbda3(&raw mut (*this).captured_operations_);
        while !SmallMap_fb36_iterator::base_op_eq_iterator_ref_const_965ef(&raw const begin_1, end_1) {
            {
                let parts = SmallMap_fb36_iterator::base_op_deref_const_335bd(&raw const begin_1);
                let captured = &raw mut (*parts).second;
                rt::local!(temp, set_OpIndex);
                set_OpIndex::ctor_T(temp, &raw mut (*captured).generated_output);
                let _temp = rt::guard(temp);
                let range_2 = Graph::AllOperationIndices((*this).graph_);
                let mut begin_2 = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const range_2);
                let end_2 = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const range_2);
                while begin_2.op_ne(end_2) {
                    let index = begin_2.op_deref();
                    let origin = *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
                        Graph::operation_origins((*this).graph_),
                        index,
                    );
                    if set_OpIndex::contains_OpIndex_ref(temp, &raw const origin) {
                        set_OpIndex::__Cr_insert_OpIndex_ref_5b300(
                            &raw mut (*captured).generated_output,
                            &raw const index,
                        );
                    }
                    Graph_OpIndexIterator::op_inc(&raw mut begin_2);
                }
            }
            SmallMap_fb36_iterator::base_op_inc_20aad(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn Run_ValueNumberingReducer(this: *mut Self, trace_reductions: bool) {
        rt::local!(phase, Assembler_GraphVisitor_f4d1);
        Assembler_GraphVisitor_f4d1::ctor(
            phase,
            (*this).data_,
            Self::graph(this),
            Graph::GetOrCreateCompanion(Self::graph(this)),
            (*this).zone_,
        );
        let _phase = rt::guard(phase);
        GraphVisitor::<EmitProjectionReducer<ValueNumberingReducer_c194>>::turboshaft_VisitGraph_0_118_47588(
            &raw mut (*phase).base_GraphVisitor_4e79,
        );
        // Map all captured inputs.
        let mut begin_1 = SmallMap_fb36::base_begin_cb9fb(&raw mut (*this).captured_operations_);
        let end_1 = SmallMap_fb36::base_end_fbda3(&raw mut (*this).captured_operations_);
        while !SmallMap_fb36_iterator::base_op_eq_iterator_ref_const_965ef(&raw const begin_1, end_1) {
            {
                let parts = SmallMap_fb36_iterator::base_op_deref_const_335bd(&raw const begin_1);
                let captured = &raw mut (*parts).second;
                rt::local!(temp, set_OpIndex);
                set_OpIndex::ctor_T(temp, &raw mut (*captured).generated_output);
                let _temp = rt::guard(temp);
                let range_2 = Graph::AllOperationIndices((*this).graph_);
                let mut begin_2 = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const range_2);
                let end_2 = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const range_2);
                while begin_2.op_ne(end_2) {
                    let index = begin_2.op_deref();
                    let origin = *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
                        Graph::operation_origins((*this).graph_),
                        index,
                    );
                    if set_OpIndex::contains_OpIndex_ref(temp, &raw const origin) {
                        set_OpIndex::__Cr_insert_OpIndex_ref_5b300(
                            &raw mut (*captured).generated_output,
                            &raw const index,
                        );
                    }
                    Graph_OpIndexIterator::op_inc(&raw mut begin_2);
                }
            }
            SmallMap_fb36_iterator::base_op_inc_20aad(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn Run_WasmLoadEliminationReducer(this: *mut Self, trace_reductions: bool) {
        rt::local!(phase, Assembler_GraphVisitor_d259);
        Assembler_GraphVisitor_d259::ctor(
            phase,
            (*this).data_,
            Self::graph(this),
            Graph::GetOrCreateCompanion(Self::graph(this)),
            (*this).zone_,
        );
        let _phase = rt::guard(phase);
        GraphVisitor::<WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>>::turboshaft_VisitGraph_0_118_616a8(
            &raw mut (*phase).base_GraphVisitor_4c4c,
        );
        // Map all captured inputs.
        let mut begin_1 = SmallMap_fb36::base_begin_cb9fb(&raw mut (*this).captured_operations_);
        let end_1 = SmallMap_fb36::base_end_fbda3(&raw mut (*this).captured_operations_);
        while !SmallMap_fb36_iterator::base_op_eq_iterator_ref_const_965ef(&raw const begin_1, end_1) {
            {
                let parts = SmallMap_fb36_iterator::base_op_deref_const_335bd(&raw const begin_1);
                let captured = &raw mut (*parts).second;
                rt::local!(temp, set_OpIndex);
                set_OpIndex::ctor_T(temp, &raw mut (*captured).generated_output);
                let _temp = rt::guard(temp);
                let range_2 = Graph::AllOperationIndices((*this).graph_);
                let mut begin_2 = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const range_2);
                let end_2 = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const range_2);
                while begin_2.op_ne(end_2) {
                    let index = begin_2.op_deref();
                    let origin = *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
                        Graph::operation_origins((*this).graph_),
                        index,
                    );
                    if set_OpIndex::contains_OpIndex_ref(temp, &raw const origin) {
                        set_OpIndex::__Cr_insert_OpIndex_ref_5b300(
                            &raw mut (*captured).generated_output,
                            &raw const index,
                        );
                    }
                    Graph_OpIndexIterator::op_inc(&raw mut begin_2);
                }
            }
            SmallMap_fb36_iterator::base_op_inc_20aad(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn GetParameterCount(this: *const Self) -> i32 {
        <base_SmallVector_fb147<OpIndex, 4>>::size(&raw const (*this).parameters_) as i32
    }

    #[inline]
    pub unsafe fn BuildFrameState(this: *mut Self) -> OpIndex {
        rt::local!(builder, FrameStateData_Builder);
        FrameStateData_Builder::ctor(builder);
        let _builder = rt::guard(builder);
        // Closure
        FrameStateData_Builder::AddInput(
            builder,
            MachineType::AnyTagged(),
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_SmiConstant_Tagged_Smi_56834(
                &raw mut (*Self::Asm(this)).base_VariableReducer_c677.base.base.base.base,
                Smi::FromInt(0),
            )
            .base,
        );
        // TODO(nicohartmann@): Parameters, Context, Locals, Accumulator if
        // necessary.

        let function_info = Zone::internal_New_T_102_41a51::<FrameStateFunctionInfo>(
            (*this).zone_,
            FrameStateFunctionInfo::new(
                frame_state_type::kUnoptimizedFunction,
                0,
                0,
                0,
                Handle::<SharedFunctionInfo>::new(),
                MaybeHandle::<BytecodeArray>::new_T_39::<BytecodeArray>(Handle::<BytecodeArray>::new()),
                0,
                u32::MAX,
            ),
        );
        let frame_state_info = Zone::internal_New_T_102_41a51::<FrameStateInfo>(
            (*this).zone_,
            FrameStateInfo::new(BytecodeOffset::new(0), OutputFrameStateCombine::Ignore(), function_info),
        ) as *const FrameStateInfo;
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_10b81(&raw mut (*Self::Asm(this)).base_VariableReducer_c677.base.base.base.base, FrameStateData_Builder::Inputs(builder), FrameStateData_Builder::inlined(builder), FrameStateData_Builder::AllocateFrameStateData(builder, frame_state_info, (*this).zone_)).base
    }

    #[inline]
    pub unsafe fn Capture(this: *mut Self, input: OpIndex, key: *const basic_string<i8>) -> OpIndex {
        {
            rt::temp!(t_1, TestInstance_CapturedOperation);
            let v_2 = t_1.p();
            (*v_2).instance = this;
            (*v_2).input = input;
            let t_4: [OpIndex; 1] = [input];
            set_OpIndex::ctor_initializer_list_OpIndex(
                &raw mut (*v_2).generated_output,
                initializer_list::<OpIndex> { __begin_: &raw const t_4 as *const OpIndex, __size_: 1 },
                rt::zeroed!(__Cr_less_755af<OpIndex>),
            );
            let a_3 = t_1.live();
            TestInstance_CapturedOperation::op_assign(
                SmallMap_fb36::base_op_index_string_ref_9cf2a(&raw mut (*this).captured_operations_, key),
                a_3,
            );
        }
        input
    }

    #[inline]
    pub unsafe fn GetCapture(this: *const Self, key: *const basic_string<i8>) -> *const TestInstance_CapturedOperation {
        let it = SmallMap_fb36::find_string_ref_const(&raw const (*this).captured_operations_, key);
        &raw const (*SmallMap_fb36_const_iterator::base_op_arrow_const_f0ce9(&raw const it)).second
    }

    #[inline]
    pub unsafe fn CountOp(this: *mut Self, opcode: Opcode) -> usize {
        let operations = Graph::AllOperations(Self::graph(this));
        count_if_68a1(
            iterator_range::<Graph_OperationIterator<*mut Graph>>::base_begin_const_1eae7(&raw const operations),
            iterator_range::<Graph_OperationIterator<*mut Graph>>::base_end_const_5cd47(&raw const operations),
            TestInstance_CountOp_Lambda { opcode },
        ) as usize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestInstance_CountOp_Lambda {
    pub opcode: Opcode,
}

impl TestInstance_CountOp_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, op: *const Operation) -> bool { (*op).opcode == (*this).opcode }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestInstance_CaptureHelper {
    pub instance: *mut TestInstance,
    pub key: basic_string<i8>,
}

impl rt::Destroy for TestInstance_CaptureHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestInstance_CaptureHelper) { TestInstance_CaptureHelper::dtor(this) }
}

impl TestInstance_CaptureHelper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).key); }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, value: OpIndex) -> OpIndex {
        TestInstance::Capture((*this).instance, value, &raw const (*this).key)
    }
}

impl TestInstance {
    #[inline]
    pub unsafe fn CaptureHelperForMacro(
        ret: *mut TestInstance_CaptureHelper,
        this: *mut Self,
        key: *const basic_string<i8>,
    ) {
        (*ret).instance = this;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*ret).key, key);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        data: *mut PipelineData,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        (*this).data_ = data;
        (*this).assembler_ = make_unique_Assembler_VariableReducer_0(
            data,
            PipelineData::graph((*this).data_),
            PipelineData::graph((*this).data_),
            zone,
        );
        (*this).graph_ = PipelineData::graph((*this).data_);
        (*this).stream_ = unique_ptr_ofstream::new_157();
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        (*this).context_ = context;
        SmallMap_fb36::ctor(&raw mut (*this).captured_operations_);
        <base_SmallVector_fb147<OpIndex, 4>>::ctor::<{ base_kInlineSize_b0ac7 }>(&raw mut (*this).parameters_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTest {
    pub base: TestWithNativeContextAndZone,
    pub zone_stats_: ZoneStats,
    pub info_: unique_ptr_OptimizedCompilationInfo,
    pub pipeline_data_: unique_ptr_PipelineData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTest_vtable {
    pub destroy: unsafe fn(*mut ReducerTest),
    pub delete: unsafe fn(*mut ReducerTest),
    pub SetUp: unsafe fn(*mut ReducerTest),
    pub TearDown: unsafe fn(*mut ReducerTest),
    pub TestBody: unsafe fn(*mut ReducerTest),
    pub Setup: unsafe fn(*mut ReducerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ReducerTest_VTABLE: rt::Const<(rt::VTable<ReducerTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ReducerTest_vtable {
        destroy: ReducerTest::dtor,
        delete: |p0| unsafe {
            ReducerTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: ReducerTest::TearDown,
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ReducerTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::internal_ctor_68185(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) = &raw const ReducerTest_VTABLE.0.0.slots as *const rt::Table;
        ZoneStats::ctor(
            &raw mut (*this).zone_stats_,
            Zone::allocator(TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
        );
        (*this).info_ = unique_ptr_OptimizedCompilationInfo::new_157();
        (*this).pipeline_data_ = unique_ptr_PipelineData::new_157();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const ReducerTest_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_PipelineData::__Cr_dtor_3d289(&raw mut (*this).pipeline_data_);
        unique_ptr_OptimizedCompilationInfo::__Cr_dtor_f3357(&raw mut (*this).info_);
        ZoneStats::dtor(&raw mut (*this).zone_stats_);
        TestWithNativeContextAndZone::internal_dtor_28ead(this as *mut TestWithNativeContextAndZone);
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_25d5c(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const CallRuntimeTest_OptionalArguments_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_400ad(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_faee7(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const ControlFlowTest_LoopPeelingSingleInputPhi_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_969bb(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_b80c6(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const ControlFlowTest_DCEGoto_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_5cc14(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_16078(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const ControlFlowTest_LoopVar_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_5da1a(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_f9992(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const ControlFlowTest_DefaultBlockInlining_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_39fdb(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_30e44(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const ControlFlowTest_BranchElimination_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_05cf9(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_5f092(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_9504f(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_e2a0b(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalUse_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_09fae(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_67dfc(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacingOtherLoad_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_4a5cb(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_2e820(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacingOtherLoad_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_7d690(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_3b6c6(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_ReplacedByOtherLoad_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_26b78(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_9bc8c(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const LateLoadEliminationReducerTest_Int32TruncatedLoad_Foldable_ReplacedByOtherLoad_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_1ed55(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_70943(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const LateLoadEliminationReducerTest_Int32TruncatedLoad_NonFoldable_AdditionalBitcastUse_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_ffac3(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_142cc(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test_TestBody_Lambda_537,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_78493(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_f55ce(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const LateLoadEliminationReducerTest_FindOrderedHashEntry_Invalidates_String_First_Load_Test_TestBody_Lambda_564,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_deec6(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_72bc1(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const ReducerTest_SimplifyAtomicStoreTaggedBaseZeroOffset_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_647b3(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_c17e6(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const ReducerTest_SimplifyAtomicStoreScaledIndexAndOffset_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_0fcd5(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_28e11(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const ReducerTest_SimplifyAtomicStoreUnencodableOffset_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_37c36(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_6d4ac(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_49916(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_ca613(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_bf362(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_9482e(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_c5167(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_83caa(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_71b44(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_23d5e(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const StoreStoreEliminationReducerTest_MergeObjectInitialzationStore_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_fe19d(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_ed029(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const TypeswitchTest_Simple_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_17238(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_644ea(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmSimdTest_PairwiseF32x4AddReduce_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_68068(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_60e98(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_b0da4(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_b9005(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmSimdTest_SingleExtMulI8Dot_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_5ea85(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_1d878(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmSimdTest_AddPairwiseMulI8Dot_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_3386b(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_fd228(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmSimdTest_UpperToLowerF32x4AddReduce_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_51fe5(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_41d65(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_d9f5e(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_bf9d1(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmSimdTest_Simd128ConstantValueNumbering_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_7ad48(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_69048(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_fa2ed(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_c8302(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmSimdTest_Simd128ShuffleValueNumbering_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_14091(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_d6a8d(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_886b8(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_ed65e(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmSimdTest_Simd256ConstantValueNumbering_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_61710(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_9d6f5(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmSimdTest_UpperToLowerI32x4AddReduce_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_66cd9(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_bool_277_2c188(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmLateLoadEliminationReducerTest_WasmTriviallyEliminatedLoad_Test_TestBody_Lambda,
        is_wasm: bool,
    ) {
        Self::Initialize(this, is_wasm);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_10d21(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_bool_277_a905f(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmLateLoadEliminationReducerTest_WasmAtomicsNoElimination_Test_TestBody_Lambda,
        is_wasm: bool,
    ) {
        Self::Initialize(this, is_wasm);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_36ba3(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_bool_277_9aede(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmLateLoadEliminationReducerTest_WasmInterveningNonAtomicStore_Test_TestBody_Lambda,
        is_wasm: bool,
    ) {
        Self::Initialize(this, is_wasm);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_96b15(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_bool_277_5ea0b(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmLateLoadEliminationReducerTest_WasmInterveningAtomicStore_Test_TestBody_Lambda,
        is_wasm: bool,
    ) {
        Self::Initialize(this, is_wasm);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_105de(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_bool_277_c07a5(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmLateLoadEliminationReducerTest_WasmInterveningAtomicLoad_Test_TestBody_Lambda,
        is_wasm: bool,
    ) {
        Self::Initialize(this, is_wasm);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_64a24(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_bool_277_5c6f1(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmSimdTest_OptimizationCaseAsymmetricalI32x4AddReduce_Test_TestBody_Lambda,
        is_wasm: bool,
    ) {
        Self::Initialize(this, is_wasm);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_a72f4(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_bool_277_afa15(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmSimdTest_OptimizationCaseSymmetricalI32x4AddReduce_Test_TestBody_Lambda,
        is_wasm: bool,
    ) {
        Self::Initialize(this, is_wasm);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_9e567(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_bool_277_085d6(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmSimdTest_FailureCaseDuplicateInputsI32x4AddReduce_Test_TestBody_Lambda,
        is_wasm: bool,
    ) {
        Self::Initialize(this, is_wasm);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_beb6b(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_bool_277_07133(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmSimdTest_FailureCaseDuplicateInputs2I32x4AddReduce_Test_TestBody_Lambda,
        is_wasm: bool,
    ) {
        Self::Initialize(this, is_wasm);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_ce574(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_bool_277_abbf8(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmSimdTest_FailureCaseMixedInputsI32x4AddReduce_Test_TestBody_Lambda,
        is_wasm: bool,
    ) {
        Self::Initialize(this, is_wasm);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_06dcb(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__d607c(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const ControlFlowTest_SelectLoweringMergeFolding_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_46ba8(
            ret,
            (*this).pipeline_data_.get(),
            parameter_reps,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__79603(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const ControlFlowTest_SelectLoweringReturnMergeFolding_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_5ee1c(
            ret,
            (*this).pipeline_data_.get(),
            parameter_reps,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__fda71(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const DuplicationOptimizationReducerTest_KeepComparisonInBranchBlock_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_a82de(
            ret,
            (*this).pipeline_data_.get(),
            parameter_reps,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__4633f(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const DuplicationOptimizationReducerTest_KeepComparisonNotInPredecessor_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_90b2e(
            ret,
            (*this).pipeline_data_.get(),
            parameter_reps,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__a050f(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const DuplicationOptimizationReducerTest_SinkComparisonWithSharedInput_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_26673(
            ret,
            (*this).pipeline_data_.get(),
            parameter_reps,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__9fa95(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const DuplicationOptimizationReducerTest_KeepComparisonOutOfLoopHeader_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_30061(
            ret,
            (*this).pipeline_data_.get(),
            parameter_reps,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__07ffb(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const DuplicationOptimizationReducerTest_KeepComparisonWithEarlierUse_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_09666(
            ret,
            (*this).pipeline_data_.get(),
            parameter_reps,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__6cf17(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const DuplicationOptimizationReducerTest_SinkComparisonIntoBranchBlock_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_4ef04(
            ret,
            (*this).pipeline_data_.get(),
            parameter_reps,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__d1e19(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const DuplicationOptimizationReducerTest_SinkComparisonIntoSelectBlock_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_b8845(
            ret,
            (*this).pipeline_data_.get(),
            parameter_reps,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__06862(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const LateLoadEliminationReducerTest_IndexedStore_Invalidates_Offset_On_Other_Object_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_d1f43(
            ret,
            (*this).pipeline_data_.get(),
            parameter_reps,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn CreateFromGraph<const N: usize>(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const LateLoadEliminationReducerTest_CreateSimpleStoreLoadTest_Lambda<WordWithBits<N>>,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::CreateFromGraph::<N>(
            ret,
            (*this).pipeline_data_.get(),
            parameter_reps,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__4b4ed(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const MachineOptimizationReducerTest_ReduceToWord32RorWithXorTreeMoreThan8Operands_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_98354(
            ret,
            (*this).pipeline_data_.get(),
            parameter_reps,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__05589(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const MachineOptimizationReducerTest_ReduceToWord32RorWithXorChain_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_3636b(
            ret,
            (*this).pipeline_data_.get(),
            parameter_reps,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__a8742(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const MachineOptimizationReducerTest_ReduceToWord32RorWithOrTreeMoreThan8Operands_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_06609(
            ret,
            (*this).pipeline_data_.get(),
            parameter_reps,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__c13f5(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const MachineOptimizationReducerTest_DropRedundantShiftAmountMask_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_afe71(
            ret,
            (*this).pipeline_data_.get(),
            parameter_reps,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__bef2e(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const MachineOptimizationReducerTest_KeepNarrowingShiftAmountMask_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_41e64(
            ret,
            (*this).pipeline_data_.get(),
            parameter_reps,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__7986e(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const MachineOptimizationReducerTest_MakeTupleOpExcludedFromUseCountAndUseMap_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_166e9(
            ret,
            (*this).pipeline_data_.get(),
            parameter_reps,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__efe58(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const MachineOptimizationReducerTest_ReduceNestedWord64Add128ToWord64Add3_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_2d986(
            ret,
            (*this).pipeline_data_.get(),
            parameter_reps,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__d777d(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test_TestBody_Lambda_443,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_d272b(
            ret,
            (*this).pipeline_data_.get(),
            parameter_reps,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__d7c7d(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const MachineOptimizationReducerTest_SelfComparisonLessThanOrEqual_Test_TestBody_Lambda_474,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_5aacc(
            ret,
            (*this).pipeline_data_.get(),
            parameter_reps,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__5df87(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const MachineOptimizationReducerTest_SelfComparisonLessThan_Test_TestBody_Lambda_507,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_e0fec(
            ret,
            (*this).pipeline_data_.get(),
            parameter_reps,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__3d02b(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const MachineOptimizationReducerTest_SelfComparisonLessThan_Test_TestBody_Lambda_537,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_b486b(
            ret,
            (*this).pipeline_data_.get(),
            parameter_reps,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__e1479(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test_TestBody_Lambda_570,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_a0968(
            ret,
            (*this).pipeline_data_.get(),
            parameter_reps,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__a4705(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const MachineOptimizationReducerTest_Float64ToInt64ToFloat64Reversibility_Test_TestBody_Lambda_588,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_fd970(
            ret,
            (*this).pipeline_data_.get(),
            parameter_reps,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__f685b(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const MachineOptimizationReducerTest_ReduceToWord32RorWithOrChain_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_0ea75(
            ret,
            (*this).pipeline_data_.get(),
            parameter_reps,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__1e7b8(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const MachineOptimizationReducerTest_ReduceToWord32RorWithXorTree_Test_TestBody_Lambda,
    ) {
        Self::Initialize(this, false);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_43a06(
            ret,
            (*this).pipeline_data_.get(),
            parameter_reps,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_Vector_const_RegisterRepresentation_Lambda_ref__289c3(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: base_Vector_d161b<RegisterRepresentation>,
        builder: *const WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStore_Test_TestBody_Lambda,
        module: *const WasmModule,
        sig: *const Signature<ValueType>,
    ) {
        Self::Initialize(this, true);
        PipelineData::SetIsWasmFunction((*this).pipeline_data_.op_arrow(), module, sig);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_Vector_const_RegisterRepresent_cdd56(
            ret,
            (*this).pipeline_data_.get(),
            parameter_reps,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_WasmModule_ptr_FunctionSig_ptr_3_a4611(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmLoadEliminationReducerTest_WasmStructGetOnFreshNonSharedStructAfterAtomicStructSet_Test_TestBody_Lambda,
        module: *const WasmModule,
        sig: *const Signature<ValueType>,
    ) {
        Self::Initialize(this, true);
        PipelineData::SetIsWasmFunction((*this).pipeline_data_.op_arrow(), module, sig);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_d0cb1(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_WasmModule_ptr_FunctionSig_ptr_3_e4b91(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructEscapedViaAssertNotNull_Test_TestBody_Lambda,
        module: *const WasmModule,
        sig: *const Signature<ValueType>,
    ) {
        Self::Initialize(this, true);
        PipelineData::SetIsWasmFunction((*this).pipeline_data_.op_arrow(), module, sig);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_d8ab5(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_WasmModule_ptr_FunctionSig_ptr_3_0901f(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructWithTypeCastAndAnnotation_Test_TestBody_Lambda,
        module: *const WasmModule,
        sig: *const Signature<ValueType>,
    ) {
        Self::Initialize(this, true);
        PipelineData::SetIsWasmFunction((*this).pipeline_data_.op_arrow(), module, sig);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_bf77c(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_WasmModule_ptr_FunctionSig_ptr_3_4e005(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmLoadEliminationReducerTest_WasmTriviallyEliminatedStructGet_Test_TestBody_Lambda,
        module: *const WasmModule,
        sig: *const Signature<ValueType>,
    ) {
        Self::Initialize(this, true);
        PipelineData::SetIsWasmFunction((*this).pipeline_data_.op_arrow(), module, sig);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_fa5e4(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_WasmModule_ptr_FunctionSig_ptr_3_3fc82(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmLoadEliminationReducerTest_WasmAtomicStructGetNoElimination_Test_TestBody_Lambda,
        module: *const WasmModule,
        sig: *const Signature<ValueType>,
    ) {
        Self::Initialize(this, true);
        PipelineData::SetIsWasmFunction((*this).pipeline_data_.op_arrow(), module, sig);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_864c8(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_WasmModule_ptr_FunctionSig_ptr_3_45c02(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmLoadEliminationReducerTest_WasmStructGetInterveningAtomicStructSet_Test_TestBody_Lambda,
        module: *const WasmModule,
        sig: *const Signature<ValueType>,
    ) {
        Self::Initialize(this, true);
        PipelineData::SetIsWasmFunction((*this).pipeline_data_.op_arrow(), module, sig);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_fdfe3(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_WasmModule_ptr_FunctionSig_ptr_3_ad68d(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmLoadEliminationReducerTest_WasmStructGetOnNonSharedStructInterveningAtomicStructSet_Test_TestBody_Lambda,
        module: *const WasmModule,
        sig: *const Signature<ValueType>,
    ) {
        Self::Initialize(this, true);
        PipelineData::SetIsWasmFunction((*this).pipeline_data_.op_arrow(), module, sig);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_6eb6b(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_WasmModule_ptr_FunctionSig_ptr_3_16aea(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmLoadEliminationReducerTest_WasmStructGetInterveningStructSetOnFreshStruct_Test_TestBody_Lambda,
        module: *const WasmModule,
        sig: *const Signature<ValueType>,
    ) {
        Self::Initialize(this, true);
        PipelineData::SetIsWasmFunction((*this).pipeline_data_.op_arrow(), module, sig);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_e57c5(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_WasmModule_ptr_FunctionSig_ptr_3_b286a(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const WasmLoadEliminationReducerTest_WasmStructGetOnFreshStructAfterSupertypeStructSet_Test_TestBody_Lambda,
        module: *const WasmModule,
        sig: *const Signature<ValueType>,
    ) {
        Self::Initialize(this, true);
        PipelineData::SetIsWasmFunction((*this).pipeline_data_.op_arrow(), module, sig);
        let context = Handle::<Context>::new_T_172::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::native_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
        ));
        TestInstance::turboshaft_CreateFromGraph_Lambda_PipelineData_ptr_i32_Lambda_ref_Isolate_ptr_Zon_bc856(
            ret,
            (*this).pipeline_data_.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn Initialize(this: *mut Self, is_wasm: bool) {
        let test_info = UnitTest::current_test_info(UnitTest::GetInstance());
        rt::local!(file_name, stringstream);
        stringstream::ctor(file_name);
        let _file_name = rt::guard(file_name);
        let code_kind: CodeKind = if is_wasm { code_kind::WASM_FUNCTION } else { code_kind::FOR_TESTING_JS };
        let pipeline_kind: TurboshaftPipelineKind =
            if is_wasm { turboshaft_pipeline_kind::kWasm } else { turboshaft_pipeline_kind::kJS };
        let p_1 = rt::operator_new(size_of::<OptimizedCompilationInfo>()) as *mut OptimizedCompilationInfo;
        OptimizedCompilationInfo::ctor(
            p_1,
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(TestInfo::name(test_info)),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            code_kind,
            builtin::NoBuiltinId,
        );
        unique_ptr_OptimizedCompilationInfo::reset_OptimizedCompilationInfo_ptr(&raw mut (*this).info_, p_1);
        let mut options =
            AssemblerOptions::Default_(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>
            ));
        options.is_wasm = is_wasm;
        let p_2 = rt::operator_new(size_of::<PipelineData>()) as *mut PipelineData;
        PipelineData::ctor(
            p_2,
            &raw mut (*this).zone_stats_,
            pipeline_kind,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            (*this).info_.get(),
            &raw const options,
            kNoSourcePosition,
        );
        unique_ptr_PipelineData::reset_PipelineData_ptr(&raw mut (*this).pipeline_data_, p_2);
        PipelineData::InitializeGraphComponent(
            (*this).pipeline_data_.op_arrow(),
            std::ptr::null_mut::<SourcePositionTable>(),
            graph_origin::kPureTurboshaft,
        );
    }

    #[inline]
    pub unsafe fn TearDown(this: *mut Self) {
        unique_ptr_PipelineData::reset_PipelineData_ptr(
            &raw mut (*this).pipeline_data_,
            std::ptr::null_mut::<PipelineData>(),
        );
        unique_ptr_OptimizedCompilationInfo::reset_OptimizedCompilationInfo_ptr(
            &raw mut (*this).info_,
            std::ptr::null_mut::<OptimizedCompilationInfo>(),
        );
    }
}

// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/reducer-test.h

use crate::src::base::vector::Vector;
use crate::src::codegen::signature::FunctionSig;
use crate::src::compiler::turboshaft::assembler::{AssemblerData, AssemblerOpInterfaceVariableReducer};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{Handle_2, indirect_handle};
use crate::src::objects::contexts::Context;
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::compiler::turboshaft::call_runtime_unittest::CallRuntimeTestOptionalArgumentsTestTestBodyClosure;
use crate::test_::unittests::compiler::turboshaft::control_flow_unittest::{
    ControlFlowTestBranchEliminationTestTestBodyClosure, ControlFlowTestDCEGotoTestTestBodyClosure,
    ControlFlowTestDefaultBlockInliningTestTestBodyClosure,
    ControlFlowTestLoopPeelingSingleInputPhiTestTestBodyClosure, ControlFlowTestLoopVarTestTestBodyClosure,
};
use crate::test_::unittests::compiler::turboshaft::duplication_optimization_reducer_unittest::{
    DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTestTestBodyClosure,
    DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTestTestBodyClosure,
    DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTestTestBodyClosure,
    DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTestTestBodyClosure,
    DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTestTestBodyClosure,
    DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTestTestBodyClosure,
    DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTestTestBodyClosure,
};
use crate::test_::unittests::compiler::turboshaft::late_load_elimination_reducer_unittest::{
    LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure,
    LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure_2,
    LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTestTestBodyClosure,
    LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTestTestBodyClosure,
    LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTestTestBodyClosure,
    LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTestTestBodyClosure,
    LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTestTestBodyClosure,
    LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTestTestBodyClosure,
    LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTestTestBodyClosure,
    LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTestTestBodyClosure,
    WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTestTestBodyClosure,
    WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTestTestBodyClosure,
    WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTestTestBodyClosure,
    WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTestTestBodyClosure,
    WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTestTestBodyClosure,
    WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTestTestBodyClosure,
    WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTestTestBodyClosure,
    WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTestTestBodyClosure,
    WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTestTestBodyClosure,
    WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTestTestBodyClosure,
    WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTestTestBodyClosure,
    WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTestTestBodyClosure,
    WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTestTestBodyClosure,
    WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTestTestBodyClosure,
    WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTestTestBodyClosure,
};
use crate::test_::unittests::compiler::turboshaft::load_store_address_hoisting_unittest::{
    ReducerTestDontShareTaggedBitcastsWithLoopTestTestBodyClosure,
    ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTestTestBodyClosure,
    ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTestTestBodyClosure,
    ReducerTestSimplifyAtomicStoreUnencodableOffsetTestTestBodyClosure,
};
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{
    LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosure,
    LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosure,
    LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosure,
    LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosure,
};
use crate::test_::unittests::compiler::turboshaft::machine_optimization_reducer_unittest::{
    MachineOptimizationReducerTestBitFieldOfSmiTestTestBodyClosure,
    MachineOptimizationReducerTestDropRedundantShiftAmountMaskTestTestBodyClosure,
    MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestTestBodyClosure,
    MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestTestBodyClosure_2,
    MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTestTestBodyClosure,
    MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTestTestBodyClosure,
    MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3TestTestBodyClosure,
    MachineOptimizationReducerTestReduceToWord32RorWithOrChainTestTestBodyClosure,
    MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTestTestBodyClosure,
    MachineOptimizationReducerTestReduceToWord32RorWithXorChainTestTestBodyClosure,
    MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTestTestBodyClosure,
    MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTestTestBodyClosure,
    MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestTestBodyClosure,
    MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestTestBodyClosure_2,
    MachineOptimizationReducerTestSelfComparisonLessThanTestTestBodyClosure,
    MachineOptimizationReducerTestSelfComparisonLessThanTestTestBodyClosure_2,
};
use crate::test_::unittests::compiler::turboshaft::reducer_test::{ReducerTest, TestInstance};
use crate::test_::unittests::compiler::turboshaft::store_store_elimination_reducer_unittest::StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTestTestBodyClosure;
use crate::test_::unittests::compiler::turboshaft::typeswitch_unittest::TypeswitchTestSimpleTestTestBodyClosure;
use crate::test_::unittests::compiler::turboshaft::wasm_simd_unittest::{
    WasmSimdTestAddPairwiseMulI8DotTestTestBodyClosure, WasmSimdTestAlmostPairwiseF32x4AddReduceTestTestBodyClosure,
    WasmSimdTestAlmostUpperToLowerI16x8AddReduceTestTestBodyClosure,
    WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTestTestBodyClosure,
    WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTestTestBodyClosure,
    WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTestTestBodyClosure,
    WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTestTestBodyClosure,
    WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTestTestBodyClosure,
    WasmSimdTestPairwiseF32x4AddReduceTestTestBodyClosure,
    WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTestTestBodyClosure,
    WasmSimdTestSimd128ConstantValueNumberingTestTestBodyClosure,
    WasmSimdTestSimd128ShuffleValueNumberingTestTestBodyClosure,
    WasmSimdTestSimd256ConstantValueNumberingTestTestBodyClosure,
    WasmSimdTestSimd256Extract128LaneConstantFoldingTestTestBodyClosure,
    WasmSimdTestSingleExtMulI8DotTestTestBodyClosure, WasmSimdTestUpperToLowerF32x4AddReduceTestTestBodyClosure,
    WasmSimdTestUpperToLowerI32x4AddReduceTestTestBodyClosure,
};
use crate::test_::unittests::test_utils::TestWithNativeContext;
use rt::{Place as _, Ptr, Text as _};

impl TestInstance {
    #[inline]
    pub unsafe fn create_from_graph_2(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<CallRuntimeTestOptionalArgumentsTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_3(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<ControlFlowTestLoopPeelingSingleInputPhiTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_4(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<ControlFlowTestDCEGotoTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_5(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<ControlFlowTestLoopVarTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_6(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<ControlFlowTestDefaultBlockInliningTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_7(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<ControlFlowTestBranchEliminationTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_8(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<
            WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTestTestBodyClosure,
        >,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_9(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<
            WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTestTestBodyClosure,
        >,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_10(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<
            WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTestTestBodyClosure,
        >,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_11(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_12(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_13(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_14(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_15(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_16(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_17(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<
            LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTestTestBodyClosure,
        >,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_18(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_19(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure_2>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_20(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_21(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_22(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_23(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_24(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_25(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_26(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_27(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_28(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<
            WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTestTestBodyClosure,
        >,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_29(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_30(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<
            WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTestTestBodyClosure,
        >,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_31(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_32(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_33(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<ReducerTestSimplifyAtomicStoreUnencodableOffsetTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_34(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<ReducerTestDontShareTaggedBitcastsWithLoopTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_35(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_36(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_37(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_38(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_39(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_40(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<TypeswitchTestSimpleTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_41(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<WasmSimdTestPairwiseF32x4AddReduceTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_42(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<WasmSimdTestAlmostPairwiseF32x4AddReduceTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_43(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<WasmSimdTestSingleExtMulI8DotTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_44(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<WasmSimdTestAddPairwiseMulI8DotTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_45(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<WasmSimdTestUpperToLowerF32x4AddReduceTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_46(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<WasmSimdTestSimd256Extract128LaneConstantFoldingTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_47(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_48(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_49(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_50(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_51(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_52(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<WasmSimdTestSimd128ConstantValueNumberingTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_53(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_54(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<WasmSimdTestSimd128ShuffleValueNumberingTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_55(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<WasmSimdTestAlmostUpperToLowerI16x8AddReduceTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_56(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<WasmSimdTestSimd256ConstantValueNumberingTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_57(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<WasmSimdTestUpperToLowerI32x4AddReduceTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_count {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i, RegisterRepresentation::tagged(), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_test_body_closure(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: Ptr<DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_reps.size() {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i as i32, *parameter_reps.index(i), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_test_body_closure_2(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: Ptr<DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_reps.size() {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i as i32, *parameter_reps.index(i), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_test_body_closure_3(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: Ptr<DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_reps.size() {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i as i32, *parameter_reps.index(i), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_test_body_closure_4(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: Ptr<DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_reps.size() {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i as i32, *parameter_reps.index(i), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_test_body_closure_5(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: Ptr<DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_reps.size() {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i as i32, *parameter_reps.index(i), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_test_body_closure_6(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: Ptr<DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_reps.size() {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i as i32, *parameter_reps.index(i), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_test_body_closure_7(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: Ptr<DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_reps.size() {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i as i32, *parameter_reps.index(i), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_test_body_closure_8(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: Ptr<WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_reps.size() {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i as i32, *parameter_reps.index(i), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_test_body_closure_9(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: Ptr<LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_reps.size() {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i as i32, *parameter_reps.index(i), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_test_body_closure_10(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: Ptr<MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_reps.size() {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i as i32, *parameter_reps.index(i), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_test_body_closure_11(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: Ptr<MachineOptimizationReducerTestReduceToWord32RorWithXorChainTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_reps.size() {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i as i32, *parameter_reps.index(i), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_test_body_closure_12(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: Ptr<MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_reps.size() {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i as i32, *parameter_reps.index(i), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_test_body_closure_13(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: Ptr<MachineOptimizationReducerTestDropRedundantShiftAmountMaskTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_reps.size() {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i as i32, *parameter_reps.index(i), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_test_body_closure_14(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: Ptr<MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_reps.size() {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i as i32, *parameter_reps.index(i), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_test_body_closure_15(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: Ptr<MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_reps.size() {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i as i32, *parameter_reps.index(i), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_test_body_closure_16(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: Ptr<MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3TestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_reps.size() {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i as i32, *parameter_reps.index(i), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_test_body_closure_17(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: Ptr<MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_reps.size() {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i as i32, *parameter_reps.index(i), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_test_body_closure_18(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: Ptr<MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestTestBodyClosure_2>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_reps.size() {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i as i32, *parameter_reps.index(i), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_test_body_closure_19(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: Ptr<MachineOptimizationReducerTestSelfComparisonLessThanTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_reps.size() {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i as i32, *parameter_reps.index(i), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_test_body_closure_20(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: Ptr<MachineOptimizationReducerTestSelfComparisonLessThanTestTestBodyClosure_2>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_reps.size() {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i as i32, *parameter_reps.index(i), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_test_body_closure_21(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: Ptr<MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_reps.size() {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i as i32, *parameter_reps.index(i), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_test_body_closure_22(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: Ptr<MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestTestBodyClosure_2>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_reps.size() {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i as i32, *parameter_reps.index(i), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_test_body_closure_23(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: Ptr<MachineOptimizationReducerTestReduceToWord32RorWithOrChainTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_reps.size() {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i as i32, *parameter_reps.index(i), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_test_body_closure_24(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: Ptr<MachineOptimizationReducerTestBitFieldOfSmiTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_reps.size() {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i as i32, *parameter_reps.index(i), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_test_body_closure_25(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: Ptr<MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTestTestBodyClosure>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        ret.construct(data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = ret.asm().new_block();
        ret.asm().bind(start_block);
        for i in 0..parameter_reps.size() {
            ret.parameters.push_back(
                rt::base_after!(ret.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .parameter_register_representation(i as i32, *parameter_reps.index(i), Ptr::null()),
            );
        }
        builder.call(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }
}

impl ReducerTest {
    #[inline]
    pub unsafe fn create_from_graph_register_representation_test_body_closure(
        &self,
        ret: Ptr<TestInstance>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: Ptr<WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTestTestBodyClosure>,
        module: Ptr<WasmModule>,
        sig: Ptr<FunctionSig>,
    ) {
        self.initialize(true);
        self.pipeline_data.set_is_wasm_function(module, sig);
        let context = Handle_2::<Context>::from_handle(indirect_handle(TestWithNativeContext::native_context(self)));
        TestInstance::create_from_graph_register_representation_test_body_closure_8(
            ret,
            self.pipeline_data.get(),
            parameter_reps,
            builder,
            TestWithNativeContext::isolate(self),
            self.zone(),
            context,
        );
    }
}

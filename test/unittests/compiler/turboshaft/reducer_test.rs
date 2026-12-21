// Copyright 2024 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/reducer-test.cc, test/unittests/compiler/turboshaft/reducer-test.h

use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, UnitTest};
#[cfg(feature = "unittests")]
use crate::lib::set::SetOpIndexAllocator;
#[cfg(feature = "unittests")]
use crate::lib::tree::TreeNodeCapturedOperation;
#[cfg(feature = "unittests")]
use crate::src::base::small_map::SmallMapCapturedOperation;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceVariableReducer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::call_runtime_unittest::CallRuntimeTestOptionalArgumentsTestTestBodyClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::control_flow_unittest::{
    ControlFlowTestBranchEliminationTestTestBodyClosure, ControlFlowTestDCEGotoTestTestBodyClosure,
    ControlFlowTestDefaultBlockInliningTestTestBodyClosure,
    ControlFlowTestLoopPeelingSingleInputPhiTestTestBodyClosure, ControlFlowTestLoopVarTestTestBodyClosure,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::duplication_optimization_reducer_unittest::{
    DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTestTestBodyClosure,
    DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTestTestBodyClosure,
    DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTestTestBodyClosure,
    DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTestTestBodyClosure,
    DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTestTestBodyClosure,
    DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTestTestBodyClosure,
    DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTestTestBodyClosure,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::late_load_elimination_reducer_unittest::CreateSimpleStoreLoadTestClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::load_store_address_hoisting_unittest::{
    ReducerTestDontShareTaggedBitcastsWithLoopTestTestBodyClosure,
    ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure,
    ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTestTestBodyClosure,
    ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTestTestBodyClosure,
    ReducerTestSimplifyAtomicStoreUnencodableOffsetTestTestBodyClosure,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{
    LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosure,
    LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosure,
    LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosure,
    LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosure,
};
#[cfg(feature = "unittests")]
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
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::store_store_elimination_reducer_unittest::StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTestTestBodyClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::typeswitch_unittest::TypeswitchTestSimpleTestTestBodyClosure;
#[cfg(feature = "unittests")]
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
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::memory::make_unique_assembler;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerVariableReducer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::test_utils::{TestWithNativeContext, TestWithNativeContextAndZone};
#[cfg(not(feature = "libv8.so"))]
use crate::builtin_definitions::builtin;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::algorithm::count_if;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::fstream::ofstream;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::less;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::initializer_list::initializer_list;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{default_delete, unique_ptr};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::sstream::stringstream;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::string;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tree::{__tree_iterator, ne_tree_const_iterator};
#[cfg(not(feature = "libv8.so"))]
use crate::opaque::__value_type;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::flags::Flags;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::small_vector::{New, SmallVector};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::vector::Vector;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::assembler::AssemblerOptions;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::machine_type::MachineType;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::signature::FunctionSig;
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::globals::NO_SOURCE_POSITION;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::frame_states::{FrameStateFunctionInfo, FrameStateInfo, FrameStateType, OutputFrameStateCombine};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::operator::OperatorProperty;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::pipeline::Pipeline;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::assembler::AssemblerData;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::deopt_data::FrameStateDataBuilder;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::graph::GraphOrigin;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::index::{Any, OpIndex, V, WordWithBits};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::operations::{Opcode, Operation};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::phase::TurboshaftPipelineKind;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::zone_stats::ZoneStats;
#[cfg(not(feature = "libv8.so"))]
use crate::src::execution::isolate::Isolate;
#[cfg(not(feature = "libv8.so"))]
use crate::src::handles::handles::{Handle_2, indirect_handle};
#[cfg(not(feature = "libv8.so"))]
use crate::src::handles::maybe_handles::MaybeHandle;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::factory::Factory;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::bytecode_array::BytecodeArray;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::code::Code;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::code_kind::CodeKind;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::contexts::Context;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::smi::Smi;
#[cfg(not(feature = "libv8.so"))]
use crate::src::utils::utils::BytecodeOffset;
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_module::WasmModule;
#[cfg(not(feature = "libv8.so"))]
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
    WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTestTestBodyClosure,
    WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTestTestBodyClosure,
    WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTestTestBodyClosure,
    WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTestTestBodyClosure,
    WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTestTestBodyClosure,
    WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTestTestBodyClosure,
    WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTestTestBodyClosure,
    WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTestTestBodyClosure,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSetupShouldBeSpelledSetUp;
#[cfg(not(feature = "libv8.so"))]
use std::ptr;

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestInstance {
    pub data: Ptr<PipelineData>,
    pub assembler: unique_ptr<AssemblerVariableReducer, default_delete<AssemblerVariableReducer>>,
    pub graph: Ptr<Graph>,
    pub stream: unique_ptr<ofstream, default_delete<ofstream>>,
    pub isolate: Ptr<Isolate>,
    pub zone: Ptr<Zone>,
    pub context: Handle_2<Context>,
    pub captured_operations: SmallMapCapturedOperation,
    pub parameters: SmallVector<OpIndex, 4>,
}

#[cfg(feature = "unittests")]
impl TestInstance {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.parameters.destroy();
        self.captured_operations.destroy();
        self.stream.destroy::<(), (), (), ()>();
        self.assembler.destroy::<(), (), (), ()>();
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CapturedOperation {
    pub instance: Ptr<TestInstance>,
    pub input: OpIndex,
    pub generated_output: SetOpIndexAllocator,
}

#[cfg(feature = "unittests")]
impl CapturedOperation {
    #[inline]
    pub unsafe fn is_empty(&self) -> bool { self.generated_output.empty() }

    #[inline]
    pub unsafe fn is(&self, index: OpIndex) -> bool {
        self.generated_output.size() == 1 && self.generated_output.contains(index.p())
    }

    #[inline]
    pub unsafe fn get_first<Op: Copy, const N: u8>(&self) -> Ptr<Op> {
        let begin = self.generated_output.begin_2();
        let end = self.generated_output.end_2();
        while ne_tree_const_iterator(begin, end) {
            let o = *begin.deref();
            let result = self.instance.graph().get_mut(o).try_cast_mut::<Op, N>();
            if !result.is_null() {
                return result;
            }
            begin.inc();
        }
        Ptr::null()
    }

    #[inline]
    // DCHECK_EQ(generated_output.size(), 1);
    pub unsafe fn get_as<Op: Copy, const N: u8>(&self) -> Ptr<Op> { self.get_first::<Op, N>() }

    #[inline]
    // DCHECK_EQ(generated_output.size(), 1);
    pub unsafe fn get(&self) -> Ptr<Operation> {
        self.instance.graph().get_mut(*self.generated_output.begin_2().deref())
    }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for CapturedOperation {
    #[inline(always)]
    unsafe fn destroy(this: *mut CapturedOperation) { CapturedOperation::destroy(&*this) }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaptureHelper {
    pub instance: Ptr<TestInstance>,
    pub key: string,
}

#[cfg(feature = "unittests")]
impl CaptureHelper {
    #[inline]
    pub unsafe fn assign(&self, value: OpIndex) -> OpIndex { self.instance.capture(value, self.key.p()) }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for CaptureHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut CaptureHelper) { CaptureHelper::destroy(&*this) }
}

#[cfg(feature = "unittests")]
impl CapturedOperation {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().input = OpIndex::new();
        self.generated_output.construct();
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().instance = other.instance;
        self.m().input = other.input;
        self.generated_output.construct_move(other.generated_output.p());
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().instance = other.instance;
        self.m().input = other.input;
        self.generated_output.assign_move(other.generated_output.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.generated_output.destroy_2(); }
}

#[cfg(feature = "unittests")]
impl TestInstance {
    #[inline]
    pub unsafe fn create_from_graph<T: Copy>(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure<T>>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) where
        ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure<T>: Call,
    {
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
        <ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure<T> as Call>::call(&builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: impl Fn(Ptr<Self>) + Copy,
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
        builder(ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        ret.clear_assembler();
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_create_simple_store_load_test_closure<const N: usize>(
        ret: Ptr<Self>,
        data: Ptr<PipelineData>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: Ptr<CreateSimpleStoreLoadTestClosure<WordWithBits<N>>>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) where
        V<Any>: New<V<WordWithBits<N>>, WordWithBits<N>>,
    {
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
    pub unsafe fn run<T: Copy, U: Copy>(&self)
    where
        T: rt::Destroy + Construct,
        GraphVisitor<U>: VisitGraph,
    {
        rt::object!(
            T,
            phase =
                <T as Construct>::construct(self.data, self.graph(), self.graph().get_or_create_companion(), self.zone)
        );
        <GraphVisitor<U> as VisitGraph>::visit_graph(&rt::base_after!(phase, AssemblerData, GraphVisitor<U>));
        // Map all captured inputs.
        let begin = self.captured_operations.begin();
        let end = self.captured_operations.end();
        while !begin.eq::<__tree_iterator<__value_type<string, CapturedOperation>, Ptr<TreeNodeCapturedOperation>>>(end)
        {
            {
                let parts = begin.deref();
                let captured = parts.second.p();
                rt::object!(temp = SetOpIndexAllocator::construct_move(captured.generated_output.p()));
                let range = self.graph.all_operation_indices();
                let begin_2 = range.begin();
                let end_2 = range.end();
                while begin_2.ne(end_2) {
                    let index = begin_2.deref();
                    let origin = *self.graph.operation_origins().index_mut(index);
                    if temp.contains(origin.p()) {
                        captured.generated_output.insert_copy_4(index.p());
                    }
                    begin_2.inc();
                }
            }
            begin.inc();
        }
    }

    #[inline]
    // DCHECK_LE(0, index);
    // DCHECK_LT(index, parameters.size());
    // DCHECK(v_traits<T>::allows_representation(graph->Get(parameters[index]).Cast<ParameterOp>().rep));
    pub unsafe fn get_parameter<T: Copy>(&self, index: i32) -> V<T> {
        V::from_op_index(*self.parameters.index_mut(index as usize))
    }

    #[inline]
    pub unsafe fn capture_v<T: Copy>(&self, input: V<T>, key: Ptr<string>) -> V<T> {
        V::cast_op_index(self.capture(input.base, key))
    }

    #[inline]
    pub unsafe fn get_captured_as<Op: Copy, const N: u8>(&self, key: Ptr<string>) -> Ptr<Op> {
        self.get_capture(key).get_as::<Op, N>()
    }

    #[inline]
    // DCHECK(assembler);
    pub unsafe fn asm(&self) -> Ptr<AssemblerVariableReducer> { self.assembler.deref() }

    #[inline]
    pub unsafe fn graph(&self) -> Ptr<Graph> { self.graph }

    #[inline]
    pub unsafe fn factory(&self) -> Ptr<Factory> { self.isolate.factory() }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }

    #[inline]
    pub unsafe fn context(&self) -> V<Context> {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .heap_constant_no_hole(self.context)
    }

    #[inline]
    pub unsafe fn call(&self) -> Ptr<AssemblerVariableReducer> { self.asm() }

    #[inline]
    pub unsafe fn clear_assembler(&self) { self.assembler.reset::<(), (), (), ()>(Ptr::null()); }

    #[inline]
    pub unsafe fn get_parameter_count(&self) -> i32 { self.parameters.size() as i32 }

    #[inline]
    pub unsafe fn build_frame_state(&self) -> OpIndex {
        rt::object!(builder = FrameStateDataBuilder::construct());
        // Closure
        builder.add_input(
            MachineType::AnyTagged(),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .smi_constant(Smi::from_int(0))
                .base,
        );
        // TODO(nicohartmann@): Parameters, Context, Locals, Accumulator if
        // necessary.

        let function_info = self.zone.make(FrameStateFunctionInfo::new(
            FrameStateType::UnoptimizedFunction,
            0,
            0,
            0,
            Handle_2::new(),
            MaybeHandle::from_handle(Handle_2::<BytecodeArray>::new()),
            0,
            u32::MAX,
        ));
        let frame_state_info = self.zone.make(FrameStateInfo::new(
            BytecodeOffset::new(0),
            OutputFrameStateCombine::ignore(),
            function_info,
        ));
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .frame_state(
                builder.inputs(),
                builder.inlined(),
                builder.allocate_frame_state_data(frame_state_info, self.zone),
            )
            .base
    }

    #[inline]
    pub unsafe fn capture(&self, input: OpIndex, key: Ptr<string>) -> OpIndex {
        {
            let mut t = rt::room!([OpIndex; 1]);
            rt::temp!(t_2, CapturedOperation);
            let v = t_2.p();
            v.m().instance = self.p();
            v.m().input = input;
            v.generated_output.construct_with_il(
                initializer_list::<OpIndex>::of({
                    t = [input];
                    t.p().raw()
                }),
                rt::zeroed!(less<OpIndex>),
            );
            let a = t_2.live();
            self.captured_operations.index(key).assign_move(a);
        }
        input
    }

    #[inline]
    pub unsafe fn get_capture(&self, key: Ptr<string>) -> Ptr<CapturedOperation> {
        let it = self.captured_operations.find_string(key);
        // DCHECK_NE(it, captured_operations.end());
        it.arrow().second.p()
    }

    #[inline]
    pub unsafe fn count_op(&self, opcode: Opcode) -> usize {
        let operations = self.graph().all_operations_mut();
        count_if(operations.begin(), operations.end(), move |op: Ptr<Operation>| op.opcode == opcode) as usize
    }
}

#[cfg(feature = "unittests")]
impl CaptureHelper {
    #[inline]
    pub unsafe fn destroy(&self) { self.key.destroy(); }
}

#[cfg(feature = "unittests")]
impl TestInstance {
    #[inline]
    pub unsafe fn capture_helper_for_macro(&self, ret: Ptr<CaptureHelper>, key: Ptr<string>) {
        *ret.m() = CaptureHelper { instance: self.p(), key: string::new_copy(key) };
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        data: Ptr<PipelineData>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        self.m().data = data;
        self.m().assembler = make_unique_assembler(data, self.data.graph(), self.data.graph(), zone);
        self.m().graph = self.data.graph();
        self.m().stream = unique_ptr::<ofstream, default_delete<ofstream>>::new();
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().context = context;
        self.captured_operations.construct();
        self.parameters.construct();
    }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for TestInstance {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestInstance) { TestInstance::destroy(&*this) }
}

#[cfg(feature = "unittests")]
pub trait Call: Sized {
    unsafe fn call(&self, asm: Ptr<TestInstance>);
}

#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<CallRuntimeTestOptionalArgumentsTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<CallRuntimeTestOptionalArgumentsTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_2);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<ControlFlowTestLoopPeelingSingleInputPhiTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<ControlFlowTestLoopPeelingSingleInputPhiTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_3);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<ControlFlowTestDCEGotoTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<ControlFlowTestDCEGotoTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_4);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<ControlFlowTestLoopVarTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<ControlFlowTestLoopVarTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_5);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<ControlFlowTestDefaultBlockInliningTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<ControlFlowTestDefaultBlockInliningTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_6);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<ControlFlowTestBranchEliminationTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<ControlFlowTestBranchEliminationTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_7);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph_3<WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmLoadEliminationReducerTestWasmStructGetOnFreshNonSharedStructAfterAtomicStructSetTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_8);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph_3<WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmLoadEliminationReducerTestWasmStructGetOnFreshStructEscapedViaAssertNotNullTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_9);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph_3<WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmLoadEliminationReducerTestWasmStructGetOnFreshStructWithTypeCastAndAnnotationTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_10);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<LateLoadEliminationReducerTestInt32TruncatedLoadFoldableTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_11);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalUseTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_12);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacingOtherLoadTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_13);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacingOtherLoadTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_14);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableReplacedByOtherLoadTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_15);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<LateLoadEliminationReducerTestInt32TruncatedLoadFoldableReplacedByOtherLoadTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_16);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<LateLoadEliminationReducerTestInt32TruncatedLoadNonFoldableAdditionalBitcastUseTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_17);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_18);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure_2>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<LateLoadEliminationReducerTestFindOrderedHashEntryInvalidatesStringFirstLoadTestTestBodyClosure_2>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_19);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph_2<WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmLateLoadEliminationReducerTestWasmTriviallyEliminatedLoadTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_20);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph_2<WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmLateLoadEliminationReducerTestWasmAtomicsNoEliminationTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_21);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph_2<WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmLateLoadEliminationReducerTestWasmInterveningNonAtomicStoreTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_22);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph_2<WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmLateLoadEliminationReducerTestWasmInterveningAtomicStoreTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_23);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph_2<WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmLateLoadEliminationReducerTestWasmInterveningAtomicLoadTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_24);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph_3<WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmLoadEliminationReducerTestWasmTriviallyEliminatedStructGetTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_25);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph_3<WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmLoadEliminationReducerTestWasmAtomicStructGetNoEliminationTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_26);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph_3<WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStructSetTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_27);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph_3<WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmLoadEliminationReducerTestWasmStructGetOnNonSharedStructInterveningAtomicStructSetTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_28);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph_3<WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmLoadEliminationReducerTestWasmStructGetInterveningStructSetOnFreshStructTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_29);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph_3<WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmLoadEliminationReducerTestWasmStructGetOnFreshStructAfterSupertypeStructSetTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_30);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_31);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_32);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<ReducerTestSimplifyAtomicStoreUnencodableOffsetTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<ReducerTestSimplifyAtomicStoreUnencodableOffsetTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_33);

#[cfg(feature = "unittests")]
impl<T: Copy> CreateFromGraph<ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure<T>> for TestInstance
where
    ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure<T>: Call,
{
    #[inline(always)]
    unsafe fn create_from_graph(
        ret: Ptr<TestInstance>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure<T>>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        TestInstance::create_from_graph::<T>(ret, data, parameter_count, builder, isolate, zone, context)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<ReducerTestDontShareTaggedBitcastsWithLoopTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<ReducerTestDontShareTaggedBitcastsWithLoopTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_34);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_35);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_36);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_37);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_38);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_39);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<TypeswitchTestSimpleTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<TypeswitchTestSimpleTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_40);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<WasmSimdTestPairwiseF32x4AddReduceTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmSimdTestPairwiseF32x4AddReduceTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_41);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<WasmSimdTestAlmostPairwiseF32x4AddReduceTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmSimdTestAlmostPairwiseF32x4AddReduceTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_42);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<WasmSimdTestSingleExtMulI8DotTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmSimdTestSingleExtMulI8DotTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_43);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<WasmSimdTestAddPairwiseMulI8DotTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmSimdTestAddPairwiseMulI8DotTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_44);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<WasmSimdTestUpperToLowerF32x4AddReduceTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmSimdTestUpperToLowerF32x4AddReduceTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_45);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<WasmSimdTestSimd256Extract128LaneConstantFoldingTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmSimdTestSimd256Extract128LaneConstantFoldingTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_46);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph_2<WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_47);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph_2<WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_48);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph_2<WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_49);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph_2<WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_50);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph_2<WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_51);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<WasmSimdTestSimd128ConstantValueNumberingTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmSimdTestSimd128ConstantValueNumberingTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_52);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_53);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<WasmSimdTestSimd128ShuffleValueNumberingTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmSimdTestSimd128ShuffleValueNumberingTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_54);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<WasmSimdTestAlmostUpperToLowerI16x8AddReduceTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmSimdTestAlmostUpperToLowerI16x8AddReduceTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_55);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<WasmSimdTestSimd256ConstantValueNumberingTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmSimdTestSimd256ConstantValueNumberingTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_56);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraph<WasmSimdTestUpperToLowerI32x4AddReduceTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_count: i32, builder: Ptr<WasmSimdTestUpperToLowerI32x4AddReduceTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_57);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraphWithParameterReps<DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_reps: Vector<RegisterRepresentation>, builder: Ptr<DuplicationOptimizationReducerTestKeepComparisonInBranchBlockTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_register_representation_test_body_closure);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraphWithParameterReps<DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_reps: Vector<RegisterRepresentation>, builder: Ptr<DuplicationOptimizationReducerTestKeepComparisonNotInPredecessorTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_register_representation_test_body_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraphWithParameterReps<DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_reps: Vector<RegisterRepresentation>, builder: Ptr<DuplicationOptimizationReducerTestSinkComparisonWithSharedInputTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_register_representation_test_body_closure_3);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraphWithParameterReps<DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_reps: Vector<RegisterRepresentation>, builder: Ptr<DuplicationOptimizationReducerTestKeepComparisonOutOfLoopHeaderTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_register_representation_test_body_closure_4);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraphWithParameterReps<DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_reps: Vector<RegisterRepresentation>, builder: Ptr<DuplicationOptimizationReducerTestKeepComparisonWithEarlierUseTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_register_representation_test_body_closure_5);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraphWithParameterReps<DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_reps: Vector<RegisterRepresentation>, builder: Ptr<DuplicationOptimizationReducerTestSinkComparisonIntoBranchBlockTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_register_representation_test_body_closure_6);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraphWithParameterReps<DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_reps: Vector<RegisterRepresentation>, builder: Ptr<DuplicationOptimizationReducerTestSinkComparisonIntoSelectBlockTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_register_representation_test_body_closure_7);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraphWithParameterReps<LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_reps: Vector<RegisterRepresentation>, builder: Ptr<LateLoadEliminationReducerTestIndexedStoreInvalidatesOffsetOnOtherObjectTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_register_representation_test_body_closure_9);

#[cfg(feature = "unittests")]
impl<const N: usize> CreateFromGraphWithParameterReps<CreateSimpleStoreLoadTestClosure<WordWithBits<N>>>
    for TestInstance
where
    V<Any>: New<V<WordWithBits<N>>, WordWithBits<N>>,
{
    #[inline(always)]
    unsafe fn create_from_graph(
        ret: Ptr<TestInstance>,
        data: Ptr<PipelineData>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: Ptr<CreateSimpleStoreLoadTestClosure<WordWithBits<N>>>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    ) {
        TestInstance::create_from_graph_register_representation_create_simple_store_load_test_closure::<N>(
            ret,
            data,
            parameter_reps,
            builder,
            isolate,
            zone,
            context,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraphWithParameterReps<MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_reps: Vector<RegisterRepresentation>, builder: Ptr<MachineOptimizationReducerTestReduceToWord32RorWithXorTreeMoreThan8OperandsTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_register_representation_test_body_closure_10);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraphWithParameterReps<MachineOptimizationReducerTestReduceToWord32RorWithXorChainTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_reps: Vector<RegisterRepresentation>, builder: Ptr<MachineOptimizationReducerTestReduceToWord32RorWithXorChainTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_register_representation_test_body_closure_11);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraphWithParameterReps<MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_reps: Vector<RegisterRepresentation>, builder: Ptr<MachineOptimizationReducerTestReduceToWord32RorWithOrTreeMoreThan8OperandsTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_register_representation_test_body_closure_12);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraphWithParameterReps<MachineOptimizationReducerTestDropRedundantShiftAmountMaskTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_reps: Vector<RegisterRepresentation>, builder: Ptr<MachineOptimizationReducerTestDropRedundantShiftAmountMaskTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_register_representation_test_body_closure_13);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraphWithParameterReps<MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_reps: Vector<RegisterRepresentation>, builder: Ptr<MachineOptimizationReducerTestKeepNarrowingShiftAmountMaskTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_register_representation_test_body_closure_14);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraphWithParameterReps<MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_reps: Vector<RegisterRepresentation>, builder: Ptr<MachineOptimizationReducerTestMakeTupleOpExcludedFromUseCountAndUseMapTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_register_representation_test_body_closure_15);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraphWithParameterReps<MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3TestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_reps: Vector<RegisterRepresentation>, builder: Ptr<MachineOptimizationReducerTestReduceNestedWord64Add128ToWord64Add3TestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_register_representation_test_body_closure_16);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraphWithParameterReps<MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_reps: Vector<RegisterRepresentation>, builder: Ptr<MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_register_representation_test_body_closure_17);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraphWithParameterReps<MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestTestBodyClosure_2>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_reps: Vector<RegisterRepresentation>, builder: Ptr<MachineOptimizationReducerTestSelfComparisonLessThanOrEqualTestTestBodyClosure_2>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_register_representation_test_body_closure_18);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraphWithParameterReps<MachineOptimizationReducerTestSelfComparisonLessThanTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_reps: Vector<RegisterRepresentation>, builder: Ptr<MachineOptimizationReducerTestSelfComparisonLessThanTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_register_representation_test_body_closure_19);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraphWithParameterReps<MachineOptimizationReducerTestSelfComparisonLessThanTestTestBodyClosure_2>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_reps: Vector<RegisterRepresentation>, builder: Ptr<MachineOptimizationReducerTestSelfComparisonLessThanTestTestBodyClosure_2>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_register_representation_test_body_closure_20);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraphWithParameterReps<MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_reps: Vector<RegisterRepresentation>, builder: Ptr<MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_register_representation_test_body_closure_21);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraphWithParameterReps<MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestTestBodyClosure_2>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_reps: Vector<RegisterRepresentation>, builder: Ptr<MachineOptimizationReducerTestFloat64ToInt64ToFloat64ReversibilityTestTestBodyClosure_2>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_register_representation_test_body_closure_22);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraphWithParameterReps<MachineOptimizationReducerTestReduceToWord32RorWithOrChainTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_reps: Vector<RegisterRepresentation>, builder: Ptr<MachineOptimizationReducerTestReduceToWord32RorWithOrChainTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_register_representation_test_body_closure_23);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraphWithParameterReps<MachineOptimizationReducerTestBitFieldOfSmiTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_reps: Vector<RegisterRepresentation>, builder: Ptr<MachineOptimizationReducerTestBitFieldOfSmiTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_register_representation_test_body_closure_24);
#[cfg(feature = "unittests")]
rt::forward!(TestInstance as CreateFromGraphWithParameterReps<MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTestTestBodyClosure>: create_from_graph(ret: Ptr<TestInstance>, data: Ptr<PipelineData>, parameter_reps: Vector<RegisterRepresentation>, builder: Ptr<MachineOptimizationReducerTestReduceToWord32RorWithXorTreeTestTestBodyClosure>, isolate: Ptr<Isolate>, zone: Ptr<Zone>, context: Handle_2<Context>) = Self::create_from_graph_register_representation_test_body_closure_25);

pub trait Construct: Sized {
    unsafe fn construct(
        &self,
        data: Ptr<PipelineData>,
        input_graph: Ptr<Graph>,
        output_graph: Ptr<Graph>,
        phase_zone: Ptr<Zone>,
    );
}

pub trait VisitGraph: Sized {
    unsafe fn visit_graph(&self);
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTest {
    pub base: TestWithNativeContextAndZone,
    pub zone_stats: ZoneStats,
    pub info: unique_ptr<OptimizedCompilationInfo, default_delete<OptimizedCompilationInfo>>,
    pub pipeline_data: unique_ptr<PipelineData, default_delete<PipelineData>>,
}

#[cfg(feature = "unittests")]
rt::derives!(ReducerTest, base: TestWithNativeContextAndZone);

#[cfg(feature = "unittests")]
impl ReducerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(REDUCER_TEST_VTABLE));
        self.zone_stats.construct(self.zone().allocator());
        self.m().info = unique_ptr::<OptimizedCompilationInfo, default_delete<OptimizedCompilationInfo>>::new();
        self.m().pipeline_data = unique_ptr::<PipelineData, default_delete<PipelineData>>::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(REDUCER_TEST_VTABLE));
        self.pipeline_data.destroy::<(), (), (), ()>();
        self.info.destroy::<(), (), (), ()>();
        self.zone_stats.destroy();
        TestWithNativeContextAndZone::destroy(self);
    }

    #[inline]
    pub unsafe fn create_from_graph<Builder: Copy>(
        &self,
        ret: Ptr<TestInstance>,
        parameter_count: i32,
        builder: Ptr<Builder>,
    ) where
        TestInstance: CreateFromGraph<Builder>,
    {
        self.initialize(false);
        let context = Handle_2::<Context>::from_handle(indirect_handle(self.native_context()));
        <TestInstance as CreateFromGraph<Builder>>::create_from_graph(
            ret,
            self.pipeline_data.get(),
            parameter_count,
            builder,
            self.isolate(),
            self.zone(),
            context,
        );
    }

    #[inline]
    pub unsafe fn create_from_graph_with_is_wasm<Builder: Copy>(
        &self,
        ret: Ptr<TestInstance>,
        parameter_count: i32,
        builder: Ptr<Builder>,
        is_wasm: bool,
    ) where
        TestInstance: CreateFromGraph_2<Builder>,
    {
        self.initialize(is_wasm);
        let context = Handle_2::<Context>::from_handle(indirect_handle(self.native_context()));
        <TestInstance as CreateFromGraph_2<Builder>>::create_from_graph(
            ret,
            self.pipeline_data.get(),
            parameter_count,
            builder,
            self.isolate(),
            self.zone(),
            context,
        );
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_register_representation(
        &self,
        ret: Ptr<TestInstance>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: impl Fn(Ptr<TestInstance>) + Copy,
    ) {
        self.initialize(false);
        let context = Handle_2::<Context>::from_handle(indirect_handle(self.native_context()));
        TestInstance::create_from_graph_register_representation(
            ret,
            self.pipeline_data.get(),
            parameter_reps,
            builder,
            self.isolate(),
            self.zone(),
            context,
        );
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation<Builder: Copy>(
        &self,
        ret: Ptr<TestInstance>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: Ptr<Builder>,
    ) where
        TestInstance: CreateFromGraphWithParameterReps<Builder>,
    {
        self.initialize(false);
        let context = Handle_2::<Context>::from_handle(indirect_handle(self.native_context()));
        <TestInstance as CreateFromGraphWithParameterReps<Builder>>::create_from_graph(
            ret,
            self.pipeline_data.get(),
            parameter_reps,
            builder,
            self.isolate(),
            self.zone(),
            context,
        );
    }

    #[inline]
    pub unsafe fn create_from_graph_with_module<Builder: Copy>(
        &self,
        ret: Ptr<TestInstance>,
        parameter_count: i32,
        builder: Ptr<Builder>,
        module: Ptr<WasmModule>,
        sig: Ptr<FunctionSig>,
    ) where
        TestInstance: CreateFromGraph_3<Builder>,
    {
        self.initialize(true);
        self.pipeline_data.set_is_wasm_function(module, sig);
        let context = Handle_2::<Context>::from_handle(indirect_handle(self.native_context()));
        <TestInstance as CreateFromGraph_3<Builder>>::create_from_graph(
            ret,
            self.pipeline_data.get(),
            parameter_count,
            builder,
            self.isolate(),
            self.zone(),
            context,
        );
    }

    #[inline]
    pub unsafe fn initialize(&self, is_wasm: bool) {
        let test_info = UnitTest::get_instance().current_test_info();
        rt::object!(file_name = stringstream::construct());
        let code_kind: CodeKind = if is_wasm { CodeKind::WASM_FUNCTION } else { CodeKind::FOR_TESTING_JS };
        let pipeline_kind: TurboshaftPipelineKind =
            if is_wasm { TurboshaftPipelineKind::Wasm } else { TurboshaftPipelineKind::JS };
        self.info.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<OptimizedCompilationInfo>()).cast::<OptimizedCompilationInfo>();
            p.construct(string_view::from_value(test_info.name()), self.zone(), code_kind, builtin::NoBuiltinId);
            p
        });
        let mut options = AssemblerOptions::default(TestWithNativeContext::isolate(self));
        options.is_wasm = is_wasm;
        self.pipeline_data.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<PipelineData>()).cast::<PipelineData>();
            p.construct(
                self.zone_stats.p(),
                pipeline_kind,
                TestWithNativeContext::isolate(self),
                self.info.get(),
                options.p(),
                NO_SOURCE_POSITION,
            );
            p
        });
        self.pipeline_data.initialize_graph_component(Ptr::null(), GraphOrigin::PureTurboshaft);
    }

    #[inline]
    pub unsafe fn tear_down(&self) {
        self.pipeline_data.reset::<(), (), (), ()>(Ptr::null());
        self.info.reset::<(), (), (), ()>(Ptr::null());
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestVtable {
    pub destroy: unsafe fn(*mut ReducerTest),
    pub delete: unsafe fn(*mut ReducerTest),
    pub set_up: unsafe fn(*mut ReducerTest),
    pub tear_down: unsafe fn(*mut ReducerTest),
    pub test_body: unsafe fn(*mut ReducerTest),
    pub setup: unsafe fn(*mut ReducerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static REDUCER_TEST_VTABLE: rt::Const<(rt::VTable<ReducerTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ReducerTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { (*p0).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
pub trait CreateFromGraph<Builder>: Sized {
    unsafe fn create_from_graph(
        ret: Ptr<TestInstance>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<Builder>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    );
}

#[cfg(feature = "unittests")]
pub trait CreateFromGraph_2<Builder>: Sized {
    unsafe fn create_from_graph(
        ret: Ptr<TestInstance>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<Builder>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    );
}

#[cfg(feature = "unittests")]
pub trait CreateFromGraphWithParameterReps<Builder>: Sized {
    unsafe fn create_from_graph(
        ret: Ptr<TestInstance>,
        data: Ptr<PipelineData>,
        parameter_reps: Vector<RegisterRepresentation>,
        builder: Ptr<Builder>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    );
}

#[cfg(feature = "unittests")]
pub trait CreateFromGraph_3<Builder>: Sized {
    unsafe fn create_from_graph(
        ret: Ptr<TestInstance>,
        data: Ptr<PipelineData>,
        parameter_count: i32,
        builder: Ptr<Builder>,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        context: Handle_2<Context>,
    );
}

#[cfg(feature = "unittests")]
impl TestInstance {
    pub unsafe fn compile_with_builtin_pipeline(&self, call_descriptor: Ptr<CallDescriptor>) -> Handle_2<Code> {
        let test_info = UnitTest::get_instance().current_test_info();
        let code = Pipeline::generate_code_for_testing_pipeline_data(self.data, call_descriptor, test_info.name());
        code.to_handle_checked()
    }

    pub unsafe fn compile_as_js_builtin(&self) -> Handle_2<Code> {
        let parameter_count = self.parameters.size() as i32;
        let call_descriptor = Linkage::get_js_call_descriptor(
            self.zone(),
            false,
            parameter_count,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        );
        self.compile_with_builtin_pipeline(call_descriptor)
    }
}

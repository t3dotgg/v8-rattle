// Copyright 2008 Google Inc.
// All Rights Reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h

use std::marker::PhantomData;
use std::ptr;
use crate::lib::unordered_map;
use crate::lib::bit_reference::{__bit_iterator, eq};
use crate::lib::filesystem::path;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{
    UniquePtrI32ParamIteratorInterface, allocator, make_shared_with_2_args, make_shared_with_3_args, shared_ptr,
    unique_ptr,
};
use crate::lib::ostream::{print_str, print_string};
use crate::lib::set::SetStringString;
use crate::lib::string::{add_string_copy, string};
use crate::lib::tuple::{
    TupleParamGeneratorParamGenerator, TupleParamIterator, TupleValueTypeParamGenerator, TupleValueTypeParamIterator,
    get_copy_0_tuple, get_copy_1_tuple, get_copy_2_2, get_copy_param_generator_0, get_copy_param_generator_1,
    get_mut_0, get_mut_1, get_mut_2_2, get_mut_param_iterator_0, get_mut_param_iterator_1, tuple,
};
use crate::lib::utility::{integer_sequence_2, integer_sequence_9};
use crate::lib::vector::{
    VectorInstantiationInfo, VectorInstantiationInfo_10, VectorInstantiationInfo_11, VectorInstantiationInfo_12,
    VectorInstantiationInfo_13, VectorInstantiationInfo_14, VectorInstantiationInfo_15, VectorInstantiationInfo_16,
    VectorInstantiationInfo_17, VectorInstantiationInfo_18, VectorInstantiationInfo_19, VectorInstantiationInfo_2,
    VectorInstantiationInfo_20, VectorInstantiationInfo_21, VectorInstantiationInfo_22, VectorInstantiationInfo_23,
    VectorInstantiationInfo_24, VectorInstantiationInfo_25, VectorInstantiationInfo_26, VectorInstantiationInfo_27,
    VectorInstantiationInfo_28, VectorInstantiationInfo_29, VectorInstantiationInfo_3, VectorInstantiationInfo_30,
    VectorInstantiationInfo_31, VectorInstantiationInfo_4, VectorInstantiationInfo_5, VectorInstantiationInfo_6,
    VectorInstantiationInfo_7, VectorInstantiationInfo_8, VectorInstantiationInfo_9, VectorTestInfo, VectorTestInfo_10,
    VectorTestInfo_11, VectorTestInfo_12, VectorTestInfo_13, VectorTestInfo_14, VectorTestInfo_15, VectorTestInfo_16,
    VectorTestInfo_17, VectorTestInfo_18, VectorTestInfo_19, VectorTestInfo_2, VectorTestInfo_20, VectorTestInfo_21,
    VectorTestInfo_22, VectorTestInfo_23, VectorTestInfo_24, VectorTestInfo_25, VectorTestInfo_26, VectorTestInfo_27,
    VectorTestInfo_28, VectorTestInfo_29, VectorTestInfo_3, VectorTestInfo_30, VectorTestInfo_31, VectorTestInfo_32,
    VectorTestInfo_33, VectorTestInfo_4, VectorTestInfo_5, VectorTestInfo_6, VectorTestInfo_7, VectorTestInfo_8,
    VectorTestInfo_9, vector,
};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::compiler::simplified_operator::ElementAccess;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::copies::lib::utility::integer_sequence_12;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::runtime::runtime::FunctionId;
use crate::src::wasm::value_type::{IndependentHeapType, IndependentValueType, ValueType};
use crate::src::wasm::wasm_module::AddressType;
use crate::test_::unittests::base::utils::random_number_generator_unittest::{
    RandomNumberGeneratorTest, RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest,
    RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test, RandomNumberGeneratorTestNextIntWithMaxValueTest,
    RandomNumberGeneratorTestNextSample0Test, RandomNumberGeneratorTestNextSample1Test,
    RandomNumberGeneratorTestNextSampleHalfTest, RandomNumberGeneratorTestNextSampleLessThanHalfTest,
    RandomNumberGeneratorTestNextSampleMaxTest, RandomNumberGeneratorTestNextSampleMoreThanHalfTest,
    RandomNumberGeneratorTestNextSampleSlow0Test, RandomNumberGeneratorTestNextSampleSlow1Test,
    RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test, RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test,
    RandomNumberGeneratorTestNextSampleSlowExcludedTest, RandomNumberGeneratorTestNextSampleSlowHalfTest,
    RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest, RandomNumberGeneratorTestNextSampleSlowMaxTest,
    RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest,
};
use crate::test_::unittests::compiler::js_operator_unittest;
use crate::test_::unittests::compiler::backend::turboshaft_instruction_selector_unittest::{
    TurboshaftInstructionSelectorAddSub128Test, TurboshaftInstructionSelectorBranchIfOverflowTest,
    TurboshaftInstructionSelectorChangeInt32ToInt64Test, TurboshaftInstructionSelectorChangeUint32ToUint64Test,
    TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, TurboshaftInstructionSelectorMemoryAccessTest,
    TurboshaftInstructionSelectorPhiTestDoublenessTest, TurboshaftInstructionSelectorPhiTestReferencenessTest,
    TurboshaftInstructionSelectorPhiTestSingleInputTest, TurboshaftInstructionSelectorSIMDArchShuffleTest,
    TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest, TurboshaftInstructionSelectorSIMDSwizzleConstantTest,
    TurboshaftInstructionSelectorTestWithParam,
};
use crate::test_::unittests::compiler::common_operator_unittest::{
    CommonSharedOperatorTest, CommonSharedOperatorTestInstancesAreGloballySharedTest,
    CommonSharedOperatorTestNumberOfInputsAndOutputsTest, CommonSharedOperatorTestOpcodeIsCorrectTest,
    CommonSharedOperatorTestPropertiesTest, SharedOperator,
};
use crate::test_::unittests::compiler::js_operator_unittest::{
    JSSharedOperatorTest, JSSharedOperatorTestInstancesAreGloballySharedTest,
    JSSharedOperatorTestNumberOfInputsAndOutputsTest, JSSharedOperatorTestOpcodeIsCorrectTest,
    JSSharedOperatorTestPropertiesTest,
};
use crate::test_::unittests::compiler::machine_operator_unittest::{
    MachineLoadOperatorTest, MachineLoadOperatorTestInstancesAreGloballySharedTest,
    MachineLoadOperatorTestNumberOfInputsAndOutputsTest, MachineLoadOperatorTestOpcodeIsCorrectTest,
    MachineLoadOperatorTestParameterIsCorrectTest, MachineStoreOperatorTest,
    MachineStoreOperatorTestInstancesAreGloballySharedTest, MachineStoreOperatorTestNumberOfInputsAndOutputsTest,
    MachineStoreOperatorTestOpcodeIsCorrectTest, MachineStoreOperatorTestParameterIsCorrectTest,
};
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::{
    ParameterType, SlotConstraintTest, SlotConstraintTestSlotConstraintTest,
};
use crate::test_::unittests::compiler::simplified_operator_unittest::{
    PureOperator, SimplifiedElementAccessOperatorTest, SimplifiedElementAccessOperatorTestLoadElementTest,
    SimplifiedElementAccessOperatorTestStoreElementTest, SimplifiedPureOperatorTest,
    SimplifiedPureOperatorTestInstancesAreGloballySharedTest, SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest,
    SimplifiedPureOperatorTestOpcodeIsCorrectTest, SimplifiedPureOperatorTestPropertiesTest,
};
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{
    BoundedLoop, BoundedPartialLoop, LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest,
    LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest, LoopUnrollingAnalyzerPartialUnrollTest,
    LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest, LoopUnrollingAnalyzerSmallLoopTest,
    LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest,
};
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants, TurboshaftInstructionSelectorAddSub128TestWord64AddSub128AliasingTest,
    TurboshaftInstructionSelectorAddSub128TestWord64AddSub128ImmediateTest,
    TurboshaftInstructionSelectorAddSub128TestWord64AddSub128Test,
    TurboshaftInstructionSelectorAddSub128TestWord64AddSub128UsesSameLoadForBothHalvesTest,
    TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithBothMemoryOperandsTest,
    TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithMemoryOperandHighTest,
    TurboshaftInstructionSelectorBranchIfOverflowTestBranchIfNotZeroWithParametersTest,
    TurboshaftInstructionSelectorBranchIfOverflowTestBranchIfOverflowWithLoopTest,
    TurboshaftInstructionSelectorBranchIfOverflowTestBranchIfZeroWithParametersTest,
    TurboshaftInstructionSelectorChangeInt32ToInt64TestChangeInt32ToInt64WithLoadTest,
    TurboshaftInstructionSelectorChangeUint32ToUint64TestChangeUint32ToUint64Test,
    TurboshaftInstructionSelectorElidedChangeUint32ToUint64TestParameterTest,
    TurboshaftInstructionSelectorMemoryAccessTestLoadWithParametersTest,
    TurboshaftInstructionSelectorMemoryAccessTestStoreWithParametersTest,
    TurboshaftInstructionSelectorSIMDArchShuffleTestSIMDArchShuffleTest,
    TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTestSIMDShuffleWithZeroInputTestTest,
    TurboshaftInstructionSelectorSIMDSwizzleConstantTestSimdSwizzleConstantTest,
};
use crate::test_::unittests::copies::lib::tuple::{
    TupleBoolBool, TupleI32TestCaseData, TupleI32ValueArray, TupleMachineRepresentationMachineRepresentation,
    TupleMachineRepresentationMachineType, TupleMachineRepresentationParamGeneratorMachineRepresentation,
    TupleMachineRepresentationParamGeneratorWriteBarrierKind, TupleMachineRepresentationWriteBarrierKind,
    TupleParameterType, TupleValueTypeSharedFlagSharedFlagTag,
};
use crate::test_::unittests::copies::lib::utility::integer_sequence_11;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    FlatTupleIndependentValueType, get_type_id_bytecode_generator_test,
    get_type_id_bytecode_verifier_forbidden_runtime_function_test, get_type_id_common_shared_operator_test,
    get_type_id_experimental_flag_implication_test, get_type_id_function_body_decoder_test_atomic_invalid,
    get_type_id_function_body_decoder_test_atomic_invalid_packed,
    get_type_id_function_body_decoder_test_atomic_rmw_invalid,
    get_type_id_function_body_decoder_test_on_both_memory_types, get_type_id_function_body_decoder_test_table64,
    get_type_id_js_shared_operator_test, get_type_id_loop_unrolling_analyzer_partial_unroll_test,
    get_type_id_loop_unrolling_analyzer_small_loop_test, get_type_id_machine_load_operator_test,
    get_type_id_machine_store_operator_test, get_type_id_machine_type, get_type_id_microtask_queue_test,
    get_type_id_parameterized_memory_protection_test_with_signal_handling, get_type_id_random_number_generator_test,
    get_type_id_simplified_element_access_operator_test, get_type_id_simplified_pure_operator_test,
    get_type_id_slot_constraint_test, get_type_id_source_position_test, get_type_id_trap_handler_test,
    get_type_id_turboshaft_instruction_selector_add_sub128_test,
    get_type_id_turboshaft_instruction_selector_branch_if_overflow_test,
    get_type_id_turboshaft_instruction_selector_change_int32_to_int64_test,
    get_type_id_turboshaft_instruction_selector_change_uint32_to_uint64_test,
    get_type_id_turboshaft_instruction_selector_elided_change_uint32_to_uint64_test,
    get_type_id_turboshaft_instruction_selector_memory_access_test,
    get_type_id_turboshaft_instruction_selector_simd_arch_shuffle_test,
    get_type_id_turboshaft_instruction_selector_simd_shuffle_with_zero_input_test,
    get_type_id_turboshaft_instruction_selector_simd_swizzle_constant_test, get_type_id_wasm_use_counter_test,
};
use crate::test_::unittests::execution::microtask_queue_unittest::{
    MicrotaskQueueTest, MicrotaskQueueTestBufferGrowthTest, MicrotaskQueueTestConfig,
    MicrotaskQueueTestDetachGlobalChainTest, MicrotaskQueueTestDetachGlobalEnqueueTest,
    MicrotaskQueueTestDetachGlobalHandlerContextTest, MicrotaskQueueTestDetachGlobalInactiveHandlerTest,
    MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest,
    MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest,
    MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest, MicrotaskQueueTestDetachGlobalRunTest,
    MicrotaskQueueTestEnqueueAndRunTest, MicrotaskQueueTestMicrotasksScopeTest,
    MicrotaskQueueTestPromiseHandlerContextTest, MicrotaskQueueTestSetMicrotasksPolicyTest,
    MicrotaskQueueTestVisitRootTest,
};
use crate::test_::unittests::flags::flag_definitions_unittest::{
    ExperimentalFlagImplicationTest, ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest,
    ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest, FlagAndName,
};
use crate::test_::unittests::interpreter::bytecode_generator_unittest::{
    BytecodeGeneratorTest, BytecodeGeneratorTestCompilationMatchesExpectationTest,
    BytecodeGeneratorTestExpectationNonEmptyTest,
};
use crate::test_::unittests::interpreter::source_positions_unittest::{
    SourcePositionTest, SourcePositionTestSourcePositionsEquivalentTest, TestCaseData,
};
use crate::test_::unittests::sandbox::bytecode_verifier_unittest::{
    BytecodeVerifierForbiddenRuntimeFunctionTest, BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest,
};
use crate::test_::unittests::wasm::function_body_decoder_unittest::{
    FunctionBodyDecoderTestAtomicInvalidArrayTest, FunctionBodyDecoderTestAtomicInvalidPacked,
    FunctionBodyDecoderTestAtomicInvalidPackedArrayTest, FunctionBodyDecoderTestAtomicInvalidPackedStructTest,
    FunctionBodyDecoderTestAtomicInvalidStructTest, FunctionBodyDecoderTestAtomicRMWInvalidArrayTest,
    FunctionBodyDecoderTestAtomicRMWInvalidStructTest, FunctionBodyDecoderTestOnBothMemoryTypes,
    FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory32Test,
    FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory64Test,
    FunctionBodyDecoderTestOnBothMemoryTypesAddressTypesTest,
    FunctionBodyDecoderTestOnBothMemoryTypesCopyDifferentMemTypesTest,
    FunctionBodyDecoderTestOnBothMemoryTypesMemoryGrowTest, FunctionBodyDecoderTestOnBothMemoryTypesMemorySizeTest,
    FunctionBodyDecoderTestTable64, FunctionBodyDecoderTestTable64Table64CallIndirectTest,
    FunctionBodyDecoderTestTable64Table64CopyDifferentTypesTest, FunctionBodyDecoderTestTable64Table64CopyTest,
    FunctionBodyDecoderTestTable64Table64FillTest, FunctionBodyDecoderTestTable64Table64GetTest,
    FunctionBodyDecoderTestTable64Table64GrowTest, FunctionBodyDecoderTestTable64Table64InitTest,
    FunctionBodyDecoderTestTable64Table64ReturnCallIndirectTest, FunctionBodyDecoderTestTable64Table64SetTest,
    FunctionBodyDecoderTestTable64Table64SizeTest,
};
use crate::test_::unittests::wasm::memory_protection_unittest::{
    ParameterizedMemoryProtectionTestWithSignalHandling,
    ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest,
};
use crate::test_::unittests::wasm::trap_handler_native_unittest::{
    TrapHandlerStyle, TrapHandlerTest, TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest,
    TrapHandlerTestTestCrashInWasmWrongCrashTypeTest, TrapHandlerTestTestReleaseHandlerDataTest,
    TrapHandlerTestTestTrapHandlerRecoveryTest,
};
use crate::test_::unittests::wasm::wasm_usecounters::{
    CompileType, WasmUseCounterTest, WasmUseCounterTestMemory64AndRefTypesTest, WasmUseCounterTestMemory64Test,
    WasmUseCounterTestMemory64TwiceTest, WasmUseCounterTestRefTestTest, WasmUseCounterTestSimpleModuleTest,
    WasmUseCounterTestStructNewTest,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, WithParamInterface};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::values_in_vector;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    UniversalPrinter, print_to_string_2, print_to_string_3, print_to_string_4,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, FlatTuple, FlatTuple11, FlatTuple4, FlatTuple9, FlatTupleConstructTag, SuiteApiResolver,
    TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    CartesianProductGeneratorBoolBool, CartesianProductGeneratorBoolValueType, CartesianProductGeneratorI32,
    CartesianProductGeneratorIteratorImplBoolBool, CartesianProductGeneratorIteratorImplBoolValueType,
    CartesianProductGeneratorIteratorImplI32, CartesianProductGeneratorIteratorImplMachineRepresentation,
    CartesianProductGeneratorIteratorImplMachineType, CartesianProductGeneratorIteratorImplSharedFlag,
    CartesianProductGeneratorIteratorImplTestCaseData, CartesianProductGeneratorIteratorImplWriteBarrierKind,
    CartesianProductGeneratorMachineRepresentation, CartesianProductGeneratorMachineType,
    CartesianProductGeneratorSharedFlag, CartesianProductGeneratorTestCaseData,
    CartesianProductGeneratorVtableBoolBool, CartesianProductGeneratorVtableBoolValueType,
    CartesianProductGeneratorVtableI32, CartesianProductGeneratorVtableMachineRepresentation,
    CartesianProductGeneratorVtableMachineType, CartesianProductGeneratorVtableSharedFlag,
    CartesianProductGeneratorVtableTestCaseData, CartesianProductGeneratorVtableWriteBarrierKind,
    CartesianProductGeneratorWriteBarrierKind, CartesianProductHolder, CartesianProductHolderBool,
    CartesianProductHolderMachineRepresentation, CartesianProductHolderParameterType, IteratorImplVtableBoolBool,
    IteratorImplVtableBoolValueType, IteratorImplVtableI32, IteratorImplVtableMachineRepresentation,
    IteratorImplVtableMachineType, IteratorImplVtableSharedFlag, IteratorImplVtableTestCaseData,
    IteratorImplVtableWriteBarrierKind, ParamGenerator, ParamGeneratorInterface, ParamGeneratorInterfaceVtable,
    ParamIterator, ParamIteratorInterface, ParamIteratorInterfaceVtable, ParameterizedTestFactory,
    ParameterizedTestFactoryFunctionBodyDecoderTestAtomicInvalidArrayTest,
    ParameterizedTestFactoryFunctionBodyDecoderTestAtomicInvalidStructTest,
    ParameterizedTestFactoryFunctionBodyDecoderTestAtomicRMWInvalidArrayTest,
    ParameterizedTestFactoryFunctionBodyDecoderTestAtomicRMWInvalidStructTest, ParameterizedTestFactoryVtable,
    ParameterizedTestFactoryVtableFunctionBodyDecoderTestAtomicInvalidArrayTest,
    ParameterizedTestFactoryVtableFunctionBodyDecoderTestAtomicInvalidStructTest,
    ParameterizedTestFactoryVtableFunctionBodyDecoderTestAtomicRMWInvalidArrayTest,
    ParameterizedTestFactoryVtableFunctionBodyDecoderTestAtomicRMWInvalidStructTest, ParameterizedTestSuiteInfo,
    ParameterizedTestSuiteInfoBase, ParameterizedTestSuiteInfoFunctionBodyDecoderTestAtomicInvalid,
    ParameterizedTestSuiteInfoFunctionBodyDecoderTestAtomicRMWInvalid, ParameterizedTestSuiteInfoVtable,
    ParameterizedTestSuiteInfoVtableFunctionBodyDecoderTestAtomicInvalid,
    ParameterizedTestSuiteInfoVtableFunctionBodyDecoderTestAtomicRMWInvalid, ParameterizedTestSuiteRegistry,
    TestMetaFactory, TestMetaFactoryBase, TestMetaFactoryBaseVtable, TestMetaFactoryBaseVtable_2,
    TestMetaFactoryFunctionBodyDecoderTestAtomicInvalidArrayTest,
    TestMetaFactoryFunctionBodyDecoderTestAtomicInvalidStructTest,
    TestMetaFactoryFunctionBodyDecoderTestAtomicRMWInvalidArrayTest,
    TestMetaFactoryFunctionBodyDecoderTestAtomicRMWInvalidStructTest, TestMetaFactoryVtable,
    TestMetaFactoryVtableFunctionBodyDecoderTestAtomicInvalidArrayTest,
    TestMetaFactoryVtableFunctionBodyDecoderTestAtomicInvalidStructTest,
    TestMetaFactoryVtableFunctionBodyDecoderTestAtomicRMWInvalidArrayTest,
    TestMetaFactoryVtableFunctionBodyDecoderTestAtomicRMWInvalidStructTest, TestParamInfo, ValueArray,
    ValuesInIteratorRangeGenerator, ValuesInIteratorRangeGeneratorIterator,
    ValuesInIteratorRangeGeneratorIteratorVtable, ValuesInIteratorRangeGeneratorVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    GTestLog, GTestLogSeverity, abort, checked_downcast_to_actual_type,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    insert_synthetic_test_case, is_true, make_and_register_test_info, report_invalid_test_suite_type,
};
use rt::{Place as _, Ptr, Text as _};

impl TestParamInfo<path> {
    #[inline]
    pub unsafe fn destroy(&self) { self.param.destroy(); }

    #[inline]
    pub unsafe fn new_path(a_param: Ptr<path>, an_index: usize) -> Self {
        Self { param: path::new_copy(a_param), index: an_index }
    }
}

// Type and function utilities for implementing parameterized tests.

// IWYU pragma: private, include "gtest/gtest.h"
// IWYU pragma: friend gtest/.*
// IWYU pragma: friend gmock/.*

/// Input to a parameterized test name generator, describing a test parameter.
/// Consists of the parameter value and the integer parameter index.
impl rt::Destroy for TestParamInfo<path> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestParamInfo<path>) { TestParamInfo::<path>::destroy(&*this) }
}

impl ParamIteratorInterface<bool> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_BOOL_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<i32> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_I32_VTABLE)), _of: PhantomData }
    }

    /// A pointer to the base generator instance.
    /// Used only for the purposes of iterator comparison
    /// to make sure that two iterators belong to the same generator.
    #[inline(always)]
    pub unsafe fn base_generator(&self) -> Ptr<ParamGeneratorInterface<i32>> {
        Ptr::new(((*self.p().cast::<Ptr<ParamIteratorInterfaceVtable<i32>>>()).base_generator)(self.p().raw()))
    }

    /// Advances iterator to point to the next element
    /// provided by the generator. The caller is responsible
    /// for not calling Advance() on an iterator equal to
    /// base_generator()->End().
    #[inline(always)]
    pub unsafe fn advance(&self) {
        ((*self.p().cast::<Ptr<ParamIteratorInterfaceVtable<i32>>>()).advance)(self.p().raw())
    }

    /// Clones the iterator object. Used for implementing copy semantics
    /// of ParamIterator<T>.
    #[inline(always)]
    pub unsafe fn clone(&self) -> Ptr<Self> {
        Ptr::new(((*self.p().cast::<Ptr<ParamIteratorInterfaceVtable<i32>>>()).clone)(self.p().raw()))
    }

    /// Dereferences the current iterator and provides (read-only) access
    /// to the pointed value. It is the caller's responsibility not to call
    /// Current() on an iterator equal to base_generator()->End().
    /// Used for implementing ParamGenerator<T>::operator*().
    #[inline(always)]
    pub unsafe fn current(&self) -> Ptr<i32> {
        Ptr::new(((*self.p().cast::<Ptr<ParamIteratorInterfaceVtable<i32>>>()).current)(self.p().raw()))
    }

    /// Determines whether the given iterator and other point to the same
    /// element in the sequence generated by the generator.
    /// Used for implementing ParamGenerator<T>::operator==().
    #[inline(always)]
    pub unsafe fn equals(&self, other: Ptr<Self>) -> bool {
        ((*self.p().cast::<Ptr<ParamIteratorInterfaceVtable<i32>>>()).equals)(self.p().raw(), other.raw())
    }
}

impl ParamIteratorInterface<path> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_PATH_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<TupleBoolBool> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_BOOL_TUPLE_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_BOOL_TUPLE_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<TupleI32TestCaseData> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_I32_TUPLE_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_I32_TUPLE_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<TupleMachineRepresentationMachineRepresentation> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: Ptr::new(rt::table!(
                PARAM_ITERATOR_INTERFACE_MACHINE_REPRESENTATION_TUPLE_MACHINE_REPRESENTATION_VTABLE
            )),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(
                PARAM_ITERATOR_INTERFACE_MACHINE_REPRESENTATION_TUPLE_MACHINE_REPRESENTATION_VTABLE
            )),
            _of: PhantomData,
        }
    }
}

impl ParamIteratorInterface<TupleMachineRepresentationMachineType> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_MACHINE_REPRESENTATION_TUPLE_MACHINE_TYPE_VTABLE)),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_MACHINE_REPRESENTATION_TUPLE_MACHINE_TYPE_VTABLE)),
            _of: PhantomData,
        }
    }
}

impl ParamIteratorInterface<TupleMachineRepresentationWriteBarrierKind> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_MACHINE_REPRESENTATION_TUPLE_WRITE_BARRIER_KIND_VTABLE)),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_MACHINE_REPRESENTATION_TUPLE_WRITE_BARRIER_KIND_VTABLE)),
            _of: PhantomData,
        }
    }
}

impl ParamIteratorInterface<TupleParameterType> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_PARAMETER_TYPE_TUPLE_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_PARAMETER_TYPE_TUPLE_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<tuple<ValueType, bool, SharedFlag>> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_VALUE_TYPE_TUPLE_BOOL_VTABLE)), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_VALUE_TYPE_TUPLE_BOOL_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<TupleValueTypeSharedFlagSharedFlagTag> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_VALUE_TYPE_TUPLE_SHARED_FLAG_VTABLE)),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_VALUE_TYPE_TUPLE_SHARED_FLAG_VTABLE)),
            _of: PhantomData,
        }
    }
}

impl ParamIteratorInterface<SharedFlag> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_SHARED_FLAG_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<FlagAndName> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_FLAG_AND_NAME_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<MachineRepresentation> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_MACHINE_REPRESENTATION_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<MachineType> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_MACHINE_TYPE_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_MICROTASK_QUEUE_TEST_CONFIG_VTABLE)),
            _of: PhantomData,
        }
    }
}

impl ParamIteratorInterface<FunctionId> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_FUNCTION_ID_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<ParameterType> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_PARAMETER_TYPE_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<ElementAccess> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_ELEMENT_ACCESS_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<WriteBarrierKind> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_WRITE_BARRIER_KIND_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<SharedOperator> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_SHARED_OPERATOR_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<js_operator_unittest::SharedOperator> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_SHARED_OPERATOR_2_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<PureOperator> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_PURE_OPERATOR_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<BinaryOperation> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_BINARY_OPERATION_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<LoadWithToInt64Extension> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_LOAD_WITH_TO_INT64_EXTENSION_VTABLE)),
            _of: PhantomData,
        }
    }
}

impl ParamIteratorInterface<MachInst2> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_MACH_INST2_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<MemoryAccess> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_MEMORY_ACCESS_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<AddOrSub128> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_ADD_OR_SUB128_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<ArchShuffle> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_ARCH_SHUFFLE_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<BoundedLoop> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_BOUNDED_LOOP_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<BoundedPartialLoop> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_BOUNDED_PARTIAL_LOOP_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<OverflowBinopOp> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_OVERFLOW_BINOP_OP_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<ShuffleWithZeroInput> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_SHUFFLE_WITH_ZERO_INPUT_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<SwizzleConstants> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_SWIZZLE_CONSTANTS_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<TestCaseData> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_TEST_CASE_DATA_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<AddressType> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_ADDRESS_TYPE_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<CompileType> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_COMPILE_TYPE_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<TrapHandlerStyle> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_TRAP_HANDLER_STYLE_VTABLE)), _of: PhantomData }
    }
}

impl ParamIteratorInterface<ValueType> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_ITERATOR_INTERFACE_VALUE_TYPE_VTABLE)), _of: PhantomData }
    }
}

/// Interface for iterating over elements provided by an implementation
/// of ParamGeneratorInterface<T>.
pub static PARAM_ITERATOR_INTERFACE_BOOL_VTABLE: rt::Const<(rt::VTable<ParamIteratorInterfaceVtable<bool>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ParamIteratorInterfaceVtable::<bool> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            base_generator: |p0| rt::pure_virtual(),
            advance: |p0| rt::pure_virtual(),
            clone: |p0| rt::pure_virtual(),
            current: |p0| rt::pure_virtual(),
            equals: |p0, p1| rt::pure_virtual(),
        },
    },));

pub static PARAM_ITERATOR_INTERFACE_I32_VTABLE: rt::Const<(rt::VTable<ParamIteratorInterfaceVtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ParamIteratorInterfaceVtable::<i32> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            base_generator: |p0| rt::pure_virtual(),
            advance: |p0| rt::pure_virtual(),
            clone: |p0| rt::pure_virtual(),
            current: |p0| rt::pure_virtual(),
            equals: |p0, p1| rt::pure_virtual(),
        },
    },));

pub static PARAM_ITERATOR_INTERFACE_PATH_VTABLE: rt::Const<(rt::VTable<ParamIteratorInterfaceVtable<path>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ParamIteratorInterfaceVtable::<path> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            base_generator: |p0| rt::pure_virtual(),
            advance: |p0| rt::pure_virtual(),
            clone: |p0| rt::pure_virtual(),
            current: |p0| rt::pure_virtual(),
            equals: |p0, p1| rt::pure_virtual(),
        },
    },));

pub static PARAM_ITERATOR_INTERFACE_BOOL_TUPLE_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<TupleBoolBool>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<TupleBoolBool> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_I32_TUPLE_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<TupleI32TestCaseData>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<TupleI32TestCaseData> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_MACHINE_REPRESENTATION_TUPLE_MACHINE_REPRESENTATION_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<TupleMachineRepresentationMachineRepresentation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<TupleMachineRepresentationMachineRepresentation> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_MACHINE_REPRESENTATION_TUPLE_MACHINE_TYPE_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<TupleMachineRepresentationMachineType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<TupleMachineRepresentationMachineType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_MACHINE_REPRESENTATION_TUPLE_WRITE_BARRIER_KIND_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<TupleMachineRepresentationWriteBarrierKind>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<TupleMachineRepresentationWriteBarrierKind> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_PARAMETER_TYPE_TUPLE_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<TupleParameterType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<TupleParameterType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_VALUE_TYPE_TUPLE_BOOL_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<tuple<ValueType, bool, SharedFlag>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<tuple<ValueType, bool, SharedFlag>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_VALUE_TYPE_TUPLE_SHARED_FLAG_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<TupleValueTypeSharedFlagSharedFlagTag>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<TupleValueTypeSharedFlagSharedFlagTag> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_SHARED_FLAG_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<SharedFlag>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<SharedFlag> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_FLAG_AND_NAME_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<FlagAndName>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<FlagAndName> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_MACHINE_REPRESENTATION_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<MachineRepresentation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<MachineRepresentation> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_MACHINE_TYPE_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<MachineType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<MachineType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_MICROTASK_QUEUE_TEST_CONFIG_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<MicrotaskQueueTestConfig> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_FUNCTION_ID_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<FunctionId>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<FunctionId> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_PARAMETER_TYPE_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<ParameterType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<ParameterType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_ELEMENT_ACCESS_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<ElementAccess>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<ElementAccess> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_WRITE_BARRIER_KIND_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<WriteBarrierKind>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<WriteBarrierKind> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_SHARED_OPERATOR_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<SharedOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<SharedOperator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_SHARED_OPERATOR_2_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<js_operator_unittest::SharedOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<js_operator_unittest::SharedOperator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_PURE_OPERATOR_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<PureOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<PureOperator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_BINARY_OPERATION_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<BinaryOperation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<BinaryOperation> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_LOAD_WITH_TO_INT64_EXTENSION_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<LoadWithToInt64Extension>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<LoadWithToInt64Extension> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_MACH_INST2_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<MachInst2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<MachInst2> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_MEMORY_ACCESS_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<MemoryAccess>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<MemoryAccess> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_ADD_OR_SUB128_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<AddOrSub128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<AddOrSub128> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_ARCH_SHUFFLE_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<ArchShuffle>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<ArchShuffle> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_BOUNDED_LOOP_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<BoundedLoop>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<BoundedLoop> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_BOUNDED_PARTIAL_LOOP_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<BoundedPartialLoop>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<BoundedPartialLoop> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_OVERFLOW_BINOP_OP_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<OverflowBinopOp>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<OverflowBinopOp> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_SHUFFLE_WITH_ZERO_INPUT_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<ShuffleWithZeroInput>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<ShuffleWithZeroInput> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_SWIZZLE_CONSTANTS_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<SwizzleConstants>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<SwizzleConstants> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_TEST_CASE_DATA_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<TestCaseData>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<TestCaseData> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_ADDRESS_TYPE_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<AddressType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<AddressType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_COMPILE_TYPE_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<CompileType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<CompileType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_TRAP_HANDLER_STYLE_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<TrapHandlerStyle>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<TrapHandlerStyle> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

pub static PARAM_ITERATOR_INTERFACE_VALUE_TYPE_VTABLE: rt::Const<(
    rt::VTable<ParamIteratorInterfaceVtable<ValueType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamIteratorInterfaceVtable::<ValueType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        current: |p0| rt::pure_virtual(),
        equals: |p0, p1| rt::pure_virtual(),
    },
},));

impl ParamIterator<i32> {
    /// ParamIterator assumes ownership of the impl_ pointer.
    #[inline]
    pub unsafe fn new_copy_i32(other: Ptr<Self>) -> Self {
        Self { impl_: UniquePtrI32ParamIteratorInterface::with_ptr((*other.impl_.arrow()).clone()), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn assign_i32(&self, other: Ptr<Self>) -> Ptr<Self> {
        if self.p() != other {
            self.impl_.reset::<(), (), (), ()>((*other.impl_.arrow()).clone());
        }
        self.p()
    }

    #[inline]
    pub unsafe fn deref_i32(&self) -> Ptr<i32> { self.impl_.arrow().current() }

    /// Prefix version of operator++.
    #[inline]
    pub unsafe fn inc_i32(&self) -> Ptr<Self> {
        self.impl_.arrow().advance();
        self.p()
    }

    #[inline]
    pub unsafe fn eq_i32(&self, other: Ptr<Self>) -> bool {
        self.impl_.get() == other.impl_.get() || self.impl_.arrow().equals(other.impl_.deref())
    }
}

impl ParamIterator<path> {
    #[inline]
    pub unsafe fn deref_path(&self) -> Ptr<path> {
        self.impl_.arrow().cast::<ValuesInIteratorRangeGeneratorIterator<path>>().current_path()
    }

    #[inline]
    pub unsafe fn inc_path(&self) -> Ptr<Self> {
        self.impl_.arrow().cast::<ValuesInIteratorRangeGeneratorIterator<path>>().advance_path();
        self.p()
    }
}

impl ParamIterator<TupleParameterType> {
    #[inline]
    pub unsafe fn inc_parameter_type(&self) -> Ptr<Self> {
        self.impl_.arrow().cast::<CartesianProductGeneratorIteratorImplI32>().advance_usize();
        self.p()
    }
}

impl ParamGeneratorInterface<bool> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_BOOL_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<i32> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_I32_VTABLE)), _of: PhantomData }
    }

    /// Generator interface definition
    #[inline(always)]
    pub unsafe fn begin(&self) -> Ptr<ParamIteratorInterface<i32>> {
        Ptr::new(((*self.p().cast::<Ptr<ParamGeneratorInterfaceVtable<i32>>>()).begin)(self.p().raw()))
    }

    #[inline(always)]
    pub unsafe fn end(&self) -> Ptr<ParamIteratorInterface<i32>> {
        Ptr::new(((*self.p().cast::<Ptr<ParamGeneratorInterfaceVtable<i32>>>()).end)(self.p().raw()))
    }
}

impl ParamGeneratorInterface<path> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_PATH_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<TupleBoolBool> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_BOOL_TUPLE_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<TupleI32TestCaseData> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_I32_TUPLE_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<TupleMachineRepresentationMachineRepresentation> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: Ptr::new(rt::table!(
                PARAM_GENERATOR_INTERFACE_MACHINE_REPRESENTATION_TUPLE_MACHINE_REPRESENTATION_VTABLE
            )),
            _of: PhantomData,
        }
    }
}

impl ParamGeneratorInterface<TupleMachineRepresentationMachineType> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_MACHINE_REPRESENTATION_TUPLE_MACHINE_TYPE_VTABLE)),
            _of: PhantomData,
        }
    }
}

impl ParamGeneratorInterface<TupleMachineRepresentationWriteBarrierKind> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: Ptr::new(rt::table!(
                PARAM_GENERATOR_INTERFACE_MACHINE_REPRESENTATION_TUPLE_WRITE_BARRIER_KIND_VTABLE
            )),
            _of: PhantomData,
        }
    }
}

impl ParamGeneratorInterface<TupleParameterType> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_PARAMETER_TYPE_TUPLE_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<tuple<ValueType, bool, SharedFlag>> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_VALUE_TYPE_TUPLE_BOOL_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<TupleValueTypeSharedFlagSharedFlagTag> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_VALUE_TYPE_TUPLE_SHARED_FLAG_VTABLE)),
            _of: PhantomData,
        }
    }
}

impl ParamGeneratorInterface<SharedFlag> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_SHARED_FLAG_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<FlagAndName> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_FLAG_AND_NAME_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<MachineRepresentation> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_MACHINE_REPRESENTATION_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<MachineType> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_MACHINE_TYPE_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_MICROTASK_QUEUE_TEST_CONFIG_VTABLE)),
            _of: PhantomData,
        }
    }
}

impl ParamGeneratorInterface<FunctionId> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_FUNCTION_ID_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<ParameterType> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_PARAMETER_TYPE_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<ElementAccess> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_ELEMENT_ACCESS_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<WriteBarrierKind> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_WRITE_BARRIER_KIND_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<SharedOperator> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_SHARED_OPERATOR_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<js_operator_unittest::SharedOperator> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_SHARED_OPERATOR_2_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<PureOperator> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_PURE_OPERATOR_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<BinaryOperation> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_BINARY_OPERATION_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<LoadWithToInt64Extension> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_LOAD_WITH_TO_INT64_EXTENSION_VTABLE)),
            _of: PhantomData,
        }
    }
}

impl ParamGeneratorInterface<MachInst2> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_MACH_INST2_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<MemoryAccess> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_MEMORY_ACCESS_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<AddOrSub128> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_ADD_OR_SUB128_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<ArchShuffle> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_ARCH_SHUFFLE_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<BoundedLoop> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_BOUNDED_LOOP_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<BoundedPartialLoop> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_BOUNDED_PARTIAL_LOOP_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<OverflowBinopOp> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_OVERFLOW_BINOP_OP_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<ShuffleWithZeroInput> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_SHUFFLE_WITH_ZERO_INPUT_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<SwizzleConstants> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_SWIZZLE_CONSTANTS_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<TestCaseData> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_TEST_CASE_DATA_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<AddressType> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_ADDRESS_TYPE_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<CompileType> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_COMPILE_TYPE_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<TrapHandlerStyle> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_TRAP_HANDLER_STYLE_VTABLE)), _of: PhantomData }
    }
}

impl ParamGeneratorInterface<ValueType> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(PARAM_GENERATOR_INTERFACE_VALUE_TYPE_VTABLE)), _of: PhantomData }
    }
}

/// ParamGeneratorInterface<T> is the binary interface to access generators
/// defined in other translation units.
pub static PARAM_GENERATOR_INTERFACE_BOOL_VTABLE: rt::Const<(rt::VTable<ParamGeneratorInterfaceVtable<bool>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ParamGeneratorInterfaceVtable::<bool> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            begin: |p0| rt::pure_virtual(),
            end: |p0| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static PARAM_GENERATOR_INTERFACE_I32_VTABLE: rt::Const<(rt::VTable<ParamGeneratorInterfaceVtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ParamGeneratorInterfaceVtable::<i32> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            begin: |p0| rt::pure_virtual(),
            end: |p0| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static PARAM_GENERATOR_INTERFACE_PATH_VTABLE: rt::Const<(rt::VTable<ParamGeneratorInterfaceVtable<path>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ParamGeneratorInterfaceVtable::<path> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            begin: |p0| rt::pure_virtual(),
            end: |p0| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static PARAM_GENERATOR_INTERFACE_BOOL_TUPLE_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<TupleBoolBool>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<TupleBoolBool> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_I32_TUPLE_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<TupleI32TestCaseData>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<TupleI32TestCaseData> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_MACHINE_REPRESENTATION_TUPLE_MACHINE_REPRESENTATION_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<TupleMachineRepresentationMachineRepresentation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<TupleMachineRepresentationMachineRepresentation> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_MACHINE_REPRESENTATION_TUPLE_MACHINE_TYPE_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<TupleMachineRepresentationMachineType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<TupleMachineRepresentationMachineType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_MACHINE_REPRESENTATION_TUPLE_WRITE_BARRIER_KIND_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<TupleMachineRepresentationWriteBarrierKind>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<TupleMachineRepresentationWriteBarrierKind> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_PARAMETER_TYPE_TUPLE_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<TupleParameterType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<TupleParameterType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_VALUE_TYPE_TUPLE_BOOL_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<tuple<ValueType, bool, SharedFlag>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<tuple<ValueType, bool, SharedFlag>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_VALUE_TYPE_TUPLE_SHARED_FLAG_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<TupleValueTypeSharedFlagSharedFlagTag>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<TupleValueTypeSharedFlagSharedFlagTag> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_SHARED_FLAG_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<SharedFlag>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<SharedFlag> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_FLAG_AND_NAME_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<FlagAndName>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<FlagAndName> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_MACHINE_REPRESENTATION_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<MachineRepresentation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<MachineRepresentation> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_MACHINE_TYPE_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<MachineType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<MachineType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_MICROTASK_QUEUE_TEST_CONFIG_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<MicrotaskQueueTestConfig> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_FUNCTION_ID_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<FunctionId>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<FunctionId> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_PARAMETER_TYPE_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<ParameterType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<ParameterType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_ELEMENT_ACCESS_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<ElementAccess>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<ElementAccess> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_WRITE_BARRIER_KIND_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<WriteBarrierKind>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<WriteBarrierKind> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_SHARED_OPERATOR_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<SharedOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<SharedOperator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_SHARED_OPERATOR_2_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<js_operator_unittest::SharedOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<js_operator_unittest::SharedOperator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_PURE_OPERATOR_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<PureOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<PureOperator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_BINARY_OPERATION_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<BinaryOperation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<BinaryOperation> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_LOAD_WITH_TO_INT64_EXTENSION_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<LoadWithToInt64Extension>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<LoadWithToInt64Extension> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_MACH_INST2_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<MachInst2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<MachInst2> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_MEMORY_ACCESS_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<MemoryAccess>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<MemoryAccess> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_ADD_OR_SUB128_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<AddOrSub128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<AddOrSub128> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_ARCH_SHUFFLE_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<ArchShuffle>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<ArchShuffle> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_BOUNDED_LOOP_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<BoundedLoop>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<BoundedLoop> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_BOUNDED_PARTIAL_LOOP_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<BoundedPartialLoop>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<BoundedPartialLoop> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_OVERFLOW_BINOP_OP_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<OverflowBinopOp>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<OverflowBinopOp> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_SHUFFLE_WITH_ZERO_INPUT_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<ShuffleWithZeroInput>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<ShuffleWithZeroInput> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_SWIZZLE_CONSTANTS_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<SwizzleConstants>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<SwizzleConstants> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_TEST_CASE_DATA_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<TestCaseData>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<TestCaseData> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_ADDRESS_TYPE_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<AddressType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<AddressType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_COMPILE_TYPE_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<CompileType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<CompileType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_TRAP_HANDLER_STYLE_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<TrapHandlerStyle>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<TrapHandlerStyle> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static PARAM_GENERATOR_INTERFACE_VALUE_TYPE_VTABLE: rt::Const<(
    rt::VTable<ParamGeneratorInterfaceVtable<ValueType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParamGeneratorInterfaceVtable::<ValueType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

impl ParamGenerator<i32> {
    #[inline]
    pub unsafe fn begin_i32(&self, ret: Ptr<ParamIterator<i32>>) { *ret.m() = ParamIterator::new(self.impl_.begin()); }

    #[inline]
    pub unsafe fn end_i32(&self, ret: Ptr<ParamIterator<i32>>) { *ret.m() = ParamIterator::new(self.impl_.end()); }
}

/// Generates values from a range of two comparable values. Can be used to
/// generate sequences of user-defined types that implement operator+() and
/// operator<().
/// This class is used in the Range() function.
/// class RangeGenerator
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RangeGenerator {
    pub base: ParamGeneratorInterface<i32>,
    pub begin: i32,
    pub end: i32,
    pub step: i32,
    /// The index for the end() iterator. All the elements in the generated
    /// sequence are indexed (0-based) to aid iterator comparison.
    pub end_index: i32,
}

rt::derives!(RangeGenerator, base: ParamGeneratorInterface<i32>);

/// class RangeGenerator::Iterator
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RangeGeneratorIterator {
    pub base_: ParamIteratorInterface<i32>,
    pub base: Ptr<ParamGeneratorInterface<i32>>,
    pub value: i32,
    pub index: i32,
    pub step: i32,
}

rt::derives!(RangeGeneratorIterator, base_: ParamIteratorInterface<i32>);

impl RangeGeneratorIterator {
    #[inline]
    pub unsafe fn new(base: Ptr<ParamGeneratorInterface<i32>>, value: i32, index: i32, step: i32) -> Self {
        let mut this = Self { base_: ParamIteratorInterface::<i32>::new(), base, value, index, step };
        this.vptr = Ptr::new(rt::table!(RANGE_GENERATOR_ITERATOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { ParamIteratorInterface::<i32>::destroy(self); }

    #[inline]
    pub unsafe fn base_generator(&self) -> Ptr<ParamGeneratorInterface<i32>> { self.base }

    #[inline]
    pub unsafe fn advance(&self) {
        self.m().value = self.value.wrapping_add(self.step);
        self.m().index = self.index.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn clone(&self) -> Ptr<ParamIteratorInterface<i32>> {
        rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new_copy(self.p())).cast()
    }

    #[inline]
    pub unsafe fn current(&self) -> Ptr<i32> { self.value.p() }

    #[inline]
    pub unsafe fn equals(&self, other: Ptr<ParamIteratorInterface<i32>>) -> bool {
        // Having the same base generator guarantees that the other
        // iterator is of the same type and we can downcast.
        if !is_true(self.base_generator() == other.base_generator()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".p(),
                    251
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition BaseGenerator() == other.BaseGenerator() failed. ".p()),
                    c"The program attempted to compare iterators ".p(),
                ),
                c"from different generators.".p(),
            )
            .shl(Some(endl_plain));
        }
        let other_index = checked_downcast_to_actual_type::<Self, _>(other).index;
        self.index == other_index
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<i32>::new(),
            base: other.base,
            value: other.value,
            index: other.index,
            step: other.step,
        };
        this.vptr = Ptr::new(rt::table!(RANGE_GENERATOR_ITERATOR_VTABLE));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RangeGeneratorIteratorVtable {
    pub destroy: unsafe fn(*mut RangeGeneratorIterator),
    pub delete: unsafe fn(*mut RangeGeneratorIterator),
    pub base_generator: unsafe fn(*const RangeGeneratorIterator) -> *const ParamGeneratorInterface<i32>,
    pub advance: unsafe fn(*mut RangeGeneratorIterator),
    pub clone: unsafe fn(*const RangeGeneratorIterator) -> *mut ParamIteratorInterface<i32>,
    pub current: unsafe fn(*const RangeGeneratorIterator) -> *const i32,
    pub equals: unsafe fn(*const RangeGeneratorIterator, *const ParamIteratorInterface<i32>) -> bool,
}

impl RangeGenerator {
    #[inline]
    pub unsafe fn new(begin: i32, end: i32, step: i32) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<i32>::new(),
            begin,
            end,
            step,
            end_index: Self::calculate_end_index(begin, end, step.p()),
        };
        this.vptr = Ptr::new(rt::table!(RANGE_GENERATOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { ParamGeneratorInterface::<i32>::destroy(self); }

    #[inline]
    pub unsafe fn begin(&self) -> Ptr<ParamIteratorInterface<i32>> {
        rt::new_at(
            rt::operator_new(size_of::<RangeGeneratorIterator>()).cast::<RangeGeneratorIterator>(),
            RangeGeneratorIterator::new(self.p().cast(), self.begin, 0, self.step),
        )
        .cast()
    }

    #[inline]
    pub unsafe fn end(&self) -> Ptr<ParamIteratorInterface<i32>> {
        rt::new_at(
            rt::operator_new(size_of::<RangeGeneratorIterator>()).cast::<RangeGeneratorIterator>(),
            RangeGeneratorIterator::new(self.p().cast(), self.end, self.end_index, self.step),
        )
        .cast()
    }

    #[inline]
    pub unsafe fn calculate_end_index(begin: i32, end: i32, step: Ptr<i32>) -> i32 {
        let mut end_index: i32 = 0;
        let mut i = begin;
        while i < end {
            end_index = end_index.wrapping_add(1);
            i = i.wrapping_add(*step);
        }
        end_index
    }
}

pub static RANGE_GENERATOR_ITERATOR_VTABLE: rt::Const<(rt::VTable<RangeGeneratorIteratorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RangeGeneratorIteratorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            base_generator: |p0| unsafe {
                let p_ = (*p0).base_generator();
                p_.raw() as *const ParamGeneratorInterface<i32>
            },
            advance: |p0| unsafe { (*p0).advance() },
            clone: |p0| unsafe {
                let p_ = (*p0).clone();
                p_.raw()
            },
            current: |p0| unsafe { (*p0).current().raw() as *const i32 },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RangeGeneratorVtable {
    pub destroy: unsafe fn(*mut RangeGenerator),
    pub delete: unsafe fn(*mut RangeGenerator),
    pub begin: unsafe fn(*const RangeGenerator) -> *mut ParamIteratorInterface<i32>,
    pub end: unsafe fn(*const RangeGenerator) -> *mut ParamIteratorInterface<i32>,
}

pub static RANGE_GENERATOR_VTABLE: rt::Const<(rt::VTable<RangeGeneratorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RangeGeneratorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
    },
},));

impl ValuesInIteratorRangeGeneratorIterator<bool, __bit_iterator<VectorBool, true>> {
    #[inline]
    pub unsafe fn new(base: Ptr<ParamGeneratorInterface<bool>>, iterator: __bit_iterator<VectorBool, true>) -> Self {
        let mut this = Self { base_: ParamIteratorInterface::<bool>::new(), base, iterator, value: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_BOOL_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_BOOL_VTABLE));
        self.value.destroy_2();
        ParamIteratorInterface::<bool>::destroy(self);
    }

    #[inline]
    pub unsafe fn advance(&self) {
        self.iterator.inc();
        self.value.reset_ptr(Ptr::null());
    }

    /// We need to use cached value referenced by iterator because *iterator
    /// can return a temporary object (and of type other then T), so just
    /// having "return &*iterator;" doesn't work.
    /// value is updated here and not in Advance() because Advance()
    /// can advance iterator beyond the end of the range, and we cannot
    /// detect that fact. The client code, on the other hand, is
    /// responsible for not calling Current() on an out-of-range iterator.
    #[inline]
    pub unsafe fn current(&self) -> Ptr<bool> {
        if self.value.get().is_null() {
            self.value.reset_ptr(rt::new_at(rt::operator_new(size_of::<bool>()).cast::<bool>(), self.iterator.deref()));
        }
        self.value.get()
    }

    #[inline]
    pub unsafe fn equals(&self, other: Ptr<ParamIteratorInterface<bool>>) -> bool {
        // Having the same base generator guarantees that the other
        // iterator is of the same type and we can downcast.
        if !is_true(self.base_generator() == other.cast::<Self>().base_generator()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".p(),
                    348
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition BaseGenerator() == other.BaseGenerator() failed. ".p()),
                    c"The program attempted to compare iterators ".p(),
                ),
                c"from different generators.".p(),
            )
            .shl(Some(endl_plain));
        }
        eq(
            self.iterator,
            checked_downcast_to_actual_type::<
                ValuesInIteratorRangeGeneratorIterator<bool, __bit_iterator<VectorBool, true>>,
                _,
            >(other)
            .iterator,
        )
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<bool>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_BOOL_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGeneratorIterator<i32> {
    #[inline]
    pub unsafe fn new(base: Ptr<ParamGeneratorInterface<i32>>, iterator: __wrap_iter<Ptr<i32>>) -> Self {
        let mut this = Self { base_: ParamIteratorInterface::<i32>::new(), base, iterator, value: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_I32_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_I32_VTABLE));
        self.value.destroy_2();
        ParamIteratorInterface::<i32>::destroy(self);
    }

    #[inline]
    pub unsafe fn equals_i32(&self, other: Ptr<ParamIteratorInterface<i32>>) -> bool {
        // Having the same base generator guarantees that the other
        // iterator is of the same type and we can downcast.
        if !is_true(self.base_generator() == other.base_generator()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".p(),
                    348
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition BaseGenerator() == other.BaseGenerator() failed. ".p()),
                    c"The program attempted to compare iterators ".p(),
                ),
                c"from different generators.".p(),
            )
            .shl(Some(endl_plain));
        }
        eq_wrap_iter(
            self.iterator,
            checked_downcast_to_actual_type::<ValuesInIteratorRangeGeneratorIterator<i32>, _>(other).iterator,
        )
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<i32>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_I32_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGeneratorIterator<path> {
    #[inline]
    pub unsafe fn new(base: Ptr<ParamGeneratorInterface<path>>, iterator: __wrap_iter<Ptr<path>>) -> Self {
        let mut this = Self { base_: ParamIteratorInterface::<path>::new(), base, iterator, value: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_PATH_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_PATH_VTABLE));
        self.value.destroy::<(), (), (), ()>();
        ParamIteratorInterface::<path>::destroy(self);
    }

    #[inline]
    pub unsafe fn advance_path(&self) {
        self.iterator.inc();
        self.value.reset::<(), (), (), ()>(Ptr::null());
    }

    #[inline]
    pub unsafe fn current_path(&self) -> Ptr<path> {
        if self.value.get().is_null() {
            self.value.reset::<(), (), (), ()>(rt::new_at(
                rt::operator_new(size_of::<path>()).cast::<path>(),
                path::new_copy(self.iterator.deref()),
            ));
        }
        self.value.get()
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<path>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_PATH_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGeneratorIterator<SharedFlag> {
    #[inline]
    pub unsafe fn new(base: Ptr<ParamGeneratorInterface<SharedFlag>>, iterator: __wrap_iter<Ptr<SharedFlag>>) -> Self {
        let mut this =
            Self { base_: ParamIteratorInterface::<SharedFlag>::new(), base, iterator, value: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_SHARED_FLAG_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_SHARED_FLAG_VTABLE));
        self.value.destroy_2();
        ParamIteratorInterface::<SharedFlag>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<SharedFlag>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_SHARED_FLAG_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGeneratorIterator<FlagAndName> {
    #[inline]
    pub unsafe fn new(
        base: Ptr<ParamGeneratorInterface<FlagAndName>>,
        iterator: __wrap_iter<Ptr<FlagAndName>>,
    ) -> Self {
        let mut this =
            Self { base_: ParamIteratorInterface::<FlagAndName>::new(), base, iterator, value: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_FLAG_AND_NAME_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_FLAG_AND_NAME_VTABLE));
        self.value.destroy_2();
        ParamIteratorInterface::<FlagAndName>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<FlagAndName>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_FLAG_AND_NAME_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGeneratorIterator<MachineRepresentation> {
    #[inline]
    pub unsafe fn new(
        base: Ptr<ParamGeneratorInterface<MachineRepresentation>>,
        iterator: __wrap_iter<Ptr<MachineRepresentation>>,
    ) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<MachineRepresentation>::new(),
            base,
            iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_MACHINE_REPRESENTATION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_MACHINE_REPRESENTATION_VTABLE));
        self.value.destroy_2();
        ParamIteratorInterface::<MachineRepresentation>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<MachineRepresentation>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_MACHINE_REPRESENTATION_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGeneratorIterator<MachineType> {
    #[inline]
    pub unsafe fn new(
        base: Ptr<ParamGeneratorInterface<MachineType>>,
        iterator: __wrap_iter<Ptr<MachineType>>,
    ) -> Self {
        let mut this =
            Self { base_: ParamIteratorInterface::<MachineType>::new(), base, iterator, value: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_MACHINE_TYPE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_MACHINE_TYPE_VTABLE));
        self.value.destroy_2();
        ParamIteratorInterface::<MachineType>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<MachineType>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_MACHINE_TYPE_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGeneratorIterator<MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new(
        base: Ptr<ParamGeneratorInterface<MicrotaskQueueTestConfig>>,
        iterator: __wrap_iter<Ptr<MicrotaskQueueTestConfig>>,
    ) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<MicrotaskQueueTestConfig>::new(),
            base,
            iterator,
            value: unique_ptr::new(),
        };
        this.vptr =
            Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_MICROTASK_QUEUE_TEST_CONFIG_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr =
            Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_MICROTASK_QUEUE_TEST_CONFIG_VTABLE));
        self.value.destroy_2();
        ParamIteratorInterface::<MicrotaskQueueTestConfig>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<MicrotaskQueueTestConfig>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr =
            Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_MICROTASK_QUEUE_TEST_CONFIG_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGeneratorIterator<FunctionId> {
    #[inline]
    pub unsafe fn new(base: Ptr<ParamGeneratorInterface<FunctionId>>, iterator: __wrap_iter<Ptr<FunctionId>>) -> Self {
        let mut this =
            Self { base_: ParamIteratorInterface::<FunctionId>::new(), base, iterator, value: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_FUNCTION_ID_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_FUNCTION_ID_VTABLE));
        self.value.destroy_2();
        ParamIteratorInterface::<FunctionId>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<FunctionId>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_FUNCTION_ID_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGeneratorIterator<ParameterType> {
    #[inline]
    pub unsafe fn new(
        base: Ptr<ParamGeneratorInterface<ParameterType>>,
        iterator: __wrap_iter<Ptr<ParameterType>>,
    ) -> Self {
        let mut this =
            Self { base_: ParamIteratorInterface::<ParameterType>::new(), base, iterator, value: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_PARAMETER_TYPE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_PARAMETER_TYPE_VTABLE));
        self.value.destroy_2();
        ParamIteratorInterface::<ParameterType>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<ParameterType>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_PARAMETER_TYPE_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGeneratorIterator<ElementAccess> {
    #[inline]
    pub unsafe fn new(
        base: Ptr<ParamGeneratorInterface<ElementAccess>>,
        iterator: __wrap_iter<Ptr<ElementAccess>>,
    ) -> Self {
        let mut this =
            Self { base_: ParamIteratorInterface::<ElementAccess>::new(), base, iterator, value: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_ELEMENT_ACCESS_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_ELEMENT_ACCESS_VTABLE));
        self.value.destroy_2();
        ParamIteratorInterface::<ElementAccess>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<ElementAccess>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_ELEMENT_ACCESS_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGeneratorIterator<WriteBarrierKind> {
    #[inline]
    pub unsafe fn new(
        base: Ptr<ParamGeneratorInterface<WriteBarrierKind>>,
        iterator: __wrap_iter<Ptr<WriteBarrierKind>>,
    ) -> Self {
        let mut this =
            Self { base_: ParamIteratorInterface::<WriteBarrierKind>::new(), base, iterator, value: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_WRITE_BARRIER_KIND_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_WRITE_BARRIER_KIND_VTABLE));
        self.value.destroy_2();
        ParamIteratorInterface::<WriteBarrierKind>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<WriteBarrierKind>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_WRITE_BARRIER_KIND_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGeneratorIterator<SharedOperator> {
    #[inline]
    pub unsafe fn new(
        base: Ptr<ParamGeneratorInterface<SharedOperator>>,
        iterator: __wrap_iter<Ptr<SharedOperator>>,
    ) -> Self {
        let mut this =
            Self { base_: ParamIteratorInterface::<SharedOperator>::new(), base, iterator, value: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_SHARED_OPERATOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_SHARED_OPERATOR_VTABLE));
        self.value.destroy_2();
        ParamIteratorInterface::<SharedOperator>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<SharedOperator>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_SHARED_OPERATOR_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGeneratorIterator<js_operator_unittest::SharedOperator> {
    #[inline]
    pub unsafe fn new(
        base: Ptr<ParamGeneratorInterface<js_operator_unittest::SharedOperator>>,
        iterator: __wrap_iter<Ptr<js_operator_unittest::SharedOperator>>,
    ) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<js_operator_unittest::SharedOperator>::new(),
            base,
            iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_SHARED_OPERATOR_2_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_SHARED_OPERATOR_2_VTABLE));
        self.value.destroy_2();
        ParamIteratorInterface::<js_operator_unittest::SharedOperator>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<js_operator_unittest::SharedOperator>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_SHARED_OPERATOR_2_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGeneratorIterator<PureOperator> {
    #[inline]
    pub unsafe fn new(
        base: Ptr<ParamGeneratorInterface<PureOperator>>,
        iterator: __wrap_iter<Ptr<PureOperator>>,
    ) -> Self {
        let mut this =
            Self { base_: ParamIteratorInterface::<PureOperator>::new(), base, iterator, value: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_PURE_OPERATOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_PURE_OPERATOR_VTABLE));
        self.value.destroy_2();
        ParamIteratorInterface::<PureOperator>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<PureOperator>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_PURE_OPERATOR_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGeneratorIterator<BinaryOperation> {
    #[inline]
    pub unsafe fn new(
        base: Ptr<ParamGeneratorInterface<BinaryOperation>>,
        iterator: __wrap_iter<Ptr<BinaryOperation>>,
    ) -> Self {
        let mut this =
            Self { base_: ParamIteratorInterface::<BinaryOperation>::new(), base, iterator, value: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_BINARY_OPERATION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_BINARY_OPERATION_VTABLE));
        self.value.destroy_2();
        ParamIteratorInterface::<BinaryOperation>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<BinaryOperation>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_BINARY_OPERATION_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGeneratorIterator<LoadWithToInt64Extension> {
    #[inline]
    pub unsafe fn new(
        base: Ptr<ParamGeneratorInterface<LoadWithToInt64Extension>>,
        iterator: __wrap_iter<Ptr<LoadWithToInt64Extension>>,
    ) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<LoadWithToInt64Extension>::new(),
            base,
            iterator,
            value: unique_ptr::new(),
        };
        this.vptr =
            Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_LOAD_WITH_TO_INT64_EXTENSION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr =
            Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_LOAD_WITH_TO_INT64_EXTENSION_VTABLE));
        self.value.destroy_2();
        ParamIteratorInterface::<LoadWithToInt64Extension>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<LoadWithToInt64Extension>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr =
            Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_LOAD_WITH_TO_INT64_EXTENSION_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGeneratorIterator<MachInst2> {
    #[inline]
    pub unsafe fn new(base: Ptr<ParamGeneratorInterface<MachInst2>>, iterator: __wrap_iter<Ptr<MachInst2>>) -> Self {
        let mut this =
            Self { base_: ParamIteratorInterface::<MachInst2>::new(), base, iterator, value: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_MACH_INST2_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_MACH_INST2_VTABLE));
        self.value.destroy_2();
        ParamIteratorInterface::<MachInst2>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<MachInst2>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_MACH_INST2_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGeneratorIterator<MemoryAccess> {
    #[inline]
    pub unsafe fn new(
        base: Ptr<ParamGeneratorInterface<MemoryAccess>>,
        iterator: __wrap_iter<Ptr<MemoryAccess>>,
    ) -> Self {
        let mut this =
            Self { base_: ParamIteratorInterface::<MemoryAccess>::new(), base, iterator, value: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_MEMORY_ACCESS_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_MEMORY_ACCESS_VTABLE));
        self.value.destroy_2();
        ParamIteratorInterface::<MemoryAccess>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<MemoryAccess>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_MEMORY_ACCESS_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGeneratorIterator<AddOrSub128> {
    #[inline]
    pub unsafe fn new(
        base: Ptr<ParamGeneratorInterface<AddOrSub128>>,
        iterator: __wrap_iter<Ptr<AddOrSub128>>,
    ) -> Self {
        let mut this =
            Self { base_: ParamIteratorInterface::<AddOrSub128>::new(), base, iterator, value: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_ADD_OR_SUB128_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_ADD_OR_SUB128_VTABLE));
        self.value.destroy_2();
        ParamIteratorInterface::<AddOrSub128>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<AddOrSub128>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_ADD_OR_SUB128_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGeneratorIterator<ArchShuffle> {
    #[inline]
    pub unsafe fn new(
        base: Ptr<ParamGeneratorInterface<ArchShuffle>>,
        iterator: __wrap_iter<Ptr<ArchShuffle>>,
    ) -> Self {
        let mut this =
            Self { base_: ParamIteratorInterface::<ArchShuffle>::new(), base, iterator, value: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_ARCH_SHUFFLE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_ARCH_SHUFFLE_VTABLE));
        self.value.destroy_2();
        ParamIteratorInterface::<ArchShuffle>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<ArchShuffle>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_ARCH_SHUFFLE_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGeneratorIterator<BoundedLoop> {
    #[inline]
    pub unsafe fn new(
        base: Ptr<ParamGeneratorInterface<BoundedLoop>>,
        iterator: __wrap_iter<Ptr<BoundedLoop>>,
    ) -> Self {
        let mut this =
            Self { base_: ParamIteratorInterface::<BoundedLoop>::new(), base, iterator, value: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_BOUNDED_LOOP_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_BOUNDED_LOOP_VTABLE));
        self.value.destroy_2();
        ParamIteratorInterface::<BoundedLoop>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<BoundedLoop>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_BOUNDED_LOOP_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGeneratorIterator<BoundedPartialLoop> {
    #[inline]
    pub unsafe fn new(
        base: Ptr<ParamGeneratorInterface<BoundedPartialLoop>>,
        iterator: __wrap_iter<Ptr<BoundedPartialLoop>>,
    ) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<BoundedPartialLoop>::new(),
            base,
            iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_BOUNDED_PARTIAL_LOOP_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_BOUNDED_PARTIAL_LOOP_VTABLE));
        self.value.destroy_2();
        ParamIteratorInterface::<BoundedPartialLoop>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<BoundedPartialLoop>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_BOUNDED_PARTIAL_LOOP_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGeneratorIterator<OverflowBinopOp> {
    #[inline]
    pub unsafe fn new(
        base: Ptr<ParamGeneratorInterface<OverflowBinopOp>>,
        iterator: __wrap_iter<Ptr<OverflowBinopOp>>,
    ) -> Self {
        let mut this =
            Self { base_: ParamIteratorInterface::<OverflowBinopOp>::new(), base, iterator, value: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_OVERFLOW_BINOP_OP_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_OVERFLOW_BINOP_OP_VTABLE));
        self.value.destroy_2();
        ParamIteratorInterface::<OverflowBinopOp>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<OverflowBinopOp>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_OVERFLOW_BINOP_OP_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGeneratorIterator<ShuffleWithZeroInput> {
    #[inline]
    pub unsafe fn new(
        base: Ptr<ParamGeneratorInterface<ShuffleWithZeroInput>>,
        iterator: __wrap_iter<Ptr<ShuffleWithZeroInput>>,
    ) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<ShuffleWithZeroInput>::new(),
            base,
            iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_SHUFFLE_WITH_ZERO_INPUT_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr =
            Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_SHUFFLE_WITH_ZERO_INPUT_VTABLE));
        self.value.destroy_2();
        ParamIteratorInterface::<ShuffleWithZeroInput>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<ShuffleWithZeroInput>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_SHUFFLE_WITH_ZERO_INPUT_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGeneratorIterator<SwizzleConstants> {
    #[inline]
    pub unsafe fn new(
        base: Ptr<ParamGeneratorInterface<SwizzleConstants>>,
        iterator: __wrap_iter<Ptr<SwizzleConstants>>,
    ) -> Self {
        let mut this =
            Self { base_: ParamIteratorInterface::<SwizzleConstants>::new(), base, iterator, value: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_SWIZZLE_CONSTANTS_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_SWIZZLE_CONSTANTS_VTABLE));
        self.value.destroy_2();
        ParamIteratorInterface::<SwizzleConstants>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<SwizzleConstants>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_SWIZZLE_CONSTANTS_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGeneratorIterator<TestCaseData> {
    #[inline]
    pub unsafe fn new(
        base: Ptr<ParamGeneratorInterface<TestCaseData>>,
        iterator: __wrap_iter<Ptr<TestCaseData>>,
    ) -> Self {
        let mut this =
            Self { base_: ParamIteratorInterface::<TestCaseData>::new(), base, iterator, value: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_TEST_CASE_DATA_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_TEST_CASE_DATA_VTABLE));
        self.value.destroy_2();
        ParamIteratorInterface::<TestCaseData>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<TestCaseData>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_TEST_CASE_DATA_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGeneratorIterator<AddressType> {
    #[inline]
    pub unsafe fn new(
        base: Ptr<ParamGeneratorInterface<AddressType>>,
        iterator: __wrap_iter<Ptr<AddressType>>,
    ) -> Self {
        let mut this =
            Self { base_: ParamIteratorInterface::<AddressType>::new(), base, iterator, value: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_ADDRESS_TYPE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_ADDRESS_TYPE_VTABLE));
        self.value.destroy_2();
        ParamIteratorInterface::<AddressType>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<AddressType>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_ADDRESS_TYPE_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGeneratorIterator<CompileType> {
    #[inline]
    pub unsafe fn new(
        base: Ptr<ParamGeneratorInterface<CompileType>>,
        iterator: __wrap_iter<Ptr<CompileType>>,
    ) -> Self {
        let mut this =
            Self { base_: ParamIteratorInterface::<CompileType>::new(), base, iterator, value: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_COMPILE_TYPE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_COMPILE_TYPE_VTABLE));
        self.value.destroy_2();
        ParamIteratorInterface::<CompileType>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<CompileType>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_COMPILE_TYPE_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGeneratorIterator<TrapHandlerStyle> {
    #[inline]
    pub unsafe fn new(
        base: Ptr<ParamGeneratorInterface<TrapHandlerStyle>>,
        iterator: __wrap_iter<Ptr<TrapHandlerStyle>>,
    ) -> Self {
        let mut this =
            Self { base_: ParamIteratorInterface::<TrapHandlerStyle>::new(), base, iterator, value: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_TRAP_HANDLER_STYLE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_TRAP_HANDLER_STYLE_VTABLE));
        self.value.destroy_2();
        ParamIteratorInterface::<TrapHandlerStyle>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<TrapHandlerStyle>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_TRAP_HANDLER_STYLE_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGeneratorIterator<ValueType> {
    #[inline]
    pub unsafe fn new(base: Ptr<ParamGeneratorInterface<ValueType>>, iterator: __wrap_iter<Ptr<ValueType>>) -> Self {
        let mut this =
            Self { base_: ParamIteratorInterface::<ValueType>::new(), base, iterator, value: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_VALUE_TYPE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_VALUE_TYPE_VTABLE));
        self.value.destroy_2();
        ParamIteratorInterface::<ValueType>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<ValueType>::new(),
            base: other.base,
            iterator: other.iterator,
            value: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_VALUE_TYPE_VTABLE));
        this
    }
}

impl ValuesInIteratorRangeGenerator<bool, VectorBool> {
    #[inline]
    pub unsafe fn construct(&self, begin: __bit_iterator<VectorBool, true>, end: __bit_iterator<VectorBool, true>) {
        *self.p().cast::<ParamGeneratorInterface<bool>>().m() = ParamGeneratorInterface::<bool>::new();
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_BOOL_VTABLE));
        self.container.construct_with_first(begin, end);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_BOOL_VTABLE));
        self.container.destroy();
        ParamGeneratorInterface::<bool>::destroy(self);
    }

    #[inline]
    pub unsafe fn begin(&self) -> Ptr<ParamIteratorInterface<bool>> {
        rt::new_at(
            rt::operator_new(
                size_of::<ValuesInIteratorRangeGeneratorIterator<bool, __bit_iterator<VectorBool, true>>>(),
            )
            .cast::<ValuesInIteratorRangeGeneratorIterator<bool, __bit_iterator<VectorBool, true>>>(),
            ValuesInIteratorRangeGeneratorIterator::<bool, __bit_iterator<VectorBool, true>>::new(
                self.p().cast(),
                self.container.begin(),
            ),
        )
        .cast()
    }

    #[inline]
    pub unsafe fn end(&self) -> Ptr<ParamIteratorInterface<bool>> {
        rt::new_at(
            rt::operator_new(
                size_of::<ValuesInIteratorRangeGeneratorIterator<bool, __bit_iterator<VectorBool, true>>>(),
            )
            .cast::<ValuesInIteratorRangeGeneratorIterator<bool, __bit_iterator<VectorBool, true>>>(),
            ValuesInIteratorRangeGeneratorIterator::<bool, __bit_iterator<VectorBool, true>>::new(
                self.p().cast(),
                self.container.end(),
            ),
        )
        .cast()
    }
}

impl ValuesInIteratorRangeGenerator<i32> {
    #[inline]
    pub unsafe fn new(begin: __wrap_iter<Ptr<i32>>, end: __wrap_iter<Ptr<i32>>) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<i32>::new(),
            container: vector::with_first_first_wrap_iter(begin, end),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_I32_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_I32_VTABLE));
        self.container.destroy();
        ParamGeneratorInterface::<i32>::destroy(self);
    }
}

impl ValuesInIteratorRangeGenerator<path> {
    #[inline]
    pub unsafe fn new(begin: __wrap_iter<Ptr<path>>, end: __wrap_iter<Ptr<path>>) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<path>::new(),
            container: vector::with_first_first_4(begin, end),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_PATH_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_PATH_VTABLE));
        self.container.destroy_2();
        ParamGeneratorInterface::<path>::destroy(self);
    }
}

impl ValuesInIteratorRangeGenerator<SharedFlag> {
    #[inline]
    pub unsafe fn new(begin: __wrap_iter<Ptr<SharedFlag>>, end: __wrap_iter<Ptr<SharedFlag>>) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<SharedFlag>::new(),
            container: vector::with_first_first_wrap_iter(begin, end),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_SHARED_FLAG_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_SHARED_FLAG_VTABLE));
        self.container.destroy();
        ParamGeneratorInterface::<SharedFlag>::destroy(self);
    }
}

impl ValuesInIteratorRangeGenerator<FlagAndName> {
    #[inline]
    pub unsafe fn new(begin: __wrap_iter<Ptr<FlagAndName>>, end: __wrap_iter<Ptr<FlagAndName>>) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<FlagAndName>::new(),
            container: vector::with_first_first_wrap_iter(begin, end),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_FLAG_AND_NAME_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_FLAG_AND_NAME_VTABLE));
        self.container.destroy();
        ParamGeneratorInterface::<FlagAndName>::destroy(self);
    }
}

impl ValuesInIteratorRangeGenerator<MachineRepresentation> {
    #[inline]
    pub unsafe fn new(begin: Ptr<MachineRepresentation>, end: Ptr<MachineRepresentation>) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<MachineRepresentation>::new(),
            container: vector::with_first_first(begin, end),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_MACHINE_REPRESENTATION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_MACHINE_REPRESENTATION_VTABLE));
        self.container.destroy();
        ParamGeneratorInterface::<MachineRepresentation>::destroy(self);
    }
}

impl ValuesInIteratorRangeGenerator<MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new(
        begin: __wrap_iter<Ptr<MicrotaskQueueTestConfig>>,
        end: __wrap_iter<Ptr<MicrotaskQueueTestConfig>>,
    ) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<MicrotaskQueueTestConfig>::new(),
            container: vector::with_first_first_wrap_iter(begin, end),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_MICROTASK_QUEUE_TEST_CONFIG_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_MICROTASK_QUEUE_TEST_CONFIG_VTABLE));
        self.container.destroy();
        ParamGeneratorInterface::<MicrotaskQueueTestConfig>::destroy(self);
    }
}

impl ValuesInIteratorRangeGenerator<FunctionId> {
    #[inline]
    pub unsafe fn new(begin: __wrap_iter<Ptr<FunctionId>>, end: __wrap_iter<Ptr<FunctionId>>) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<FunctionId>::new(),
            container: vector::with_first_first_wrap_iter(begin, end),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_FUNCTION_ID_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_FUNCTION_ID_VTABLE));
        self.container.destroy();
        ParamGeneratorInterface::<FunctionId>::destroy(self);
    }
}

impl ValuesInIteratorRangeGenerator<ParameterType> {
    #[inline]
    pub unsafe fn new(begin: Ptr<ParameterType>, end: Ptr<ParameterType>) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<ParameterType>::new(),
            container: vector::with_first_first(begin, end),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_PARAMETER_TYPE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_PARAMETER_TYPE_VTABLE));
        self.container.destroy();
        ParamGeneratorInterface::<ParameterType>::destroy(self);
    }
}

impl ValuesInIteratorRangeGenerator<ElementAccess> {
    #[inline]
    pub unsafe fn new(begin: Ptr<ElementAccess>, end: Ptr<ElementAccess>) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<ElementAccess>::new(),
            container: vector::with_first_first_ptr::<19>(begin, end),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ELEMENT_ACCESS_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ELEMENT_ACCESS_VTABLE));
        self.container.destroy();
        ParamGeneratorInterface::<ElementAccess>::destroy(self);
    }
}

impl ValuesInIteratorRangeGenerator<WriteBarrierKind> {
    #[inline]
    pub unsafe fn new(begin: __wrap_iter<Ptr<WriteBarrierKind>>, end: __wrap_iter<Ptr<WriteBarrierKind>>) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<WriteBarrierKind>::new(),
            container: vector::with_first_first_wrap_iter(begin, end),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_WRITE_BARRIER_KIND_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_WRITE_BARRIER_KIND_VTABLE));
        self.container.destroy();
        ParamGeneratorInterface::<WriteBarrierKind>::destroy(self);
    }
}

impl ValuesInIteratorRangeGenerator<SharedOperator> {
    #[inline]
    pub unsafe fn new(begin: Ptr<SharedOperator>, end: Ptr<SharedOperator>) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<SharedOperator>::new(),
            container: vector::with_first_first(begin, end),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_SHARED_OPERATOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_SHARED_OPERATOR_VTABLE));
        self.container.destroy();
        ParamGeneratorInterface::<SharedOperator>::destroy(self);
    }
}

impl ValuesInIteratorRangeGenerator<js_operator_unittest::SharedOperator> {
    #[inline]
    pub unsafe fn new(
        begin: Ptr<js_operator_unittest::SharedOperator>,
        end: Ptr<js_operator_unittest::SharedOperator>,
    ) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<js_operator_unittest::SharedOperator>::new(),
            container: vector::with_first_first_ptr::<52>(begin, end),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_SHARED_OPERATOR_2_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_SHARED_OPERATOR_2_VTABLE));
        self.container.destroy();
        ParamGeneratorInterface::<js_operator_unittest::SharedOperator>::destroy(self);
    }
}

impl ValuesInIteratorRangeGenerator<PureOperator> {
    #[inline]
    pub unsafe fn new(begin: Ptr<PureOperator>, end: Ptr<PureOperator>) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<PureOperator>::new(),
            container: vector::with_first_first_ptr::<28>(begin, end),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_PURE_OPERATOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_PURE_OPERATOR_VTABLE));
        self.container.destroy();
        ParamGeneratorInterface::<PureOperator>::destroy(self);
    }
}

impl ValuesInIteratorRangeGenerator<BinaryOperation> {
    #[inline]
    pub unsafe fn new(begin: Ptr<BinaryOperation>, end: Ptr<BinaryOperation>) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<BinaryOperation>::new(),
            container: vector::with_first_first(begin, end),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_BINARY_OPERATION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_BINARY_OPERATION_VTABLE));
        self.container.destroy();
        ParamGeneratorInterface::<BinaryOperation>::destroy(self);
    }
}

impl ValuesInIteratorRangeGenerator<LoadWithToInt64Extension> {
    #[inline]
    pub unsafe fn new(begin: Ptr<LoadWithToInt64Extension>, end: Ptr<LoadWithToInt64Extension>) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<LoadWithToInt64Extension>::new(),
            container: vector::with_first_first(begin, end),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_LOAD_WITH_TO_INT64_EXTENSION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_LOAD_WITH_TO_INT64_EXTENSION_VTABLE));
        self.container.destroy();
        ParamGeneratorInterface::<LoadWithToInt64Extension>::destroy(self);
    }
}

impl ValuesInIteratorRangeGenerator<MachInst2> {
    #[inline]
    pub unsafe fn new(begin: Ptr<MachInst2>, end: Ptr<MachInst2>) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<MachInst2>::new(),
            container: vector::with_first_first_ptr::<22>(begin, end),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_MACH_INST2_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_MACH_INST2_VTABLE));
        self.container.destroy();
        ParamGeneratorInterface::<MachInst2>::destroy(self);
    }
}

impl ValuesInIteratorRangeGenerator<MemoryAccess> {
    #[inline]
    pub unsafe fn new(begin: Ptr<MemoryAccess>, end: Ptr<MemoryAccess>) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<MemoryAccess>::new(),
            container: vector::with_first_first(begin, end),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_MEMORY_ACCESS_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_MEMORY_ACCESS_VTABLE));
        self.container.destroy();
        ParamGeneratorInterface::<MemoryAccess>::destroy(self);
    }
}

impl ValuesInIteratorRangeGenerator<AddOrSub128> {
    #[inline]
    pub unsafe fn new(begin: Ptr<AddOrSub128>, end: Ptr<AddOrSub128>) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<AddOrSub128>::new(),
            container: vector::with_first_first(begin, end),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ADD_OR_SUB128_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ADD_OR_SUB128_VTABLE));
        self.container.destroy();
        ParamGeneratorInterface::<AddOrSub128>::destroy(self);
    }
}

impl ValuesInIteratorRangeGenerator<ArchShuffle> {
    #[inline]
    pub unsafe fn new(begin: Ptr<ArchShuffle>, end: Ptr<ArchShuffle>) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<ArchShuffle>::new(),
            container: vector::with_first_first(begin, end),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ARCH_SHUFFLE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ARCH_SHUFFLE_VTABLE));
        self.container.destroy();
        ParamGeneratorInterface::<ArchShuffle>::destroy(self);
    }
}

impl ValuesInIteratorRangeGenerator<BoundedLoop> {
    #[inline]
    pub unsafe fn new(begin: Ptr<BoundedLoop>, end: Ptr<BoundedLoop>) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<BoundedLoop>::new(),
            container: vector::with_first_first_ptr::<36>(begin, end),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_BOUNDED_LOOP_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_BOUNDED_LOOP_VTABLE));
        self.container.destroy();
        ParamGeneratorInterface::<BoundedLoop>::destroy(self);
    }
}

impl ValuesInIteratorRangeGenerator<BoundedPartialLoop> {
    #[inline]
    pub unsafe fn new(begin: Ptr<BoundedPartialLoop>, end: Ptr<BoundedPartialLoop>) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<BoundedPartialLoop>::new(),
            container: vector::with_first_first(begin, end),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_BOUNDED_PARTIAL_LOOP_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_BOUNDED_PARTIAL_LOOP_VTABLE));
        self.container.destroy();
        ParamGeneratorInterface::<BoundedPartialLoop>::destroy(self);
    }
}

impl ValuesInIteratorRangeGenerator<OverflowBinopOp> {
    #[inline]
    pub unsafe fn new(begin: Ptr<OverflowBinopOp>, end: Ptr<OverflowBinopOp>) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<OverflowBinopOp>::new(),
            container: vector::with_first_first(begin, end),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_OVERFLOW_BINOP_OP_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_OVERFLOW_BINOP_OP_VTABLE));
        self.container.destroy();
        ParamGeneratorInterface::<OverflowBinopOp>::destroy(self);
    }
}

impl ValuesInIteratorRangeGenerator<ShuffleWithZeroInput> {
    #[inline]
    pub unsafe fn new(begin: Ptr<ShuffleWithZeroInput>, end: Ptr<ShuffleWithZeroInput>) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<ShuffleWithZeroInput>::new(),
            container: vector::with_first_first(begin, end),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_SHUFFLE_WITH_ZERO_INPUT_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_SHUFFLE_WITH_ZERO_INPUT_VTABLE));
        self.container.destroy();
        ParamGeneratorInterface::<ShuffleWithZeroInput>::destroy(self);
    }
}

impl ValuesInIteratorRangeGenerator<SwizzleConstants> {
    #[inline]
    pub unsafe fn new(begin: Ptr<SwizzleConstants>, end: Ptr<SwizzleConstants>) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<SwizzleConstants>::new(),
            container: vector::with_first_first(begin, end),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_SWIZZLE_CONSTANTS_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_SWIZZLE_CONSTANTS_VTABLE));
        self.container.destroy();
        ParamGeneratorInterface::<SwizzleConstants>::destroy(self);
    }
}

impl ValuesInIteratorRangeGenerator<TestCaseData> {
    #[inline]
    pub unsafe fn new(begin: Ptr<TestCaseData>, end: Ptr<TestCaseData>) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<TestCaseData>::new(),
            container: vector::with_first_first_4(begin, end),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_TEST_CASE_DATA_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_TEST_CASE_DATA_VTABLE));
        self.container.destroy();
        ParamGeneratorInterface::<TestCaseData>::destroy(self);
    }
}

impl ValuesInIteratorRangeGenerator<AddressType> {
    #[inline]
    pub unsafe fn new(begin: __wrap_iter<Ptr<AddressType>>, end: __wrap_iter<Ptr<AddressType>>) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<AddressType>::new(),
            container: vector::with_first_first_wrap_iter(begin, end),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ADDRESS_TYPE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_ADDRESS_TYPE_VTABLE));
        self.container.destroy();
        ParamGeneratorInterface::<AddressType>::destroy(self);
    }
}

impl ValuesInIteratorRangeGenerator<CompileType> {
    #[inline]
    pub unsafe fn new(begin: __wrap_iter<Ptr<CompileType>>, end: __wrap_iter<Ptr<CompileType>>) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<CompileType>::new(),
            container: vector::with_first_first_wrap_iter(begin, end),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_COMPILE_TYPE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_COMPILE_TYPE_VTABLE));
        self.container.destroy();
        ParamGeneratorInterface::<CompileType>::destroy(self);
    }
}

impl ValuesInIteratorRangeGenerator<TrapHandlerStyle> {
    #[inline]
    pub unsafe fn new(begin: __wrap_iter<Ptr<TrapHandlerStyle>>, end: __wrap_iter<Ptr<TrapHandlerStyle>>) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<TrapHandlerStyle>::new(),
            container: vector::with_first_first_wrap_iter(begin, end),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_TRAP_HANDLER_STYLE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_TRAP_HANDLER_STYLE_VTABLE));
        self.container.destroy();
        ParamGeneratorInterface::<TrapHandlerStyle>::destroy(self);
    }
}

impl ValuesInIteratorRangeGenerator<ValueType> {
    #[inline]
    pub unsafe fn new(begin: __wrap_iter<Ptr<ValueType>>, end: __wrap_iter<Ptr<ValueType>>) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<ValueType>::new(),
            container: vector::with_first_first_wrap_iter(begin, end),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_VALUE_TYPE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_VALUE_TYPE_VTABLE));
        self.container.destroy();
        ParamGeneratorInterface::<ValueType>::destroy(self);
    }
}

impl ValuesInIteratorRangeGenerator<MachineType> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_MACHINE_TYPE_VTABLE));
        self.container.destroy();
        ParamGeneratorInterface::<MachineType>::destroy(self);
    }
}

/// class ValuesInIteratorRangeGenerator::Iterator
pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_BOOL_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<bool, __bit_iterator<VectorBool, true>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<bool, __bit_iterator<VectorBool, true>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<bool>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe { (*p0).current().raw() as *const bool },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_I32_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<i32, __wrap_iter<Ptr<i32>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<i32>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe { (*p0).current().raw() as *const i32 },
        equals: |p0, p1| unsafe { (*p0).equals_i32(Ptr::new(p1)) },
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_PATH_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<path>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<path, __wrap_iter<Ptr<path>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<path>
        },
        advance: |p0| unsafe { (*p0).advance_path() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe {
            let p_ = (*p0).current_path();
            p_.raw() as *const path
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_SHARED_FLAG_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<SharedFlag>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<SharedFlag, __wrap_iter<Ptr<SharedFlag>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<SharedFlag>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe {
            let p_ = (*p0).current();
            p_.raw() as *const SharedFlag
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_FLAG_AND_NAME_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<FlagAndName>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<FlagAndName, __wrap_iter<Ptr<FlagAndName>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<FlagAndName>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe {
            let p_ = (*p0).current();
            p_.raw() as *const FlagAndName
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_MACHINE_REPRESENTATION_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<MachineRepresentation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<
        MachineRepresentation,
        __wrap_iter<Ptr<MachineRepresentation>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<MachineRepresentation>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe { (*p0).current().raw() as *const MachineRepresentation },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_MACHINE_TYPE_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<MachineType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<MachineType, __wrap_iter<Ptr<MachineType>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<MachineType>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe {
            let p_ = (*p0).current();
            p_.raw() as *const MachineType
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_MICROTASK_QUEUE_TEST_CONFIG_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<
        MicrotaskQueueTestConfig,
        __wrap_iter<Ptr<MicrotaskQueueTestConfig>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<MicrotaskQueueTestConfig>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe {
            let p_ = (*p0).current();
            p_.raw() as *const MicrotaskQueueTestConfig
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_FUNCTION_ID_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<FunctionId>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<FunctionId, __wrap_iter<Ptr<FunctionId>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<FunctionId>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe { (*p0).current().raw() as *const FunctionId },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_PARAMETER_TYPE_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<ParameterType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<ParameterType, __wrap_iter<Ptr<ParameterType>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<ParameterType>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe { (*p0).current().raw() as *const ParameterType },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_ELEMENT_ACCESS_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<ElementAccess>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<ElementAccess, __wrap_iter<Ptr<ElementAccess>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<ElementAccess>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe {
            let p_ = (*p0).current();
            p_.raw() as *const ElementAccess
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_WRITE_BARRIER_KIND_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<WriteBarrierKind>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<WriteBarrierKind, __wrap_iter<Ptr<WriteBarrierKind>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<WriteBarrierKind>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe { (*p0).current().raw() as *const WriteBarrierKind },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_SHARED_OPERATOR_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<SharedOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<SharedOperator, __wrap_iter<Ptr<SharedOperator>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<SharedOperator>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe {
            let p_ = (*p0).current();
            p_.raw() as *const SharedOperator
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_SHARED_OPERATOR_2_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<js_operator_unittest::SharedOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<
        js_operator_unittest::SharedOperator,
        __wrap_iter<Ptr<js_operator_unittest::SharedOperator>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<js_operator_unittest::SharedOperator>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe {
            let p_ = (*p0).current();
            p_.raw() as *const js_operator_unittest::SharedOperator
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_PURE_OPERATOR_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<PureOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<PureOperator, __wrap_iter<Ptr<PureOperator>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<PureOperator>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe {
            let p_ = (*p0).current();
            p_.raw() as *const PureOperator
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_BINARY_OPERATION_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<BinaryOperation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<BinaryOperation, __wrap_iter<Ptr<BinaryOperation>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<BinaryOperation>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe {
            let p_ = (*p0).current();
            p_.raw() as *const BinaryOperation
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_LOAD_WITH_TO_INT64_EXTENSION_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<LoadWithToInt64Extension>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<
        LoadWithToInt64Extension,
        __wrap_iter<Ptr<LoadWithToInt64Extension>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<LoadWithToInt64Extension>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe {
            let p_ = (*p0).current();
            p_.raw() as *const LoadWithToInt64Extension
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_MACH_INST2_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<MachInst2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<MachInst2, __wrap_iter<Ptr<MachInst2>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<MachInst2>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe {
            let p_ = (*p0).current();
            p_.raw() as *const MachInst2
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_MEMORY_ACCESS_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<MemoryAccess>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<MemoryAccess, __wrap_iter<Ptr<MemoryAccess>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<MemoryAccess>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe {
            let p_ = (*p0).current();
            p_.raw() as *const MemoryAccess
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_ADD_OR_SUB128_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<AddOrSub128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<AddOrSub128, __wrap_iter<Ptr<AddOrSub128>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<AddOrSub128>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe {
            let p_ = (*p0).current();
            p_.raw() as *const AddOrSub128
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_ARCH_SHUFFLE_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<ArchShuffle>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<ArchShuffle, __wrap_iter<Ptr<ArchShuffle>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<ArchShuffle>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe {
            let p_ = (*p0).current();
            p_.raw() as *const ArchShuffle
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_BOUNDED_LOOP_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<BoundedLoop>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<BoundedLoop, __wrap_iter<Ptr<BoundedLoop>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<BoundedLoop>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe {
            let p_ = (*p0).current();
            p_.raw() as *const BoundedLoop
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_BOUNDED_PARTIAL_LOOP_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<BoundedPartialLoop>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<BoundedPartialLoop, __wrap_iter<Ptr<BoundedPartialLoop>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<BoundedPartialLoop>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe {
            let p_ = (*p0).current();
            p_.raw() as *const BoundedPartialLoop
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_OVERFLOW_BINOP_OP_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<OverflowBinopOp>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<OverflowBinopOp, __wrap_iter<Ptr<OverflowBinopOp>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<OverflowBinopOp>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe {
            let p_ = (*p0).current();
            p_.raw() as *const OverflowBinopOp
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_SHUFFLE_WITH_ZERO_INPUT_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<ShuffleWithZeroInput>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<ShuffleWithZeroInput, __wrap_iter<Ptr<ShuffleWithZeroInput>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<ShuffleWithZeroInput>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe {
            let p_ = (*p0).current();
            p_.raw() as *const ShuffleWithZeroInput
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_SWIZZLE_CONSTANTS_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<SwizzleConstants>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<SwizzleConstants, __wrap_iter<Ptr<SwizzleConstants>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<SwizzleConstants>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe {
            let p_ = (*p0).current();
            p_.raw() as *const SwizzleConstants
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_TEST_CASE_DATA_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<TestCaseData>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<TestCaseData, __wrap_iter<Ptr<TestCaseData>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<TestCaseData>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe {
            let p_ = (*p0).current();
            p_.raw() as *const TestCaseData
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_ADDRESS_TYPE_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<AddressType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<AddressType, __wrap_iter<Ptr<AddressType>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<AddressType>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe { (*p0).current().raw() as *const AddressType },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_COMPILE_TYPE_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<CompileType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<CompileType, __wrap_iter<Ptr<CompileType>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<CompileType>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe { (*p0).current().raw() as *const CompileType },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_TRAP_HANDLER_STYLE_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<TrapHandlerStyle>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<TrapHandlerStyle, __wrap_iter<Ptr<TrapHandlerStyle>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<TrapHandlerStyle>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe { (*p0).current().raw() as *const TrapHandlerStyle },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ITERATOR_VALUE_TYPE_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorIteratorVtable<ValueType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorIteratorVtable::<ValueType, __wrap_iter<Ptr<ValueType>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<ValueType>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe {
            let p_ = (*p0).current();
            p_.raw() as *const ValueType
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

/// Generates values from a pair of STL-style iterators. Used in the
/// ValuesIn() function. The elements are copied from the source range
/// since the source can be located on the stack, and the generator
/// is likely to persist beyond that stack frame.
/// class ValuesInIteratorRangeGenerator
pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_BOOL_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<bool, VectorBool>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<bool, VectorBool> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_I32_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<i32, vector<i32, allocator<i32>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_PATH_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<path>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<path, vector<path, allocator<path>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_SHARED_FLAG_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<SharedFlag>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<SharedFlag, vector<SharedFlag, allocator<SharedFlag>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_FLAG_AND_NAME_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<FlagAndName>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<FlagAndName, vector<FlagAndName, allocator<FlagAndName>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_MACHINE_REPRESENTATION_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<MachineRepresentation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<
        MachineRepresentation,
        vector<MachineRepresentation, allocator<MachineRepresentation>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_MACHINE_TYPE_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<MachineType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<MachineType, vector<MachineType, allocator<MachineType>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_MICROTASK_QUEUE_TEST_CONFIG_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<
        MicrotaskQueueTestConfig,
        vector<MicrotaskQueueTestConfig, allocator<MicrotaskQueueTestConfig>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_FUNCTION_ID_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<FunctionId>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<FunctionId, vector<FunctionId, allocator<FunctionId>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_PARAMETER_TYPE_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<ParameterType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<ParameterType, vector<ParameterType, allocator<ParameterType>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ELEMENT_ACCESS_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<ElementAccess>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<ElementAccess, vector<ElementAccess, allocator<ElementAccess>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_WRITE_BARRIER_KIND_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<WriteBarrierKind>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<
        WriteBarrierKind,
        vector<WriteBarrierKind, allocator<WriteBarrierKind>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_SHARED_OPERATOR_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<SharedOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<SharedOperator, vector<SharedOperator, allocator<SharedOperator>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_SHARED_OPERATOR_2_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<js_operator_unittest::SharedOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<
        js_operator_unittest::SharedOperator,
        vector<js_operator_unittest::SharedOperator, allocator<js_operator_unittest::SharedOperator>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_PURE_OPERATOR_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<PureOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<PureOperator, vector<PureOperator, allocator<PureOperator>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_BINARY_OPERATION_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<BinaryOperation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<BinaryOperation, vector<BinaryOperation, allocator<BinaryOperation>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_LOAD_WITH_TO_INT64_EXTENSION_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<LoadWithToInt64Extension>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<
        LoadWithToInt64Extension,
        vector<LoadWithToInt64Extension, allocator<LoadWithToInt64Extension>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_MACH_INST2_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<MachInst2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<MachInst2, vector<MachInst2, allocator<MachInst2>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_MEMORY_ACCESS_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<MemoryAccess>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<MemoryAccess, vector<MemoryAccess, allocator<MemoryAccess>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ADD_OR_SUB128_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<AddOrSub128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<AddOrSub128, vector<AddOrSub128, allocator<AddOrSub128>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ARCH_SHUFFLE_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<ArchShuffle>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<ArchShuffle, vector<ArchShuffle, allocator<ArchShuffle>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_BOUNDED_LOOP_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<BoundedLoop>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<BoundedLoop, vector<BoundedLoop, allocator<BoundedLoop>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_BOUNDED_PARTIAL_LOOP_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<BoundedPartialLoop>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<
        BoundedPartialLoop,
        vector<BoundedPartialLoop, allocator<BoundedPartialLoop>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_OVERFLOW_BINOP_OP_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<OverflowBinopOp>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<OverflowBinopOp, vector<OverflowBinopOp, allocator<OverflowBinopOp>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_SHUFFLE_WITH_ZERO_INPUT_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<ShuffleWithZeroInput>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<
        ShuffleWithZeroInput,
        vector<ShuffleWithZeroInput, allocator<ShuffleWithZeroInput>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_SWIZZLE_CONSTANTS_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<SwizzleConstants>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<
        SwizzleConstants,
        vector<SwizzleConstants, allocator<SwizzleConstants>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_TEST_CASE_DATA_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<TestCaseData>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<TestCaseData, vector<TestCaseData, allocator<TestCaseData>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_ADDRESS_TYPE_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<AddressType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<AddressType, vector<AddressType, allocator<AddressType>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_COMPILE_TYPE_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<CompileType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<CompileType, vector<CompileType, allocator<CompileType>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_TRAP_HANDLER_STYLE_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<TrapHandlerStyle>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<
        TrapHandlerStyle,
        vector<TrapHandlerStyle, allocator<TrapHandlerStyle>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static VALUES_IN_ITERATOR_RANGE_GENERATOR_VALUE_TYPE_VTABLE: rt::Const<(
    rt::VTable<ValuesInIteratorRangeGeneratorVtable<ValueType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValuesInIteratorRangeGeneratorVtable::<ValueType, vector<ValueType, allocator<ValueType>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

impl ParameterizedTestFactory<BytecodeGeneratorTestCompilationMatchesExpectationTest, path> {
    #[inline]
    pub unsafe fn destroy_bytecode_generator_test_compilation_matches_expectation_test(&self) {
        self.m().vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_BYTECODE_GENERATOR_TEST_COMPILATION_MATCHES_EXPECTATION_TEST_VTABLE
        ));
        self.parameter.destroy();
        TestFactoryBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(parameter: Ptr<path>) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter: path::new_copy(parameter), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_BYTECODE_GENERATOR_TEST_COMPILATION_MATCHES_EXPECTATION_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<path>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<BytecodeGeneratorTestCompilationMatchesExpectationTest>())
            .cast::<BytecodeGeneratorTestCompilationMatchesExpectationTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<BytecodeGeneratorTestExpectationNonEmptyTest, path> {
    #[inline]
    pub unsafe fn destroy_bytecode_generator_test_expectation_non_empty_test(&self) {
        self.m().vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_BYTECODE_GENERATOR_TEST_EXPECTATION_NON_EMPTY_TEST_VTABLE));
        self.parameter.destroy();
        TestFactoryBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(parameter: Ptr<path>) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter: path::new_copy(parameter), _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_BYTECODE_GENERATOR_TEST_EXPECTATION_NON_EMPTY_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<path>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<BytecodeGeneratorTestExpectationNonEmptyTest>())
            .cast::<BytecodeGeneratorTestExpectationNonEmptyTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest, i32> {
    #[inline]
    pub unsafe fn new(parameter: i32) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_BOOLEAN_RETURNS_FALSE_OR_TRUE_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<i32>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest>())
            .cast::<RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test, i32> {
    #[inline]
    pub unsafe fn new(parameter: i32) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_DOUBLE_RETURNS_VALUE_BETWEEN0_AND1_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<i32>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test>())
            .cast::<RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<RandomNumberGeneratorTestNextIntWithMaxValueTest, i32> {
    #[inline]
    pub unsafe fn new(parameter: i32) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_INT_WITH_MAX_VALUE_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<i32>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<RandomNumberGeneratorTestNextIntWithMaxValueTest>())
            .cast::<RandomNumberGeneratorTestNextIntWithMaxValueTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<RandomNumberGeneratorTestNextSample0Test, i32> {
    #[inline]
    pub unsafe fn new(parameter: i32) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE0_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<i32>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<RandomNumberGeneratorTestNextSample0Test>())
            .cast::<RandomNumberGeneratorTestNextSample0Test>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<RandomNumberGeneratorTestNextSample1Test, i32> {
    #[inline]
    pub unsafe fn new(parameter: i32) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE1_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<i32>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<RandomNumberGeneratorTestNextSample1Test>())
            .cast::<RandomNumberGeneratorTestNextSample1Test>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<RandomNumberGeneratorTestNextSampleHalfTest, i32> {
    #[inline]
    pub unsafe fn new(parameter: i32) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_HALF_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<i32>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<RandomNumberGeneratorTestNextSampleHalfTest>())
            .cast::<RandomNumberGeneratorTestNextSampleHalfTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<RandomNumberGeneratorTestNextSampleLessThanHalfTest, i32> {
    #[inline]
    pub unsafe fn new(parameter: i32) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_LESS_THAN_HALF_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<i32>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<RandomNumberGeneratorTestNextSampleLessThanHalfTest>())
            .cast::<RandomNumberGeneratorTestNextSampleLessThanHalfTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<RandomNumberGeneratorTestNextSampleMaxTest, i32> {
    #[inline]
    pub unsafe fn new(parameter: i32) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_MAX_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<i32>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<RandomNumberGeneratorTestNextSampleMaxTest>())
            .cast::<RandomNumberGeneratorTestNextSampleMaxTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<RandomNumberGeneratorTestNextSampleMoreThanHalfTest, i32> {
    #[inline]
    pub unsafe fn new(parameter: i32) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_MORE_THAN_HALF_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<i32>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<RandomNumberGeneratorTestNextSampleMoreThanHalfTest>())
            .cast::<RandomNumberGeneratorTestNextSampleMoreThanHalfTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<RandomNumberGeneratorTestNextSampleSlow0Test, i32> {
    #[inline]
    pub unsafe fn new(parameter: i32) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW0_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<i32>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<RandomNumberGeneratorTestNextSampleSlow0Test>())
            .cast::<RandomNumberGeneratorTestNextSampleSlow0Test>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<RandomNumberGeneratorTestNextSampleSlow1Test, i32> {
    #[inline]
    pub unsafe fn new(parameter: i32) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW1_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<i32>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<RandomNumberGeneratorTestNextSampleSlow1Test>())
            .cast::<RandomNumberGeneratorTestNextSampleSlow1Test>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test, i32> {
    #[inline]
    pub unsafe fn new(parameter: i32) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_MAX1_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<i32>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test>())
            .cast::<RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test, i32> {
    #[inline]
    pub unsafe fn new(parameter: i32) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_MAX2_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<i32>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test>())
            .cast::<RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<RandomNumberGeneratorTestNextSampleSlowExcludedTest, i32> {
    #[inline]
    pub unsafe fn new(parameter: i32) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<i32>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<RandomNumberGeneratorTestNextSampleSlowExcludedTest>())
            .cast::<RandomNumberGeneratorTestNextSampleSlowExcludedTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<RandomNumberGeneratorTestNextSampleSlowHalfTest, i32> {
    #[inline]
    pub unsafe fn new(parameter: i32) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_HALF_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<i32>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<RandomNumberGeneratorTestNextSampleSlowHalfTest>())
            .cast::<RandomNumberGeneratorTestNextSampleSlowHalfTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest, i32> {
    #[inline]
    pub unsafe fn new(parameter: i32) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_LESS_THAN_HALF_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<i32>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest>())
            .cast::<RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<RandomNumberGeneratorTestNextSampleSlowMaxTest, i32> {
    #[inline]
    pub unsafe fn new(parameter: i32) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_MAX_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<i32>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<RandomNumberGeneratorTestNextSampleSlowMaxTest>())
            .cast::<RandomNumberGeneratorTestNextSampleSlowMaxTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest, i32> {
    #[inline]
    pub unsafe fn new(parameter: i32) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_MORE_THAN_HALF_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<i32>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest>())
            .cast::<RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest, FunctionId> {
    #[inline]
    pub unsafe fn new(parameter: FunctionId) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_BYTECODE_VERIFIER_FORBIDDEN_RUNTIME_FUNCTION_TEST_BASIC_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<FunctionId>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest>())
            .cast::<BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest, FlagAndName> {
    #[inline]
    pub unsafe fn new(parameter: FlagAndName) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_EXPERIMENTAL_FLAG_IMPLICATION_TEST_TEST_EXPERIMENTAL_NOT_ENABLED_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<FlagAndName>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest>())
            .cast::<ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest, FlagAndName> {
    #[inline]
    pub unsafe fn new(parameter: FlagAndName) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_EXPERIMENTAL_FLAG_IMPLICATION_TEST_TEST_UNSAFE_NOT_ENABLED_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<FlagAndName>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest>())
            .cast::<ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<MicrotaskQueueTestBufferGrowthTest, MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new(parameter: MicrotaskQueueTestConfig) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_MICROTASK_QUEUE_TEST_BUFFER_GROWTH_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<MicrotaskQueueTestConfig>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<MicrotaskQueueTestBufferGrowthTest>())
            .cast::<MicrotaskQueueTestBufferGrowthTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<MicrotaskQueueTestDetachGlobalChainTest, MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new(parameter: MicrotaskQueueTestConfig) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_CHAIN_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<MicrotaskQueueTestConfig>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<MicrotaskQueueTestDetachGlobalChainTest>())
            .cast::<MicrotaskQueueTestDetachGlobalChainTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<MicrotaskQueueTestDetachGlobalEnqueueTest, MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new(parameter: MicrotaskQueueTestConfig) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_ENQUEUE_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<MicrotaskQueueTestConfig>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<MicrotaskQueueTestDetachGlobalEnqueueTest>())
            .cast::<MicrotaskQueueTestDetachGlobalEnqueueTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<MicrotaskQueueTestDetachGlobalHandlerContextTest, MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new(parameter: MicrotaskQueueTestConfig) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_HANDLER_CONTEXT_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<MicrotaskQueueTestConfig>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<MicrotaskQueueTestDetachGlobalHandlerContextTest>())
            .cast::<MicrotaskQueueTestDetachGlobalHandlerContextTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<MicrotaskQueueTestDetachGlobalInactiveHandlerTest, MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new(parameter: MicrotaskQueueTestConfig) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_INACTIVE_HANDLER_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<MicrotaskQueueTestConfig>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<MicrotaskQueueTestDetachGlobalInactiveHandlerTest>())
            .cast::<MicrotaskQueueTestDetachGlobalInactiveHandlerTest>();
        p.construct();
        p.cast()
    }
}

impl
    ParameterizedTestFactory<MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest, MicrotaskQueueTestConfig>
{
    #[inline]
    pub unsafe fn new(parameter: MicrotaskQueueTestConfig) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_PROMISE_RESOLVE_THENABLE_JOB_TASK_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<MicrotaskQueueTestConfig>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest>())
            .cast::<MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest, MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new(parameter: MicrotaskQueueTestConfig) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RESOLVE_THENABLE_FOREIGN_THEN_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<MicrotaskQueueTestConfig>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest>())
            .cast::<MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest, MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new(parameter: MicrotaskQueueTestConfig) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RESOLVE_THENABLE_NATIVE_THEN_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<MicrotaskQueueTestConfig>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest>())
            .cast::<MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<MicrotaskQueueTestDetachGlobalRunTest, MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new(parameter: MicrotaskQueueTestConfig) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RUN_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<MicrotaskQueueTestConfig>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<MicrotaskQueueTestDetachGlobalRunTest>())
            .cast::<MicrotaskQueueTestDetachGlobalRunTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<MicrotaskQueueTestEnqueueAndRunTest, MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new(parameter: MicrotaskQueueTestConfig) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_MICROTASK_QUEUE_TEST_ENQUEUE_AND_RUN_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<MicrotaskQueueTestConfig>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<MicrotaskQueueTestEnqueueAndRunTest>())
            .cast::<MicrotaskQueueTestEnqueueAndRunTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<MicrotaskQueueTestMicrotasksScopeTest, MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new(parameter: MicrotaskQueueTestConfig) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_MICROTASK_QUEUE_TEST_MICROTASKS_SCOPE_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<MicrotaskQueueTestConfig>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<MicrotaskQueueTestMicrotasksScopeTest>())
            .cast::<MicrotaskQueueTestMicrotasksScopeTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<MicrotaskQueueTestPromiseHandlerContextTest, MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new(parameter: MicrotaskQueueTestConfig) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_MICROTASK_QUEUE_TEST_PROMISE_HANDLER_CONTEXT_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<MicrotaskQueueTestConfig>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<MicrotaskQueueTestPromiseHandlerContextTest>())
            .cast::<MicrotaskQueueTestPromiseHandlerContextTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<MicrotaskQueueTestSetMicrotasksPolicyTest, MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new(parameter: MicrotaskQueueTestConfig) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_MICROTASK_QUEUE_TEST_SET_MICROTASKS_POLICY_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<MicrotaskQueueTestConfig>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<MicrotaskQueueTestSetMicrotasksPolicyTest>())
            .cast::<MicrotaskQueueTestSetMicrotasksPolicyTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<MicrotaskQueueTestVisitRootTest, MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new(parameter: MicrotaskQueueTestConfig) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_MICROTASK_QUEUE_TEST_VISIT_ROOT_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<MicrotaskQueueTestConfig>::set_param(self.parameter.p());
        let p =
            rt::operator_new(size_of::<MicrotaskQueueTestVisitRootTest>()).cast::<MicrotaskQueueTestVisitRootTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<SlotConstraintTestSlotConstraintTest, TupleParameterType> {
    #[inline]
    pub unsafe fn new(parameter: TupleParameterType) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_SLOT_CONSTRAINT_TEST_SLOT_CONSTRAINT_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<TupleParameterType>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<SlotConstraintTestSlotConstraintTest>())
            .cast::<SlotConstraintTestSlotConstraintTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<CommonSharedOperatorTestInstancesAreGloballySharedTest, SharedOperator> {
    #[inline]
    pub unsafe fn new(parameter: SharedOperator) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_COMMON_SHARED_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<SharedOperator>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<CommonSharedOperatorTestInstancesAreGloballySharedTest>())
            .cast::<CommonSharedOperatorTestInstancesAreGloballySharedTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<CommonSharedOperatorTestNumberOfInputsAndOutputsTest, SharedOperator> {
    #[inline]
    pub unsafe fn new(parameter: SharedOperator) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_COMMON_SHARED_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<SharedOperator>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<CommonSharedOperatorTestNumberOfInputsAndOutputsTest>())
            .cast::<CommonSharedOperatorTestNumberOfInputsAndOutputsTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<CommonSharedOperatorTestOpcodeIsCorrectTest, SharedOperator> {
    #[inline]
    pub unsafe fn new(parameter: SharedOperator) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_COMMON_SHARED_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<SharedOperator>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<CommonSharedOperatorTestOpcodeIsCorrectTest>())
            .cast::<CommonSharedOperatorTestOpcodeIsCorrectTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<CommonSharedOperatorTestPropertiesTest, SharedOperator> {
    #[inline]
    pub unsafe fn new(parameter: SharedOperator) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_COMMON_SHARED_OPERATOR_TEST_PROPERTIES_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<SharedOperator>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<CommonSharedOperatorTestPropertiesTest>())
            .cast::<CommonSharedOperatorTestPropertiesTest>();
        p.construct();
        p.cast()
    }
}

impl
    ParameterizedTestFactory<JSSharedOperatorTestInstancesAreGloballySharedTest, js_operator_unittest::SharedOperator>
{
    #[inline]
    pub unsafe fn new(parameter: js_operator_unittest::SharedOperator) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_JS_SHARED_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<js_operator_unittest::SharedOperator>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<JSSharedOperatorTestInstancesAreGloballySharedTest>())
            .cast::<JSSharedOperatorTestInstancesAreGloballySharedTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<JSSharedOperatorTestNumberOfInputsAndOutputsTest, js_operator_unittest::SharedOperator> {
    #[inline]
    pub unsafe fn new(parameter: js_operator_unittest::SharedOperator) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_JS_SHARED_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<js_operator_unittest::SharedOperator>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<JSSharedOperatorTestNumberOfInputsAndOutputsTest>())
            .cast::<JSSharedOperatorTestNumberOfInputsAndOutputsTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<JSSharedOperatorTestOpcodeIsCorrectTest, js_operator_unittest::SharedOperator> {
    #[inline]
    pub unsafe fn new(parameter: js_operator_unittest::SharedOperator) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_JS_SHARED_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<js_operator_unittest::SharedOperator>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<JSSharedOperatorTestOpcodeIsCorrectTest>())
            .cast::<JSSharedOperatorTestOpcodeIsCorrectTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<JSSharedOperatorTestPropertiesTest, js_operator_unittest::SharedOperator> {
    #[inline]
    pub unsafe fn new(parameter: js_operator_unittest::SharedOperator) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_JS_SHARED_OPERATOR_TEST_PROPERTIES_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<js_operator_unittest::SharedOperator>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<JSSharedOperatorTestPropertiesTest>())
            .cast::<JSSharedOperatorTestPropertiesTest>();
        p.construct();
        p.cast()
    }
}

impl
    ParameterizedTestFactory<
        MachineLoadOperatorTestInstancesAreGloballySharedTest,
        TupleMachineRepresentationMachineType,
    >
{
    #[inline]
    pub unsafe fn new(parameter: TupleMachineRepresentationMachineType) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_MACHINE_LOAD_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<TupleMachineRepresentationMachineType>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<MachineLoadOperatorTestInstancesAreGloballySharedTest>())
            .cast::<MachineLoadOperatorTestInstancesAreGloballySharedTest>();
        p.construct();
        p.cast()
    }
}

impl
    ParameterizedTestFactory<MachineLoadOperatorTestNumberOfInputsAndOutputsTest, TupleMachineRepresentationMachineType>
{
    #[inline]
    pub unsafe fn new(parameter: TupleMachineRepresentationMachineType) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_MACHINE_LOAD_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<TupleMachineRepresentationMachineType>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<MachineLoadOperatorTestNumberOfInputsAndOutputsTest>())
            .cast::<MachineLoadOperatorTestNumberOfInputsAndOutputsTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<MachineLoadOperatorTestOpcodeIsCorrectTest, TupleMachineRepresentationMachineType> {
    #[inline]
    pub unsafe fn new(parameter: TupleMachineRepresentationMachineType) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_MACHINE_LOAD_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<TupleMachineRepresentationMachineType>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<MachineLoadOperatorTestOpcodeIsCorrectTest>())
            .cast::<MachineLoadOperatorTestOpcodeIsCorrectTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<MachineLoadOperatorTestParameterIsCorrectTest, TupleMachineRepresentationMachineType> {
    #[inline]
    pub unsafe fn new(parameter: TupleMachineRepresentationMachineType) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_MACHINE_LOAD_OPERATOR_TEST_PARAMETER_IS_CORRECT_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<TupleMachineRepresentationMachineType>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<MachineLoadOperatorTestParameterIsCorrectTest>())
            .cast::<MachineLoadOperatorTestParameterIsCorrectTest>();
        p.construct();
        p.cast()
    }
}

impl
    ParameterizedTestFactory<
        MachineStoreOperatorTestInstancesAreGloballySharedTest,
        TupleMachineRepresentationMachineRepresentation,
    >
{
    #[inline]
    pub unsafe fn new(parameter: TupleMachineRepresentationMachineRepresentation) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_MACHINE_STORE_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<TupleMachineRepresentationMachineRepresentation>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<MachineStoreOperatorTestInstancesAreGloballySharedTest>())
            .cast::<MachineStoreOperatorTestInstancesAreGloballySharedTest>();
        p.construct();
        p.cast()
    }
}

impl
    ParameterizedTestFactory<
        MachineStoreOperatorTestNumberOfInputsAndOutputsTest,
        TupleMachineRepresentationMachineRepresentation,
    >
{
    #[inline]
    pub unsafe fn new(parameter: TupleMachineRepresentationMachineRepresentation) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_MACHINE_STORE_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<TupleMachineRepresentationMachineRepresentation>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<MachineStoreOperatorTestNumberOfInputsAndOutputsTest>())
            .cast::<MachineStoreOperatorTestNumberOfInputsAndOutputsTest>();
        p.construct();
        p.cast()
    }
}

impl
    ParameterizedTestFactory<
        MachineStoreOperatorTestOpcodeIsCorrectTest,
        TupleMachineRepresentationMachineRepresentation,
    >
{
    #[inline]
    pub unsafe fn new(parameter: TupleMachineRepresentationMachineRepresentation) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_MACHINE_STORE_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<TupleMachineRepresentationMachineRepresentation>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<MachineStoreOperatorTestOpcodeIsCorrectTest>())
            .cast::<MachineStoreOperatorTestOpcodeIsCorrectTest>();
        p.construct();
        p.cast()
    }
}

impl
    ParameterizedTestFactory<
        MachineStoreOperatorTestParameterIsCorrectTest,
        TupleMachineRepresentationMachineRepresentation,
    >
{
    #[inline]
    pub unsafe fn new(parameter: TupleMachineRepresentationMachineRepresentation) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_MACHINE_STORE_OPERATOR_TEST_PARAMETER_IS_CORRECT_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<TupleMachineRepresentationMachineRepresentation>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<MachineStoreOperatorTestParameterIsCorrectTest>())
            .cast::<MachineStoreOperatorTestParameterIsCorrectTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<SimplifiedElementAccessOperatorTestLoadElementTest, ElementAccess> {
    #[inline]
    pub unsafe fn new(parameter: ElementAccess) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_LOAD_ELEMENT_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<ElementAccess>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<SimplifiedElementAccessOperatorTestLoadElementTest>())
            .cast::<SimplifiedElementAccessOperatorTestLoadElementTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<SimplifiedElementAccessOperatorTestStoreElementTest, ElementAccess> {
    #[inline]
    pub unsafe fn new(parameter: ElementAccess) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_STORE_ELEMENT_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<ElementAccess>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<SimplifiedElementAccessOperatorTestStoreElementTest>())
            .cast::<SimplifiedElementAccessOperatorTestStoreElementTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<SimplifiedPureOperatorTestInstancesAreGloballySharedTest, PureOperator> {
    #[inline]
    pub unsafe fn new(parameter: PureOperator) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_SIMPLIFIED_PURE_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<PureOperator>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<SimplifiedPureOperatorTestInstancesAreGloballySharedTest>())
            .cast::<SimplifiedPureOperatorTestInstancesAreGloballySharedTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest, PureOperator> {
    #[inline]
    pub unsafe fn new(parameter: PureOperator) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_SIMPLIFIED_PURE_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<PureOperator>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest>())
            .cast::<SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<SimplifiedPureOperatorTestOpcodeIsCorrectTest, PureOperator> {
    #[inline]
    pub unsafe fn new(parameter: PureOperator) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_SIMPLIFIED_PURE_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<PureOperator>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<SimplifiedPureOperatorTestOpcodeIsCorrectTest>())
            .cast::<SimplifiedPureOperatorTestOpcodeIsCorrectTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<SimplifiedPureOperatorTestPropertiesTest, PureOperator> {
    #[inline]
    pub unsafe fn new(parameter: PureOperator) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_SIMPLIFIED_PURE_OPERATOR_TEST_PROPERTIES_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<PureOperator>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<SimplifiedPureOperatorTestPropertiesTest>())
            .cast::<SimplifiedPureOperatorTestPropertiesTest>();
        p.construct();
        p.cast()
    }
}

impl
    ParameterizedTestFactory<
        TurboshaftInstructionSelectorChangeInt32ToInt64TestChangeInt32ToInt64WithLoadTest,
        LoadWithToInt64Extension,
    >
{
    #[inline]
    pub unsafe fn new(parameter: LoadWithToInt64Extension) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_CHANGE_INT32_TO_INT64_TEST_CHANGE_INT32_TO_INT64_WITH_LOAD_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<LoadWithToInt64Extension>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<
            TurboshaftInstructionSelectorChangeInt32ToInt64TestChangeInt32ToInt64WithLoadTest,
        >())
        .cast::<TurboshaftInstructionSelectorChangeInt32ToInt64TestChangeInt32ToInt64WithLoadTest>();
        p.construct();
        p.cast()
    }
}

impl
    ParameterizedTestFactory<
        TurboshaftInstructionSelectorChangeUint32ToUint64TestChangeUint32ToUint64Test,
        BinaryOperation,
    >
{
    #[inline]
    pub unsafe fn new(parameter: BinaryOperation) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_CHANGE_UINT32_TO_UINT64_TEST_CHANGE_UINT32_TO_UINT64_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<BinaryOperation>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<
            TurboshaftInstructionSelectorChangeUint32ToUint64TestChangeUint32ToUint64Test,
        >())
        .cast::<TurboshaftInstructionSelectorChangeUint32ToUint64TestChangeUint32ToUint64Test>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<TurboshaftInstructionSelectorElidedChangeUint32ToUint64TestParameterTest, MachInst2> {
    #[inline]
    pub unsafe fn new(parameter: MachInst2) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_ELIDED_CHANGE_UINT32_TO_UINT64_TEST_PARAMETER_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<MachInst2>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<TurboshaftInstructionSelectorElidedChangeUint32ToUint64TestParameterTest>())
            .cast::<TurboshaftInstructionSelectorElidedChangeUint32ToUint64TestParameterTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<TurboshaftInstructionSelectorMemoryAccessTestLoadWithParametersTest, MemoryAccess> {
    #[inline]
    pub unsafe fn new(parameter: MemoryAccess) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_MEMORY_ACCESS_TEST_LOAD_WITH_PARAMETERS_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<MemoryAccess>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<TurboshaftInstructionSelectorMemoryAccessTestLoadWithParametersTest>())
            .cast::<TurboshaftInstructionSelectorMemoryAccessTestLoadWithParametersTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<TurboshaftInstructionSelectorMemoryAccessTestStoreWithParametersTest, MemoryAccess> {
    #[inline]
    pub unsafe fn new(parameter: MemoryAccess) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_MEMORY_ACCESS_TEST_STORE_WITH_PARAMETERS_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<MemoryAccess>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<TurboshaftInstructionSelectorMemoryAccessTestStoreWithParametersTest>())
            .cast::<TurboshaftInstructionSelectorMemoryAccessTestStoreWithParametersTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest, BoundedLoop> {
    #[inline]
    pub unsafe fn new(parameter: BoundedLoop) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_LOOP_UNROLLING_ANALYZER_LARGE_LOOP_TEST_LARGE_LOOP_ITER_COUNT_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<BoundedLoop>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest>())
            .cast::<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest, BoundedLoop> {
    #[inline]
    pub unsafe fn new(parameter: BoundedLoop) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_LOOP_UNROLLING_ANALYZER_OVERFLOW_TEST_LARGE_LOOP_ITER_COUNT_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<BoundedLoop>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest>())
            .cast::<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest, BoundedPartialLoop> {
    #[inline]
    pub unsafe fn new(parameter: BoundedPartialLoop) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_LOOP_UNROLLING_ANALYZER_PARTIAL_UNROLL_TEST_PARTIAL_UNROLL_COUNT_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<BoundedPartialLoop>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest>())
            .cast::<LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest, BoundedLoop> {
    #[inline]
    pub unsafe fn new(parameter: BoundedLoop) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_LOOP_UNROLLING_ANALYZER_SMALL_LOOP_TEST_EXACT_LOOP_ITER_COUNT_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<BoundedLoop>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest>())
            .cast::<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128AliasingTest, AddOrSub128> {
    #[inline]
    pub unsafe fn new(parameter: AddOrSub128) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_ADD_SUB128_TEST_WORD64_ADD_SUB128_ALIASING_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<AddOrSub128>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128AliasingTest>())
            .cast::<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128AliasingTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128ImmediateTest, AddOrSub128> {
    #[inline]
    pub unsafe fn new(parameter: AddOrSub128) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_ADD_SUB128_TEST_WORD64_ADD_SUB128_IMMEDIATE_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<AddOrSub128>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128ImmediateTest>())
            .cast::<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128ImmediateTest>();
        p.construct();
        p.cast()
    }
}

impl
    ParameterizedTestFactory<
        TurboshaftInstructionSelectorAddSub128TestWord64AddSub128UsesSameLoadForBothHalvesTest,
        AddOrSub128,
    >
{
    #[inline]
    pub unsafe fn new(parameter: AddOrSub128) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_ADD_SUB128_TEST_WORD64_ADD_SUB128_USES_SAME_LOAD_FOR_BOTH_HALVES_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<AddOrSub128>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<
            TurboshaftInstructionSelectorAddSub128TestWord64AddSub128UsesSameLoadForBothHalvesTest,
        >())
        .cast::<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128UsesSameLoadForBothHalvesTest>();
        p.construct();
        p.cast()
    }
}

impl
    ParameterizedTestFactory<
        TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithBothMemoryOperandsTest,
        AddOrSub128,
    >
{
    #[inline]
    pub unsafe fn new(parameter: AddOrSub128) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_ADD_SUB128_TEST_WORD64_ADD_SUB128_WITH_BOTH_MEMORY_OPERANDS_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<AddOrSub128>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<
            TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithBothMemoryOperandsTest,
        >())
        .cast::<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithBothMemoryOperandsTest>();
        p.construct();
        p.cast()
    }
}

impl
    ParameterizedTestFactory<
        TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithMemoryOperandHighTest,
        AddOrSub128,
    >
{
    #[inline]
    pub unsafe fn new(parameter: AddOrSub128) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_ADD_SUB128_TEST_WORD64_ADD_SUB128_WITH_MEMORY_OPERAND_HIGH_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<AddOrSub128>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<
            TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithMemoryOperandHighTest,
        >())
        .cast::<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithMemoryOperandHighTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128Test, AddOrSub128> {
    #[inline]
    pub unsafe fn new(parameter: AddOrSub128) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_ADD_SUB128_TEST_WORD64_ADD_SUB128_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<AddOrSub128>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128Test>())
            .cast::<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128Test>();
        p.construct();
        p.cast()
    }
}

impl
    ParameterizedTestFactory<
        TurboshaftInstructionSelectorBranchIfOverflowTestBranchIfNotZeroWithParametersTest,
        OverflowBinopOp,
    >
{
    #[inline]
    pub unsafe fn new(parameter: OverflowBinopOp) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_BRANCH_IF_OVERFLOW_TEST_BRANCH_IF_NOT_ZERO_WITH_PARAMETERS_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<OverflowBinopOp>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<
            TurboshaftInstructionSelectorBranchIfOverflowTestBranchIfNotZeroWithParametersTest,
        >())
        .cast::<TurboshaftInstructionSelectorBranchIfOverflowTestBranchIfNotZeroWithParametersTest>();
        p.construct();
        p.cast()
    }
}

impl
    ParameterizedTestFactory<
        TurboshaftInstructionSelectorBranchIfOverflowTestBranchIfOverflowWithLoopTest,
        OverflowBinopOp,
    >
{
    #[inline]
    pub unsafe fn new(parameter: OverflowBinopOp) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_BRANCH_IF_OVERFLOW_TEST_BRANCH_IF_OVERFLOW_WITH_LOOP_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<OverflowBinopOp>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<
            TurboshaftInstructionSelectorBranchIfOverflowTestBranchIfOverflowWithLoopTest,
        >())
        .cast::<TurboshaftInstructionSelectorBranchIfOverflowTestBranchIfOverflowWithLoopTest>();
        p.construct();
        p.cast()
    }
}

impl
    ParameterizedTestFactory<
        TurboshaftInstructionSelectorBranchIfOverflowTestBranchIfZeroWithParametersTest,
        OverflowBinopOp,
    >
{
    #[inline]
    pub unsafe fn new(parameter: OverflowBinopOp) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_BRANCH_IF_OVERFLOW_TEST_BRANCH_IF_ZERO_WITH_PARAMETERS_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<OverflowBinopOp>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<
            TurboshaftInstructionSelectorBranchIfOverflowTestBranchIfZeroWithParametersTest,
        >())
        .cast::<TurboshaftInstructionSelectorBranchIfOverflowTestBranchIfZeroWithParametersTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<TurboshaftInstructionSelectorPhiTestDoublenessTest, MachineType> {
    #[inline]
    pub unsafe fn new(parameter: MachineType) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_DOUBLENESS_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<MachineType>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<TurboshaftInstructionSelectorPhiTestDoublenessTest>())
            .cast::<TurboshaftInstructionSelectorPhiTestDoublenessTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<TurboshaftInstructionSelectorPhiTestReferencenessTest, MachineType> {
    #[inline]
    pub unsafe fn new(parameter: MachineType) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_REFERENCENESS_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<MachineType>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<TurboshaftInstructionSelectorPhiTestReferencenessTest>())
            .cast::<TurboshaftInstructionSelectorPhiTestReferencenessTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<TurboshaftInstructionSelectorPhiTestSingleInputTest, MachineType> {
    #[inline]
    pub unsafe fn new(parameter: MachineType) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_SINGLE_INPUT_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<MachineType>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<TurboshaftInstructionSelectorPhiTestSingleInputTest>())
            .cast::<TurboshaftInstructionSelectorPhiTestSingleInputTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<TurboshaftInstructionSelectorSIMDArchShuffleTestSIMDArchShuffleTest, ArchShuffle> {
    #[inline]
    pub unsafe fn new(parameter: ArchShuffle) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_SIMD_ARCH_SHUFFLE_TEST_SIMD_ARCH_SHUFFLE_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<ArchShuffle>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<TurboshaftInstructionSelectorSIMDArchShuffleTestSIMDArchShuffleTest>())
            .cast::<TurboshaftInstructionSelectorSIMDArchShuffleTestSIMDArchShuffleTest>();
        p.construct();
        p.cast()
    }
}

impl
    ParameterizedTestFactory<
        TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTestSIMDShuffleWithZeroInputTestTest,
        ShuffleWithZeroInput,
    >
{
    #[inline]
    pub unsafe fn new(parameter: ShuffleWithZeroInput) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_SIMD_SHUFFLE_WITH_ZERO_INPUT_TEST_SIMD_SHUFFLE_WITH_ZERO_INPUT_TEST_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<ShuffleWithZeroInput>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<
            TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTestSIMDShuffleWithZeroInputTestTest,
        >())
        .cast::<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTestSIMDShuffleWithZeroInputTestTest>();
        p.construct();
        p.cast()
    }
}

impl
    ParameterizedTestFactory<
        TurboshaftInstructionSelectorSIMDSwizzleConstantTestSimdSwizzleConstantTest,
        SwizzleConstants,
    >
{
    #[inline]
    pub unsafe fn new(parameter: SwizzleConstants) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_SIMD_SWIZZLE_CONSTANT_TEST_SIMD_SWIZZLE_CONSTANT_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<SwizzleConstants>::set_param(self.parameter.p());
        let p =
            rt::operator_new(size_of::<TurboshaftInstructionSelectorSIMDSwizzleConstantTestSimdSwizzleConstantTest>())
                .cast::<TurboshaftInstructionSelectorSIMDSwizzleConstantTestSimdSwizzleConstantTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<SourcePositionTestSourcePositionsEquivalentTest, TupleI32TestCaseData> {
    #[inline]
    pub unsafe fn new(parameter: TupleI32TestCaseData) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_SOURCE_POSITION_TEST_SOURCE_POSITIONS_EQUIVALENT_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<TupleI32TestCaseData>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<SourcePositionTestSourcePositionsEquivalentTest>())
            .cast::<SourcePositionTestSourcePositionsEquivalentTest>();
        p.construct();
        p.cast()
    }
}

impl
    ParameterizedTestFactory<FunctionBodyDecoderTestAtomicInvalidPackedArrayTest, TupleValueTypeSharedFlagSharedFlagTag>
{
    #[inline]
    pub unsafe fn new(parameter: TupleValueTypeSharedFlagSharedFlagTag) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_ATOMIC_INVALID_PACKED_ARRAY_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<TupleValueTypeSharedFlagSharedFlagTag>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<FunctionBodyDecoderTestAtomicInvalidPackedArrayTest>())
            .cast::<FunctionBodyDecoderTestAtomicInvalidPackedArrayTest>();
        p.construct();
        p.cast()
    }
}

impl
    ParameterizedTestFactory<
        FunctionBodyDecoderTestAtomicInvalidPackedStructTest,
        TupleValueTypeSharedFlagSharedFlagTag,
    >
{
    #[inline]
    pub unsafe fn new(parameter: TupleValueTypeSharedFlagSharedFlagTag) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_ATOMIC_INVALID_PACKED_STRUCT_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<TupleValueTypeSharedFlagSharedFlagTag>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<FunctionBodyDecoderTestAtomicInvalidPackedStructTest>())
            .cast::<FunctionBodyDecoderTestAtomicInvalidPackedStructTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactoryFunctionBodyDecoderTestAtomicInvalidArrayTest {
    #[inline]
    pub unsafe fn new(parameter: tuple<ValueType, bool, SharedFlag>) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_ATOMIC_INVALID_ARRAY_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<tuple<ValueType, bool, SharedFlag>>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<FunctionBodyDecoderTestAtomicInvalidArrayTest>())
            .cast::<FunctionBodyDecoderTestAtomicInvalidArrayTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactoryFunctionBodyDecoderTestAtomicInvalidStructTest {
    #[inline]
    pub unsafe fn new(parameter: tuple<ValueType, bool, SharedFlag>) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_ATOMIC_INVALID_STRUCT_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<tuple<ValueType, bool, SharedFlag>>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<FunctionBodyDecoderTestAtomicInvalidStructTest>())
            .cast::<FunctionBodyDecoderTestAtomicInvalidStructTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactoryFunctionBodyDecoderTestAtomicRMWInvalidArrayTest {
    #[inline]
    pub unsafe fn new(parameter: tuple<ValueType, bool, SharedFlag>) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_ATOMIC_RMW_INVALID_ARRAY_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<tuple<ValueType, bool, SharedFlag>>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<FunctionBodyDecoderTestAtomicRMWInvalidArrayTest>())
            .cast::<FunctionBodyDecoderTestAtomicRMWInvalidArrayTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactoryFunctionBodyDecoderTestAtomicRMWInvalidStructTest {
    #[inline]
    pub unsafe fn new(parameter: tuple<ValueType, bool, SharedFlag>) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_ATOMIC_RMW_INVALID_STRUCT_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<tuple<ValueType, bool, SharedFlag>>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<FunctionBodyDecoderTestAtomicRMWInvalidStructTest>())
            .cast::<FunctionBodyDecoderTestAtomicRMWInvalidStructTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory32Test, AddressType> {
    #[inline]
    pub unsafe fn new(parameter: AddressType) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_ON_BOTH_MEMORY_TYPES_64_BIT_OFFSET_ON_MEMORY32_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<AddressType>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory32Test>())
            .cast::<FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory32Test>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory64Test, AddressType> {
    #[inline]
    pub unsafe fn new(parameter: AddressType) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_ON_BOTH_MEMORY_TYPES_64_BIT_OFFSET_ON_MEMORY64_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<AddressType>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory64Test>())
            .cast::<FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory64Test>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<FunctionBodyDecoderTestOnBothMemoryTypesAddressTypesTest, AddressType> {
    #[inline]
    pub unsafe fn new(parameter: AddressType) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_ON_BOTH_MEMORY_TYPES_ADDRESS_TYPES_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<AddressType>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<FunctionBodyDecoderTestOnBothMemoryTypesAddressTypesTest>())
            .cast::<FunctionBodyDecoderTestOnBothMemoryTypesAddressTypesTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<FunctionBodyDecoderTestOnBothMemoryTypesCopyDifferentMemTypesTest, AddressType> {
    #[inline]
    pub unsafe fn new(parameter: AddressType) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_ON_BOTH_MEMORY_TYPES_COPY_DIFFERENT_MEM_TYPES_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<AddressType>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<FunctionBodyDecoderTestOnBothMemoryTypesCopyDifferentMemTypesTest>())
            .cast::<FunctionBodyDecoderTestOnBothMemoryTypesCopyDifferentMemTypesTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<FunctionBodyDecoderTestOnBothMemoryTypesMemoryGrowTest, AddressType> {
    #[inline]
    pub unsafe fn new(parameter: AddressType) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_ON_BOTH_MEMORY_TYPES_MEMORY_GROW_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<AddressType>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<FunctionBodyDecoderTestOnBothMemoryTypesMemoryGrowTest>())
            .cast::<FunctionBodyDecoderTestOnBothMemoryTypesMemoryGrowTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<FunctionBodyDecoderTestOnBothMemoryTypesMemorySizeTest, AddressType> {
    #[inline]
    pub unsafe fn new(parameter: AddressType) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_ON_BOTH_MEMORY_TYPES_MEMORY_SIZE_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<AddressType>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<FunctionBodyDecoderTestOnBothMemoryTypesMemorySizeTest>())
            .cast::<FunctionBodyDecoderTestOnBothMemoryTypesMemorySizeTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<FunctionBodyDecoderTestTable64Table64CallIndirectTest, AddressType> {
    #[inline]
    pub unsafe fn new(parameter: AddressType) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_CALL_INDIRECT_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<AddressType>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<FunctionBodyDecoderTestTable64Table64CallIndirectTest>())
            .cast::<FunctionBodyDecoderTestTable64Table64CallIndirectTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<FunctionBodyDecoderTestTable64Table64CopyDifferentTypesTest, AddressType> {
    #[inline]
    pub unsafe fn new(parameter: AddressType) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_COPY_DIFFERENT_TYPES_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<AddressType>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<FunctionBodyDecoderTestTable64Table64CopyDifferentTypesTest>())
            .cast::<FunctionBodyDecoderTestTable64Table64CopyDifferentTypesTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<FunctionBodyDecoderTestTable64Table64CopyTest, AddressType> {
    #[inline]
    pub unsafe fn new(parameter: AddressType) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_COPY_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<AddressType>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<FunctionBodyDecoderTestTable64Table64CopyTest>())
            .cast::<FunctionBodyDecoderTestTable64Table64CopyTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<FunctionBodyDecoderTestTable64Table64FillTest, AddressType> {
    #[inline]
    pub unsafe fn new(parameter: AddressType) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_FILL_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<AddressType>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<FunctionBodyDecoderTestTable64Table64FillTest>())
            .cast::<FunctionBodyDecoderTestTable64Table64FillTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<FunctionBodyDecoderTestTable64Table64GetTest, AddressType> {
    #[inline]
    pub unsafe fn new(parameter: AddressType) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_GET_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<AddressType>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<FunctionBodyDecoderTestTable64Table64GetTest>())
            .cast::<FunctionBodyDecoderTestTable64Table64GetTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<FunctionBodyDecoderTestTable64Table64GrowTest, AddressType> {
    #[inline]
    pub unsafe fn new(parameter: AddressType) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_GROW_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<AddressType>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<FunctionBodyDecoderTestTable64Table64GrowTest>())
            .cast::<FunctionBodyDecoderTestTable64Table64GrowTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<FunctionBodyDecoderTestTable64Table64InitTest, AddressType> {
    #[inline]
    pub unsafe fn new(parameter: AddressType) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_INIT_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<AddressType>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<FunctionBodyDecoderTestTable64Table64InitTest>())
            .cast::<FunctionBodyDecoderTestTable64Table64InitTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<FunctionBodyDecoderTestTable64Table64ReturnCallIndirectTest, AddressType> {
    #[inline]
    pub unsafe fn new(parameter: AddressType) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_RETURN_CALL_INDIRECT_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<AddressType>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<FunctionBodyDecoderTestTable64Table64ReturnCallIndirectTest>())
            .cast::<FunctionBodyDecoderTestTable64Table64ReturnCallIndirectTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<FunctionBodyDecoderTestTable64Table64SetTest, AddressType> {
    #[inline]
    pub unsafe fn new(parameter: AddressType) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_SET_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<AddressType>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<FunctionBodyDecoderTestTable64Table64SetTest>())
            .cast::<FunctionBodyDecoderTestTable64Table64SetTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<FunctionBodyDecoderTestTable64Table64SizeTest, AddressType> {
    #[inline]
    pub unsafe fn new(parameter: AddressType) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_SIZE_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<AddressType>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<FunctionBodyDecoderTestTable64Table64SizeTest>())
            .cast::<FunctionBodyDecoderTestTable64Table64SizeTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest, TupleBoolBool> {
    #[inline]
    pub unsafe fn new(parameter: TupleBoolBool) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_PARAMETERIZED_MEMORY_PROTECTION_TEST_WITH_SIGNAL_HANDLING_TEST_SIGNAL_HANDLER_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<TupleBoolBool>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest>())
            .cast::<ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest, TrapHandlerStyle> {
    #[inline]
    pub unsafe fn new(parameter: TrapHandlerStyle) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_TRAP_HANDLER_TEST_TEST_CRASH_IN_WASM_NO_PROTECTED_INSTRUCTION_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<TrapHandlerStyle>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest>())
            .cast::<TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<TrapHandlerTestTestCrashInWasmWrongCrashTypeTest, TrapHandlerStyle> {
    #[inline]
    pub unsafe fn new(parameter: TrapHandlerStyle) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_FACTORY_TRAP_HANDLER_TEST_TEST_CRASH_IN_WASM_WRONG_CRASH_TYPE_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<TrapHandlerStyle>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<TrapHandlerTestTestCrashInWasmWrongCrashTypeTest>())
            .cast::<TrapHandlerTestTestCrashInWasmWrongCrashTypeTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<TrapHandlerTestTestReleaseHandlerDataTest, TrapHandlerStyle> {
    #[inline]
    pub unsafe fn new(parameter: TrapHandlerStyle) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_TRAP_HANDLER_TEST_TEST_RELEASE_HANDLER_DATA_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<TrapHandlerStyle>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<TrapHandlerTestTestReleaseHandlerDataTest>())
            .cast::<TrapHandlerTestTestReleaseHandlerDataTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<TrapHandlerTestTestTrapHandlerRecoveryTest, TrapHandlerStyle> {
    #[inline]
    pub unsafe fn new(parameter: TrapHandlerStyle) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_TRAP_HANDLER_TEST_TEST_TRAP_HANDLER_RECOVERY_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<TrapHandlerStyle>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<TrapHandlerTestTestTrapHandlerRecoveryTest>())
            .cast::<TrapHandlerTestTestTrapHandlerRecoveryTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<WasmUseCounterTestMemory64AndRefTypesTest, CompileType> {
    #[inline]
    pub unsafe fn new(parameter: CompileType) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_WASM_USE_COUNTER_TEST_MEMORY64_AND_REF_TYPES_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<CompileType>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<WasmUseCounterTestMemory64AndRefTypesTest>())
            .cast::<WasmUseCounterTestMemory64AndRefTypesTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<WasmUseCounterTestMemory64Test, CompileType> {
    #[inline]
    pub unsafe fn new(parameter: CompileType) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_WASM_USE_COUNTER_TEST_MEMORY64_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<CompileType>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<WasmUseCounterTestMemory64Test>()).cast::<WasmUseCounterTestMemory64Test>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<WasmUseCounterTestMemory64TwiceTest, CompileType> {
    #[inline]
    pub unsafe fn new(parameter: CompileType) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_WASM_USE_COUNTER_TEST_MEMORY64_TWICE_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<CompileType>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<WasmUseCounterTestMemory64TwiceTest>())
            .cast::<WasmUseCounterTestMemory64TwiceTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<WasmUseCounterTestRefTestTest, CompileType> {
    #[inline]
    pub unsafe fn new(parameter: CompileType) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_WASM_USE_COUNTER_TEST_REF_TEST_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<CompileType>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<WasmUseCounterTestRefTestTest>()).cast::<WasmUseCounterTestRefTestTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<WasmUseCounterTestSimpleModuleTest, CompileType> {
    #[inline]
    pub unsafe fn new(parameter: CompileType) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_WASM_USE_COUNTER_TEST_SIMPLE_MODULE_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<CompileType>::set_param(self.parameter.p());
        let p = rt::operator_new(size_of::<WasmUseCounterTestSimpleModuleTest>())
            .cast::<WasmUseCounterTestSimpleModuleTest>();
        p.construct();
        p.cast()
    }
}

impl ParameterizedTestFactory<WasmUseCounterTestStructNewTest, CompileType> {
    #[inline]
    pub unsafe fn new(parameter: CompileType) -> Self {
        let mut this = Self { base: TestFactoryBase::new(), parameter, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_FACTORY_WASM_USE_COUNTER_TEST_STRUCT_NEW_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test(&self) -> Ptr<Test> {
        WithParamInterface::<CompileType>::set_param(self.parameter.p());
        let p =
            rt::operator_new(size_of::<WasmUseCounterTestStructNewTest>()).cast::<WasmUseCounterTestStructNewTest>();
        p.construct();
        p.cast()
    }
}

/// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
///
/// Stores a parameter value and later creates tests parameterized with that
/// value.
pub static PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_BOOLEAN_RETURNS_FALSE_OR_TRUE_TEST_VTABLE:
    rt::Const<(
        rt::VTable<ParameterizedTestFactoryVtable<RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest, i32>>,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_DOUBLE_RETURNS_VALUE_BETWEEN0_AND1_TEST_VTABLE: rt::Const<(rt::VTable<ParameterizedTestFactoryVtable<RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test, i32>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: ParameterizedTestFactoryVtable::<RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test, i32> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test: |p0| unsafe {
        let p_ = (*p0).create_test();
        p_.raw()
    }, _of: PhantomData } },
));

pub static PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_INT_WITH_MAX_VALUE_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<RandomNumberGeneratorTestNextIntWithMaxValueTest, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<RandomNumberGeneratorTestNextIntWithMaxValueTest, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE0_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<RandomNumberGeneratorTestNextSample0Test, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<RandomNumberGeneratorTestNextSample0Test, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE1_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<RandomNumberGeneratorTestNextSample1Test, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<RandomNumberGeneratorTestNextSample1Test, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_HALF_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<RandomNumberGeneratorTestNextSampleHalfTest, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<RandomNumberGeneratorTestNextSampleHalfTest, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_LESS_THAN_HALF_TEST_VTABLE: rt::Const<
    (rt::VTable<ParameterizedTestFactoryVtable<RandomNumberGeneratorTestNextSampleLessThanHalfTest, i32>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<RandomNumberGeneratorTestNextSampleLessThanHalfTest, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<RandomNumberGeneratorTestNextSampleMaxTest, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<RandomNumberGeneratorTestNextSampleMaxTest, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_MORE_THAN_HALF_TEST_VTABLE: rt::Const<
    (rt::VTable<ParameterizedTestFactoryVtable<RandomNumberGeneratorTestNextSampleMoreThanHalfTest, i32>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<RandomNumberGeneratorTestNextSampleMoreThanHalfTest, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW0_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<RandomNumberGeneratorTestNextSampleSlow0Test, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<RandomNumberGeneratorTestNextSampleSlow0Test, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW1_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<RandomNumberGeneratorTestNextSampleSlow1Test, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<RandomNumberGeneratorTestNextSampleSlow1Test, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_MAX1_TEST_VTABLE:
    rt::Const<(
        rt::VTable<ParameterizedTestFactoryVtable<RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test, i32>>,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_MAX2_TEST_VTABLE:
    rt::Const<(
        rt::VTable<ParameterizedTestFactoryVtable<RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test, i32>>,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<RandomNumberGeneratorTestNextSampleSlowExcludedTest, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<RandomNumberGeneratorTestNextSampleSlowExcludedTest, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_HALF_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<RandomNumberGeneratorTestNextSampleSlowHalfTest, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<RandomNumberGeneratorTestNextSampleSlowHalfTest, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_LESS_THAN_HALF_TEST_VTABLE:
    rt::Const<(
        rt::VTable<ParameterizedTestFactoryVtable<RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest, i32>>,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<RandomNumberGeneratorTestNextSampleSlowMaxTest, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<RandomNumberGeneratorTestNextSampleSlowMaxTest, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_MORE_THAN_HALF_TEST_VTABLE:
    rt::Const<(
        rt::VTable<ParameterizedTestFactoryVtable<RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest, i32>>,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_BYTECODE_VERIFIER_FORBIDDEN_RUNTIME_FUNCTION_TEST_BASIC_TEST_VTABLE: rt::Const<
    (rt::VTable<ParameterizedTestFactoryVtable<BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest, FunctionId>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest, FunctionId> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_EXPERIMENTAL_FLAG_IMPLICATION_TEST_TEST_EXPERIMENTAL_NOT_ENABLED_TEST_VTABLE:
    rt::Const<(
        rt::VTable<
            ParameterizedTestFactoryVtable<ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest, FlagAndName>,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest, FlagAndName> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_EXPERIMENTAL_FLAG_IMPLICATION_TEST_TEST_UNSAFE_NOT_ENABLED_TEST_VTABLE:
    rt::Const<(
        rt::VTable<
            ParameterizedTestFactoryVtable<ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest, FlagAndName>,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest, FlagAndName> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_MICROTASK_QUEUE_TEST_BUFFER_GROWTH_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<MicrotaskQueueTestBufferGrowthTest, MicrotaskQueueTestConfig>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<MicrotaskQueueTestBufferGrowthTest, MicrotaskQueueTestConfig> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_CHAIN_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<MicrotaskQueueTestDetachGlobalChainTest, MicrotaskQueueTestConfig>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<MicrotaskQueueTestDetachGlobalChainTest, MicrotaskQueueTestConfig> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_ENQUEUE_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<MicrotaskQueueTestDetachGlobalEnqueueTest, MicrotaskQueueTestConfig>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<MicrotaskQueueTestDetachGlobalEnqueueTest, MicrotaskQueueTestConfig> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_HANDLER_CONTEXT_TEST_VTABLE: rt::Const<(
    rt::VTable<
        ParameterizedTestFactoryVtable<MicrotaskQueueTestDetachGlobalHandlerContextTest, MicrotaskQueueTestConfig>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<MicrotaskQueueTestDetachGlobalHandlerContextTest, MicrotaskQueueTestConfig> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_INACTIVE_HANDLER_TEST_VTABLE: rt::Const<(
    rt::VTable<
        ParameterizedTestFactoryVtable<MicrotaskQueueTestDetachGlobalInactiveHandlerTest, MicrotaskQueueTestConfig>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<
        MicrotaskQueueTestDetachGlobalInactiveHandlerTest,
        MicrotaskQueueTestConfig,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_PROMISE_RESOLVE_THENABLE_JOB_TASK_TEST_VTABLE: rt::Const<(rt::VTable<ParameterizedTestFactoryVtable<MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest, MicrotaskQueueTestConfig>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: ParameterizedTestFactoryVtable::<MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest, MicrotaskQueueTestConfig> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test: |p0| unsafe {
        let p_ = (*p0).create_test();
        p_.raw()
    }, _of: PhantomData } },
));

pub static PARAMETERIZED_TEST_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RESOLVE_THENABLE_FOREIGN_THEN_TEST_VTABLE:
    rt::Const<(
        rt::VTable<
            ParameterizedTestFactoryVtable<
                MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest,
                MicrotaskQueueTestConfig,
            >,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<
        MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest,
        MicrotaskQueueTestConfig,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RESOLVE_THENABLE_NATIVE_THEN_TEST_VTABLE:
    rt::Const<(
        rt::VTable<
            ParameterizedTestFactoryVtable<
                MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest,
                MicrotaskQueueTestConfig,
            >,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<
        MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest,
        MicrotaskQueueTestConfig,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RUN_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<MicrotaskQueueTestDetachGlobalRunTest, MicrotaskQueueTestConfig>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<MicrotaskQueueTestDetachGlobalRunTest, MicrotaskQueueTestConfig> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_MICROTASK_QUEUE_TEST_ENQUEUE_AND_RUN_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<MicrotaskQueueTestEnqueueAndRunTest, MicrotaskQueueTestConfig>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<MicrotaskQueueTestEnqueueAndRunTest, MicrotaskQueueTestConfig> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_MICROTASK_QUEUE_TEST_MICROTASKS_SCOPE_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<MicrotaskQueueTestMicrotasksScopeTest, MicrotaskQueueTestConfig>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<MicrotaskQueueTestMicrotasksScopeTest, MicrotaskQueueTestConfig> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_MICROTASK_QUEUE_TEST_PROMISE_HANDLER_CONTEXT_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<MicrotaskQueueTestPromiseHandlerContextTest, MicrotaskQueueTestConfig>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<MicrotaskQueueTestPromiseHandlerContextTest, MicrotaskQueueTestConfig> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_MICROTASK_QUEUE_TEST_SET_MICROTASKS_POLICY_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<MicrotaskQueueTestSetMicrotasksPolicyTest, MicrotaskQueueTestConfig>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<MicrotaskQueueTestSetMicrotasksPolicyTest, MicrotaskQueueTestConfig> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_MICROTASK_QUEUE_TEST_VISIT_ROOT_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<MicrotaskQueueTestVisitRootTest, MicrotaskQueueTestConfig>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<MicrotaskQueueTestVisitRootTest, MicrotaskQueueTestConfig> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_SLOT_CONSTRAINT_TEST_SLOT_CONSTRAINT_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<SlotConstraintTestSlotConstraintTest, TupleParameterType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<SlotConstraintTestSlotConstraintTest, TupleParameterType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_COMMON_SHARED_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE: rt::Const<
    (
        rt::VTable<
            ParameterizedTestFactoryVtable<CommonSharedOperatorTestInstancesAreGloballySharedTest, SharedOperator>,
        >,
    ),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<CommonSharedOperatorTestInstancesAreGloballySharedTest, SharedOperator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_COMMON_SHARED_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE: rt::Const<
    (
        rt::VTable<
            ParameterizedTestFactoryVtable<CommonSharedOperatorTestNumberOfInputsAndOutputsTest, SharedOperator>,
        >,
    ),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<CommonSharedOperatorTestNumberOfInputsAndOutputsTest, SharedOperator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_COMMON_SHARED_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<CommonSharedOperatorTestOpcodeIsCorrectTest, SharedOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<CommonSharedOperatorTestOpcodeIsCorrectTest, SharedOperator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_COMMON_SHARED_OPERATOR_TEST_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<CommonSharedOperatorTestPropertiesTest, SharedOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<CommonSharedOperatorTestPropertiesTest, SharedOperator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_JS_SHARED_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE: rt::Const<(
    rt::VTable<
        ParameterizedTestFactoryVtable<
            JSSharedOperatorTestInstancesAreGloballySharedTest,
            js_operator_unittest::SharedOperator,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<
        JSSharedOperatorTestInstancesAreGloballySharedTest,
        js_operator_unittest::SharedOperator,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_JS_SHARED_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE: rt::Const<(
    rt::VTable<
        ParameterizedTestFactoryVtable<
            JSSharedOperatorTestNumberOfInputsAndOutputsTest,
            js_operator_unittest::SharedOperator,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<
        JSSharedOperatorTestNumberOfInputsAndOutputsTest,
        js_operator_unittest::SharedOperator,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_JS_SHARED_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<
        ParameterizedTestFactoryVtable<JSSharedOperatorTestOpcodeIsCorrectTest, js_operator_unittest::SharedOperator>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<
        JSSharedOperatorTestOpcodeIsCorrectTest,
        js_operator_unittest::SharedOperator,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_JS_SHARED_OPERATOR_TEST_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<
        ParameterizedTestFactoryVtable<JSSharedOperatorTestPropertiesTest, js_operator_unittest::SharedOperator>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<JSSharedOperatorTestPropertiesTest, js_operator_unittest::SharedOperator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_MACHINE_LOAD_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE: rt::Const<
    (
        rt::VTable<
            ParameterizedTestFactoryVtable<
                MachineLoadOperatorTestInstancesAreGloballySharedTest,
                TupleMachineRepresentationMachineType,
            >,
        >,
    ),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<
        MachineLoadOperatorTestInstancesAreGloballySharedTest,
        TupleMachineRepresentationMachineType,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_MACHINE_LOAD_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE: rt::Const<
    (
        rt::VTable<
            ParameterizedTestFactoryVtable<
                MachineLoadOperatorTestNumberOfInputsAndOutputsTest,
                TupleMachineRepresentationMachineType,
            >,
        >,
    ),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<
        MachineLoadOperatorTestNumberOfInputsAndOutputsTest,
        TupleMachineRepresentationMachineType,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_MACHINE_LOAD_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<
        ParameterizedTestFactoryVtable<
            MachineLoadOperatorTestOpcodeIsCorrectTest,
            TupleMachineRepresentationMachineType,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<
        MachineLoadOperatorTestOpcodeIsCorrectTest,
        TupleMachineRepresentationMachineType,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_MACHINE_LOAD_OPERATOR_TEST_PARAMETER_IS_CORRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<
        ParameterizedTestFactoryVtable<
            MachineLoadOperatorTestParameterIsCorrectTest,
            TupleMachineRepresentationMachineType,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<
        MachineLoadOperatorTestParameterIsCorrectTest,
        TupleMachineRepresentationMachineType,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_MACHINE_STORE_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE: rt::Const<
    (
        rt::VTable<
            ParameterizedTestFactoryVtable<
                MachineStoreOperatorTestInstancesAreGloballySharedTest,
                TupleMachineRepresentationMachineRepresentation,
            >,
        >,
    ),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<
        MachineStoreOperatorTestInstancesAreGloballySharedTest,
        TupleMachineRepresentationMachineRepresentation,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_MACHINE_STORE_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE: rt::Const<
    (
        rt::VTable<
            ParameterizedTestFactoryVtable<
                MachineStoreOperatorTestNumberOfInputsAndOutputsTest,
                TupleMachineRepresentationMachineRepresentation,
            >,
        >,
    ),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<
        MachineStoreOperatorTestNumberOfInputsAndOutputsTest,
        TupleMachineRepresentationMachineRepresentation,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_MACHINE_STORE_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<
        ParameterizedTestFactoryVtable<
            MachineStoreOperatorTestOpcodeIsCorrectTest,
            TupleMachineRepresentationMachineRepresentation,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<
        MachineStoreOperatorTestOpcodeIsCorrectTest,
        TupleMachineRepresentationMachineRepresentation,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_MACHINE_STORE_OPERATOR_TEST_PARAMETER_IS_CORRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<
        ParameterizedTestFactoryVtable<
            MachineStoreOperatorTestParameterIsCorrectTest,
            TupleMachineRepresentationMachineRepresentation,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<
        MachineStoreOperatorTestParameterIsCorrectTest,
        TupleMachineRepresentationMachineRepresentation,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_LOAD_ELEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<SimplifiedElementAccessOperatorTestLoadElementTest, ElementAccess>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<SimplifiedElementAccessOperatorTestLoadElementTest, ElementAccess> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_STORE_ELEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<SimplifiedElementAccessOperatorTestStoreElementTest, ElementAccess>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<SimplifiedElementAccessOperatorTestStoreElementTest, ElementAccess> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_SIMPLIFIED_PURE_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE:
    rt::Const<(
        rt::VTable<
            ParameterizedTestFactoryVtable<SimplifiedPureOperatorTestInstancesAreGloballySharedTest, PureOperator>,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<SimplifiedPureOperatorTestInstancesAreGloballySharedTest, PureOperator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_SIMPLIFIED_PURE_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE:
    rt::Const<(
        rt::VTable<
            ParameterizedTestFactoryVtable<SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest, PureOperator>,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest, PureOperator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_SIMPLIFIED_PURE_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<SimplifiedPureOperatorTestOpcodeIsCorrectTest, PureOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<SimplifiedPureOperatorTestOpcodeIsCorrectTest, PureOperator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_SIMPLIFIED_PURE_OPERATOR_TEST_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<SimplifiedPureOperatorTestPropertiesTest, PureOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<SimplifiedPureOperatorTestPropertiesTest, PureOperator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_CHANGE_INT32_TO_INT64_TEST_CHANGE_INT32_TO_INT64_WITH_LOAD_TEST_VTABLE: rt::Const<(rt::VTable<ParameterizedTestFactoryVtable<TurboshaftInstructionSelectorChangeInt32ToInt64TestChangeInt32ToInt64WithLoadTest, LoadWithToInt64Extension>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: ParameterizedTestFactoryVtable::<TurboshaftInstructionSelectorChangeInt32ToInt64TestChangeInt32ToInt64WithLoadTest, LoadWithToInt64Extension> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test: |p0| unsafe {
        let p_ = (*p0).create_test();
        p_.raw()
    }, _of: PhantomData } },
));

pub static PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_CHANGE_UINT32_TO_UINT64_TEST_CHANGE_UINT32_TO_UINT64_TEST_VTABLE: rt::Const<(rt::VTable<ParameterizedTestFactoryVtable<TurboshaftInstructionSelectorChangeUint32ToUint64TestChangeUint32ToUint64Test, BinaryOperation>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: ParameterizedTestFactoryVtable::<TurboshaftInstructionSelectorChangeUint32ToUint64TestChangeUint32ToUint64Test, BinaryOperation> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test: |p0| unsafe {
        let p_ = (*p0).create_test();
        p_.raw()
    }, _of: PhantomData } },
));

pub static PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_ELIDED_CHANGE_UINT32_TO_UINT64_TEST_PARAMETER_TEST_VTABLE: rt::Const<(rt::VTable<ParameterizedTestFactoryVtable<TurboshaftInstructionSelectorElidedChangeUint32ToUint64TestParameterTest, MachInst2>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: ParameterizedTestFactoryVtable::<TurboshaftInstructionSelectorElidedChangeUint32ToUint64TestParameterTest, MachInst2> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test: |p0| unsafe {
        let p_ = (*p0).create_test();
        p_.raw()
    }, _of: PhantomData } },
));

pub static PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_MEMORY_ACCESS_TEST_LOAD_WITH_PARAMETERS_TEST_VTABLE: rt::Const<(rt::VTable<ParameterizedTestFactoryVtable<TurboshaftInstructionSelectorMemoryAccessTestLoadWithParametersTest, MemoryAccess>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: ParameterizedTestFactoryVtable::<TurboshaftInstructionSelectorMemoryAccessTestLoadWithParametersTest, MemoryAccess> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test: |p0| unsafe {
        let p_ = (*p0).create_test();
        p_.raw()
    }, _of: PhantomData } },
));

pub static PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_MEMORY_ACCESS_TEST_STORE_WITH_PARAMETERS_TEST_VTABLE: rt::Const<(rt::VTable<ParameterizedTestFactoryVtable<TurboshaftInstructionSelectorMemoryAccessTestStoreWithParametersTest, MemoryAccess>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: ParameterizedTestFactoryVtable::<TurboshaftInstructionSelectorMemoryAccessTestStoreWithParametersTest, MemoryAccess> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test: |p0| unsafe {
        let p_ = (*p0).create_test();
        p_.raw()
    }, _of: PhantomData } },
));

pub static PARAMETERIZED_TEST_FACTORY_LOOP_UNROLLING_ANALYZER_LARGE_LOOP_TEST_LARGE_LOOP_ITER_COUNT_TEST_VTABLE:
    rt::Const<(
        rt::VTable<
            ParameterizedTestFactoryVtable<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest, BoundedLoop>,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest, BoundedLoop> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_LOOP_UNROLLING_ANALYZER_OVERFLOW_TEST_LARGE_LOOP_ITER_COUNT_TEST_VTABLE:
    rt::Const<(
        rt::VTable<
            ParameterizedTestFactoryVtable<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest, BoundedLoop>,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest, BoundedLoop> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_LOOP_UNROLLING_ANALYZER_PARTIAL_UNROLL_TEST_PARTIAL_UNROLL_COUNT_TEST_VTABLE:
    rt::Const<(
        rt::VTable<
            ParameterizedTestFactoryVtable<
                LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest,
                BoundedPartialLoop,
            >,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<
        LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest,
        BoundedPartialLoop,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_LOOP_UNROLLING_ANALYZER_SMALL_LOOP_TEST_EXACT_LOOP_ITER_COUNT_TEST_VTABLE:
    rt::Const<(
        rt::VTable<
            ParameterizedTestFactoryVtable<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest, BoundedLoop>,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest, BoundedLoop> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_ADD_SUB128_TEST_WORD64_ADD_SUB128_ALIASING_TEST_VTABLE: rt::Const<(rt::VTable<ParameterizedTestFactoryVtable<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128AliasingTest, AddOrSub128>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: ParameterizedTestFactoryVtable::<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128AliasingTest, AddOrSub128> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test: |p0| unsafe {
        let p_ = (*p0).create_test();
        p_.raw()
    }, _of: PhantomData } },
));

pub static PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_ADD_SUB128_TEST_WORD64_ADD_SUB128_IMMEDIATE_TEST_VTABLE: rt::Const<(rt::VTable<ParameterizedTestFactoryVtable<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128ImmediateTest, AddOrSub128>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: ParameterizedTestFactoryVtable::<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128ImmediateTest, AddOrSub128> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test: |p0| unsafe {
        let p_ = (*p0).create_test();
        p_.raw()
    }, _of: PhantomData } },
));

pub static PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_ADD_SUB128_TEST_WORD64_ADD_SUB128_USES_SAME_LOAD_FOR_BOTH_HALVES_TEST_VTABLE: rt::Const<(rt::VTable<ParameterizedTestFactoryVtable<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128UsesSameLoadForBothHalvesTest, AddOrSub128>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: ParameterizedTestFactoryVtable::<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128UsesSameLoadForBothHalvesTest, AddOrSub128> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test: |p0| unsafe {
        let p_ = (*p0).create_test();
        p_.raw()
    }, _of: PhantomData } },
));

pub static PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_ADD_SUB128_TEST_WORD64_ADD_SUB128_WITH_BOTH_MEMORY_OPERANDS_TEST_VTABLE: rt::Const<(rt::VTable<ParameterizedTestFactoryVtable<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithBothMemoryOperandsTest, AddOrSub128>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: ParameterizedTestFactoryVtable::<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithBothMemoryOperandsTest, AddOrSub128> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test: |p0| unsafe {
        let p_ = (*p0).create_test();
        p_.raw()
    }, _of: PhantomData } },
));

pub static PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_ADD_SUB128_TEST_WORD64_ADD_SUB128_WITH_MEMORY_OPERAND_HIGH_TEST_VTABLE: rt::Const<(rt::VTable<ParameterizedTestFactoryVtable<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithMemoryOperandHighTest, AddOrSub128>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: ParameterizedTestFactoryVtable::<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithMemoryOperandHighTest, AddOrSub128> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test: |p0| unsafe {
        let p_ = (*p0).create_test();
        p_.raw()
    }, _of: PhantomData } },
));

pub static PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_ADD_SUB128_TEST_WORD64_ADD_SUB128_TEST_VTABLE:
    rt::Const<(
        rt::VTable<
            ParameterizedTestFactoryVtable<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128Test, AddOrSub128>,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128Test, AddOrSub128> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_BRANCH_IF_OVERFLOW_TEST_BRANCH_IF_NOT_ZERO_WITH_PARAMETERS_TEST_VTABLE: rt::Const<(rt::VTable<ParameterizedTestFactoryVtable<TurboshaftInstructionSelectorBranchIfOverflowTestBranchIfNotZeroWithParametersTest, OverflowBinopOp>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: ParameterizedTestFactoryVtable::<TurboshaftInstructionSelectorBranchIfOverflowTestBranchIfNotZeroWithParametersTest, OverflowBinopOp> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test: |p0| unsafe {
        let p_ = (*p0).create_test();
        p_.raw()
    }, _of: PhantomData } },
));

pub static PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_BRANCH_IF_OVERFLOW_TEST_BRANCH_IF_OVERFLOW_WITH_LOOP_TEST_VTABLE: rt::Const<(rt::VTable<ParameterizedTestFactoryVtable<TurboshaftInstructionSelectorBranchIfOverflowTestBranchIfOverflowWithLoopTest, OverflowBinopOp>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: ParameterizedTestFactoryVtable::<TurboshaftInstructionSelectorBranchIfOverflowTestBranchIfOverflowWithLoopTest, OverflowBinopOp> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test: |p0| unsafe {
        let p_ = (*p0).create_test();
        p_.raw()
    }, _of: PhantomData } },
));

pub static PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_BRANCH_IF_OVERFLOW_TEST_BRANCH_IF_ZERO_WITH_PARAMETERS_TEST_VTABLE: rt::Const<(rt::VTable<ParameterizedTestFactoryVtable<TurboshaftInstructionSelectorBranchIfOverflowTestBranchIfZeroWithParametersTest, OverflowBinopOp>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: ParameterizedTestFactoryVtable::<TurboshaftInstructionSelectorBranchIfOverflowTestBranchIfZeroWithParametersTest, OverflowBinopOp> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test: |p0| unsafe {
        let p_ = (*p0).create_test();
        p_.raw()
    }, _of: PhantomData } },
));

pub static PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_DOUBLENESS_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<TurboshaftInstructionSelectorPhiTestDoublenessTest, MachineType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<TurboshaftInstructionSelectorPhiTestDoublenessTest, MachineType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_REFERENCENESS_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<TurboshaftInstructionSelectorPhiTestReferencenessTest, MachineType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<TurboshaftInstructionSelectorPhiTestReferencenessTest, MachineType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_SINGLE_INPUT_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<TurboshaftInstructionSelectorPhiTestSingleInputTest, MachineType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<TurboshaftInstructionSelectorPhiTestSingleInputTest, MachineType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_SIMD_ARCH_SHUFFLE_TEST_SIMD_ARCH_SHUFFLE_TEST_VTABLE: rt::Const<(rt::VTable<ParameterizedTestFactoryVtable<TurboshaftInstructionSelectorSIMDArchShuffleTestSIMDArchShuffleTest, ArchShuffle>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: ParameterizedTestFactoryVtable::<TurboshaftInstructionSelectorSIMDArchShuffleTestSIMDArchShuffleTest, ArchShuffle> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test: |p0| unsafe {
        let p_ = (*p0).create_test();
        p_.raw()
    }, _of: PhantomData } },
));

pub static PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_SIMD_SHUFFLE_WITH_ZERO_INPUT_TEST_SIMD_SHUFFLE_WITH_ZERO_INPUT_TEST_TEST_VTABLE: rt::Const<(rt::VTable<ParameterizedTestFactoryVtable<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTestSIMDShuffleWithZeroInputTestTest, ShuffleWithZeroInput>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: ParameterizedTestFactoryVtable::<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTestSIMDShuffleWithZeroInputTestTest, ShuffleWithZeroInput> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test: |p0| unsafe {
        let p_ = (*p0).create_test();
        p_.raw()
    }, _of: PhantomData } },
));

pub static PARAMETERIZED_TEST_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_SIMD_SWIZZLE_CONSTANT_TEST_SIMD_SWIZZLE_CONSTANT_TEST_VTABLE: rt::Const<(rt::VTable<ParameterizedTestFactoryVtable<TurboshaftInstructionSelectorSIMDSwizzleConstantTestSimdSwizzleConstantTest, SwizzleConstants>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: ParameterizedTestFactoryVtable::<TurboshaftInstructionSelectorSIMDSwizzleConstantTestSimdSwizzleConstantTest, SwizzleConstants> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test: |p0| unsafe {
        let p_ = (*p0).create_test();
        p_.raw()
    }, _of: PhantomData } },
));

pub static PARAMETERIZED_TEST_FACTORY_BYTECODE_GENERATOR_TEST_COMPILATION_MATCHES_EXPECTATION_TEST_VTABLE: rt::Const<
    (rt::VTable<ParameterizedTestFactoryVtable<BytecodeGeneratorTestCompilationMatchesExpectationTest, path>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<BytecodeGeneratorTestCompilationMatchesExpectationTest, path> {
        destroy: |p0| unsafe { (*p0).destroy_bytecode_generator_test_compilation_matches_expectation_test() },
        delete: |p0| unsafe {
            (*p0).destroy_bytecode_generator_test_compilation_matches_expectation_test();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_BYTECODE_GENERATOR_TEST_EXPECTATION_NON_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<BytecodeGeneratorTestExpectationNonEmptyTest, path>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<BytecodeGeneratorTestExpectationNonEmptyTest, path> {
        destroy: |p0| unsafe { (*p0).destroy_bytecode_generator_test_expectation_non_empty_test() },
        delete: |p0| unsafe {
            (*p0).destroy_bytecode_generator_test_expectation_non_empty_test();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_SOURCE_POSITION_TEST_SOURCE_POSITIONS_EQUIVALENT_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<SourcePositionTestSourcePositionsEquivalentTest, TupleI32TestCaseData>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<SourcePositionTestSourcePositionsEquivalentTest, TupleI32TestCaseData> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_ATOMIC_INVALID_PACKED_ARRAY_TEST_VTABLE: rt::Const<(
    rt::VTable<
        ParameterizedTestFactoryVtable<
            FunctionBodyDecoderTestAtomicInvalidPackedArrayTest,
            TupleValueTypeSharedFlagSharedFlagTag,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<
        FunctionBodyDecoderTestAtomicInvalidPackedArrayTest,
        TupleValueTypeSharedFlagSharedFlagTag,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_ATOMIC_INVALID_PACKED_STRUCT_TEST_VTABLE: rt::Const<
    (
        rt::VTable<
            ParameterizedTestFactoryVtable<
                FunctionBodyDecoderTestAtomicInvalidPackedStructTest,
                TupleValueTypeSharedFlagSharedFlagTag,
            >,
        >,
    ),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<
        FunctionBodyDecoderTestAtomicInvalidPackedStructTest,
        TupleValueTypeSharedFlagSharedFlagTag,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_ATOMIC_INVALID_ARRAY_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtableFunctionBodyDecoderTestAtomicInvalidArrayTest>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtableFunctionBodyDecoderTestAtomicInvalidArrayTest {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_ATOMIC_INVALID_STRUCT_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtableFunctionBodyDecoderTestAtomicInvalidStructTest>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtableFunctionBodyDecoderTestAtomicInvalidStructTest {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_ATOMIC_RMW_INVALID_ARRAY_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtableFunctionBodyDecoderTestAtomicRMWInvalidArrayTest>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtableFunctionBodyDecoderTestAtomicRMWInvalidArrayTest {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_ATOMIC_RMW_INVALID_STRUCT_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtableFunctionBodyDecoderTestAtomicRMWInvalidStructTest>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtableFunctionBodyDecoderTestAtomicRMWInvalidStructTest {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_ON_BOTH_MEMORY_TYPES_64_BIT_OFFSET_ON_MEMORY32_TEST_VTABLE: rt::Const<(rt::VTable<ParameterizedTestFactoryVtable<FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory32Test, AddressType>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: ParameterizedTestFactoryVtable::<FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory32Test, AddressType> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test: |p0| unsafe {
        let p_ = (*p0).create_test();
        p_.raw()
    }, _of: PhantomData } },
));

pub static PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_ON_BOTH_MEMORY_TYPES_64_BIT_OFFSET_ON_MEMORY64_TEST_VTABLE: rt::Const<(rt::VTable<ParameterizedTestFactoryVtable<FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory64Test, AddressType>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: ParameterizedTestFactoryVtable::<FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory64Test, AddressType> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test: |p0| unsafe {
        let p_ = (*p0).create_test();
        p_.raw()
    }, _of: PhantomData } },
));

pub static PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_ON_BOTH_MEMORY_TYPES_ADDRESS_TYPES_TEST_VTABLE:
    rt::Const<(
        rt::VTable<
            ParameterizedTestFactoryVtable<FunctionBodyDecoderTestOnBothMemoryTypesAddressTypesTest, AddressType>,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<FunctionBodyDecoderTestOnBothMemoryTypesAddressTypesTest, AddressType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_ON_BOTH_MEMORY_TYPES_COPY_DIFFERENT_MEM_TYPES_TEST_VTABLE: rt::Const<(rt::VTable<ParameterizedTestFactoryVtable<FunctionBodyDecoderTestOnBothMemoryTypesCopyDifferentMemTypesTest, AddressType>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: ParameterizedTestFactoryVtable::<FunctionBodyDecoderTestOnBothMemoryTypesCopyDifferentMemTypesTest, AddressType> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test: |p0| unsafe {
        let p_ = (*p0).create_test();
        p_.raw()
    }, _of: PhantomData } },
));

pub static PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_ON_BOTH_MEMORY_TYPES_MEMORY_GROW_TEST_VTABLE:
    rt::Const<(
        rt::VTable<ParameterizedTestFactoryVtable<FunctionBodyDecoderTestOnBothMemoryTypesMemoryGrowTest, AddressType>>,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<FunctionBodyDecoderTestOnBothMemoryTypesMemoryGrowTest, AddressType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_ON_BOTH_MEMORY_TYPES_MEMORY_SIZE_TEST_VTABLE:
    rt::Const<(
        rt::VTable<ParameterizedTestFactoryVtable<FunctionBodyDecoderTestOnBothMemoryTypesMemorySizeTest, AddressType>>,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<FunctionBodyDecoderTestOnBothMemoryTypesMemorySizeTest, AddressType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_CALL_INDIRECT_TEST_VTABLE: rt::Const<
    (rt::VTable<ParameterizedTestFactoryVtable<FunctionBodyDecoderTestTable64Table64CallIndirectTest, AddressType>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<FunctionBodyDecoderTestTable64Table64CallIndirectTest, AddressType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_COPY_DIFFERENT_TYPES_TEST_VTABLE:
    rt::Const<(
        rt::VTable<
            ParameterizedTestFactoryVtable<FunctionBodyDecoderTestTable64Table64CopyDifferentTypesTest, AddressType>,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<FunctionBodyDecoderTestTable64Table64CopyDifferentTypesTest, AddressType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_COPY_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<FunctionBodyDecoderTestTable64Table64CopyTest, AddressType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<FunctionBodyDecoderTestTable64Table64CopyTest, AddressType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_FILL_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<FunctionBodyDecoderTestTable64Table64FillTest, AddressType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<FunctionBodyDecoderTestTable64Table64FillTest, AddressType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_GET_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<FunctionBodyDecoderTestTable64Table64GetTest, AddressType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<FunctionBodyDecoderTestTable64Table64GetTest, AddressType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_GROW_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<FunctionBodyDecoderTestTable64Table64GrowTest, AddressType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<FunctionBodyDecoderTestTable64Table64GrowTest, AddressType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_INIT_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<FunctionBodyDecoderTestTable64Table64InitTest, AddressType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<FunctionBodyDecoderTestTable64Table64InitTest, AddressType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_RETURN_CALL_INDIRECT_TEST_VTABLE:
    rt::Const<(
        rt::VTable<
            ParameterizedTestFactoryVtable<FunctionBodyDecoderTestTable64Table64ReturnCallIndirectTest, AddressType>,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<FunctionBodyDecoderTestTable64Table64ReturnCallIndirectTest, AddressType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_SET_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<FunctionBodyDecoderTestTable64Table64SetTest, AddressType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<FunctionBodyDecoderTestTable64Table64SetTest, AddressType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_SIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<FunctionBodyDecoderTestTable64Table64SizeTest, AddressType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<FunctionBodyDecoderTestTable64Table64SizeTest, AddressType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_PARAMETERIZED_MEMORY_PROTECTION_TEST_WITH_SIGNAL_HANDLING_TEST_SIGNAL_HANDLER_TEST_VTABLE: rt::Const<(rt::VTable<ParameterizedTestFactoryVtable<ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest, TupleBoolBool>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: ParameterizedTestFactoryVtable::<ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest, TupleBoolBool> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test: |p0| unsafe {
        let p_ = (*p0).create_test();
        p_.raw()
    }, _of: PhantomData } },
));

pub static PARAMETERIZED_TEST_FACTORY_TRAP_HANDLER_TEST_TEST_CRASH_IN_WASM_NO_PROTECTED_INSTRUCTION_TEST_VTABLE:
    rt::Const<(
        rt::VTable<
            ParameterizedTestFactoryVtable<TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest, TrapHandlerStyle>,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest, TrapHandlerStyle> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_TRAP_HANDLER_TEST_TEST_CRASH_IN_WASM_WRONG_CRASH_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<TrapHandlerTestTestCrashInWasmWrongCrashTypeTest, TrapHandlerStyle>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<TrapHandlerTestTestCrashInWasmWrongCrashTypeTest, TrapHandlerStyle> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_TRAP_HANDLER_TEST_TEST_RELEASE_HANDLER_DATA_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<TrapHandlerTestTestReleaseHandlerDataTest, TrapHandlerStyle>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<TrapHandlerTestTestReleaseHandlerDataTest, TrapHandlerStyle> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_TRAP_HANDLER_TEST_TEST_TRAP_HANDLER_RECOVERY_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<TrapHandlerTestTestTrapHandlerRecoveryTest, TrapHandlerStyle>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<TrapHandlerTestTestTrapHandlerRecoveryTest, TrapHandlerStyle> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_WASM_USE_COUNTER_TEST_MEMORY64_AND_REF_TYPES_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<WasmUseCounterTestMemory64AndRefTypesTest, CompileType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<WasmUseCounterTestMemory64AndRefTypesTest, CompileType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_WASM_USE_COUNTER_TEST_MEMORY64_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<WasmUseCounterTestMemory64Test, CompileType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<WasmUseCounterTestMemory64Test, CompileType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_WASM_USE_COUNTER_TEST_MEMORY64_TWICE_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<WasmUseCounterTestMemory64TwiceTest, CompileType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<WasmUseCounterTestMemory64TwiceTest, CompileType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_WASM_USE_COUNTER_TEST_REF_TEST_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<WasmUseCounterTestRefTestTest, CompileType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<WasmUseCounterTestRefTestTest, CompileType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_WASM_USE_COUNTER_TEST_SIMPLE_MODULE_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<WasmUseCounterTestSimpleModuleTest, CompileType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<WasmUseCounterTestSimpleModuleTest, CompileType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_FACTORY_WASM_USE_COUNTER_TEST_STRUCT_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestFactoryVtable<WasmUseCounterTestStructNewTest, CompileType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestFactoryVtable::<WasmUseCounterTestStructNewTest, CompileType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

impl TestMetaFactoryBase<i32> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_I32_VTABLE)), _of: PhantomData }
    }
}

impl TestMetaFactoryBase<path> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_PATH_VTABLE)), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn create_test_factory_path(&self, parameter: Ptr<path>) -> Ptr<TestFactoryBase> {
        Ptr::new(((*self.p().cast::<Ptr<TestMetaFactoryBaseVtable<path, *mut path>>>()).create_test_factory)(
            self.p().raw(),
            parameter.raw(),
        ))
    }
}

impl TestMetaFactoryBase<TupleBoolBool> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_BOOL_VTABLE)), _of: PhantomData }
    }
}

impl TestMetaFactoryBase<TupleI32TestCaseData> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_I32_TUPLE_VTABLE)), _of: PhantomData }
    }
}

impl TestMetaFactoryBase<TupleMachineRepresentationMachineRepresentation> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_MACHINE_REPRESENTATION_MACHINE_REPRESENTATION_VTABLE)),
            _of: PhantomData,
        }
    }
}

impl TestMetaFactoryBase<TupleMachineRepresentationMachineType> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_MACHINE_REPRESENTATION_MACHINE_TYPE_VTABLE)),
            _of: PhantomData,
        }
    }
}

impl TestMetaFactoryBase<TupleParameterType> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_PARAMETER_TYPE_VTABLE)), _of: PhantomData }
    }
}

impl TestMetaFactoryBase<tuple<ValueType, bool, SharedFlag>> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_VALUE_TYPE_BOOL_VTABLE)), _of: PhantomData }
    }
}

impl TestMetaFactoryBase<TupleValueTypeSharedFlagSharedFlagTag> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_VALUE_TYPE_SHARED_FLAG_VTABLE)), _of: PhantomData }
    }
}

impl TestMetaFactoryBase<FlagAndName> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_FLAG_AND_NAME_VTABLE)), _of: PhantomData }
    }
}

impl TestMetaFactoryBase<MachineType> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_MACHINE_TYPE_VTABLE)), _of: PhantomData }
    }
}

impl TestMetaFactoryBase<MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_MICROTASK_QUEUE_TEST_CONFIG_VTABLE)), _of: PhantomData }
    }
}

impl TestMetaFactoryBase<FunctionId> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_FUNCTION_ID_VTABLE)), _of: PhantomData }
    }
}

impl TestMetaFactoryBase<ElementAccess> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_ELEMENT_ACCESS_VTABLE)), _of: PhantomData }
    }
}

impl TestMetaFactoryBase<SharedOperator> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_SHARED_OPERATOR_VTABLE)), _of: PhantomData }
    }
}

impl TestMetaFactoryBase<js_operator_unittest::SharedOperator> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_SHARED_OPERATOR_2_VTABLE)), _of: PhantomData }
    }
}

impl TestMetaFactoryBase<PureOperator> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_PURE_OPERATOR_VTABLE)), _of: PhantomData }
    }
}

impl TestMetaFactoryBase<BinaryOperation> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_BINARY_OPERATION_VTABLE)), _of: PhantomData }
    }
}

impl TestMetaFactoryBase<LoadWithToInt64Extension> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_LOAD_WITH_TO_INT64_EXTENSION_VTABLE)),
            _of: PhantomData,
        }
    }
}

impl TestMetaFactoryBase<MachInst2> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_MACH_INST2_VTABLE)), _of: PhantomData }
    }
}

impl TestMetaFactoryBase<MemoryAccess> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_MEMORY_ACCESS_VTABLE)), _of: PhantomData }
    }
}

impl TestMetaFactoryBase<AddOrSub128> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_ADD_OR_SUB128_VTABLE)), _of: PhantomData }
    }
}

impl TestMetaFactoryBase<ArchShuffle> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_ARCH_SHUFFLE_VTABLE)), _of: PhantomData }
    }
}

impl TestMetaFactoryBase<BoundedLoop> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_BOUNDED_LOOP_VTABLE)), _of: PhantomData }
    }
}

impl TestMetaFactoryBase<BoundedPartialLoop> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_BOUNDED_PARTIAL_LOOP_VTABLE)), _of: PhantomData }
    }
}

impl TestMetaFactoryBase<OverflowBinopOp> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_OVERFLOW_BINOP_OP_VTABLE)), _of: PhantomData }
    }
}

impl TestMetaFactoryBase<ShuffleWithZeroInput> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_SHUFFLE_WITH_ZERO_INPUT_VTABLE)), _of: PhantomData }
    }
}

impl TestMetaFactoryBase<SwizzleConstants> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_SWIZZLE_CONSTANTS_VTABLE)), _of: PhantomData }
    }
}

impl TestMetaFactoryBase<AddressType> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_ADDRESS_TYPE_VTABLE)), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn create_test_factory_address_type(&self, parameter: AddressType) -> Ptr<TestFactoryBase> {
        Ptr::new(((*self.p().cast::<Ptr<TestMetaFactoryBaseVtable<AddressType, u8>>>()).create_test_factory)(
            self.p().raw(),
            parameter as u8,
        ))
    }
}

impl TestMetaFactoryBase<CompileType> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_COMPILE_TYPE_VTABLE)), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn create_test_factory_compile_type(&self, parameter: CompileType) -> Ptr<TestFactoryBase> {
        Ptr::new(((*self.p().cast::<Ptr<TestMetaFactoryBaseVtable<CompileType, u32>>>()).create_test_factory)(
            self.p().raw(),
            parameter as u32,
        ))
    }
}

impl TestMetaFactoryBase<TrapHandlerStyle> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(TEST_META_FACTORY_BASE_TRAP_HANDLER_STYLE_VTABLE)), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn create_test_factory_trap_handler_style(&self, parameter: TrapHandlerStyle) -> Ptr<TestFactoryBase> {
        Ptr::new(((*self.p().cast::<Ptr<TestMetaFactoryBaseVtable<TrapHandlerStyle, i32>>>()).create_test_factory)(
            self.p().raw(),
            parameter as i32,
        ))
    }
}

/// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
///
/// TestMetaFactoryBase is a base class for meta-factories that create
/// test factories for passing into make_and_register_test_info function.
pub static TEST_META_FACTORY_BASE_I32_VTABLE: rt::Const<(rt::VTable<TestMetaFactoryBaseVtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestMetaFactoryBaseVtable::<i32, i32> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            create_test_factory: |p0, p1| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static TEST_META_FACTORY_BASE_PATH_VTABLE: rt::Const<(rt::VTable<TestMetaFactoryBaseVtable<path, *mut path>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestMetaFactoryBaseVtable::<path, *mut path> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            create_test_factory: |p0, p1| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static TEST_META_FACTORY_BASE_BOOL_VTABLE: rt::Const<(rt::VTable<TestMetaFactoryBaseVtable<TupleBoolBool, u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestMetaFactoryBaseVtable::<TupleBoolBool, u16> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            create_test_factory: |p0, p1| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static TEST_META_FACTORY_BASE_I32_TUPLE_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryBaseVtable<TupleI32TestCaseData>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryBaseVtable::<TupleI32TestCaseData, TupleI32TestCaseData> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_BASE_MACHINE_REPRESENTATION_MACHINE_REPRESENTATION_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryBaseVtable<TupleMachineRepresentationMachineRepresentation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryBaseVtable::<
        TupleMachineRepresentationMachineRepresentation,
        TupleMachineRepresentationMachineRepresentation,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_BASE_MACHINE_REPRESENTATION_MACHINE_TYPE_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryBaseVtable<TupleMachineRepresentationMachineType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryBaseVtable::<TupleMachineRepresentationMachineType, TupleMachineRepresentationMachineType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_BASE_PARAMETER_TYPE_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryBaseVtable<TupleParameterType, usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryBaseVtable::<TupleParameterType, usize> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_BASE_VALUE_TYPE_BOOL_VTABLE: rt::Const<(rt::VTable<TestMetaFactoryBaseVtable_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestMetaFactoryBaseVtable_2 {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            create_test_factory: |p0, p1| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static TEST_META_FACTORY_BASE_VALUE_TYPE_SHARED_FLAG_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryBaseVtable<TupleValueTypeSharedFlagSharedFlagTag, usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryBaseVtable::<TupleValueTypeSharedFlagSharedFlagTag, usize> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_BASE_FLAG_AND_NAME_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryBaseVtable<FlagAndName>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryBaseVtable::<FlagAndName, FlagAndName> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_BASE_MACHINE_TYPE_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryBaseVtable<MachineType, u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryBaseVtable::<MachineType, u16> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_BASE_MICROTASK_QUEUE_TEST_CONFIG_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryBaseVtable<MicrotaskQueueTestConfig, u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryBaseVtable::<MicrotaskQueueTestConfig, u16> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_BASE_FUNCTION_ID_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryBaseVtable<FunctionId, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryBaseVtable::<FunctionId, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_BASE_ELEMENT_ACCESS_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryBaseVtable<ElementAccess>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryBaseVtable::<ElementAccess, ElementAccess> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_BASE_SHARED_OPERATOR_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryBaseVtable<SharedOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryBaseVtable::<SharedOperator, SharedOperator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_BASE_SHARED_OPERATOR_2_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryBaseVtable<js_operator_unittest::SharedOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryBaseVtable::<js_operator_unittest::SharedOperator, js_operator_unittest::SharedOperator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_BASE_PURE_OPERATOR_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryBaseVtable<PureOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryBaseVtable::<PureOperator, PureOperator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_BASE_BINARY_OPERATION_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryBaseVtable<BinaryOperation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryBaseVtable::<BinaryOperation, BinaryOperation> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_BASE_LOAD_WITH_TO_INT64_EXTENSION_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryBaseVtable<LoadWithToInt64Extension, usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryBaseVtable::<LoadWithToInt64Extension, usize> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_BASE_MACH_INST2_VTABLE: rt::Const<(rt::VTable<TestMetaFactoryBaseVtable<MachInst2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestMetaFactoryBaseVtable::<MachInst2, MachInst2> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            create_test_factory: |p0, p1| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static TEST_META_FACTORY_BASE_MEMORY_ACCESS_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryBaseVtable<MemoryAccess>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryBaseVtable::<MemoryAccess, MemoryAccess> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_BASE_ADD_OR_SUB128_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryBaseVtable<AddOrSub128, usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryBaseVtable::<AddOrSub128, usize> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_BASE_ARCH_SHUFFLE_VTABLE: rt::Const<
    (rt::VTable<TestMetaFactoryBaseVtable<ArchShuffle>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryBaseVtable::<ArchShuffle, ArchShuffle> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_BASE_BOUNDED_LOOP_VTABLE: rt::Const<
    (rt::VTable<TestMetaFactoryBaseVtable<BoundedLoop>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryBaseVtable::<BoundedLoop, BoundedLoop> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_BASE_BOUNDED_PARTIAL_LOOP_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryBaseVtable<BoundedPartialLoop>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryBaseVtable::<BoundedPartialLoop, BoundedPartialLoop> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_BASE_OVERFLOW_BINOP_OP_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryBaseVtable<OverflowBinopOp>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryBaseVtable::<OverflowBinopOp, OverflowBinopOp> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_BASE_SHUFFLE_WITH_ZERO_INPUT_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryBaseVtable<ShuffleWithZeroInput>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryBaseVtable::<ShuffleWithZeroInput, ShuffleWithZeroInput> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_BASE_SWIZZLE_CONSTANTS_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryBaseVtable<SwizzleConstants>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryBaseVtable::<SwizzleConstants, SwizzleConstants> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_BASE_ADDRESS_TYPE_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryBaseVtable<AddressType, u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryBaseVtable::<AddressType, u8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_BASE_COMPILE_TYPE_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryBaseVtable<CompileType, u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryBaseVtable::<CompileType, u32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_BASE_TRAP_HANDLER_STYLE_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryBaseVtable<TrapHandlerStyle, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryBaseVtable::<TrapHandlerStyle, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

impl TestMetaFactory<RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest, i32> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<i32>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_BOOLEAN_RETURNS_FALSE_OR_TRUE_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test, i32> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<i32>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_DOUBLE_RETURNS_VALUE_BETWEEN0_AND1_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<RandomNumberGeneratorTestNextIntWithMaxValueTest, i32> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<i32>::new(), _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_INT_WITH_MAX_VALUE_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<RandomNumberGeneratorTestNextSample0Test, i32> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<i32>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE0_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<RandomNumberGeneratorTestNextSample1Test, i32> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<i32>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE1_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<RandomNumberGeneratorTestNextSampleHalfTest, i32> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<i32>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_HALF_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<RandomNumberGeneratorTestNextSampleLessThanHalfTest, i32> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<i32>::new(), _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_LESS_THAN_HALF_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<RandomNumberGeneratorTestNextSampleMaxTest, i32> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<i32>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_MAX_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<RandomNumberGeneratorTestNextSampleMoreThanHalfTest, i32> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<i32>::new(), _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_MORE_THAN_HALF_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<RandomNumberGeneratorTestNextSampleSlow0Test, i32> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<i32>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW0_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<RandomNumberGeneratorTestNextSampleSlow1Test, i32> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<i32>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW1_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test, i32> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<i32>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_MAX1_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test, i32> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<i32>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_MAX2_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<RandomNumberGeneratorTestNextSampleSlowExcludedTest, i32> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<i32>::new(), _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<RandomNumberGeneratorTestNextSampleSlowHalfTest, i32> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<i32>::new(), _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_HALF_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest, i32> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<i32>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_LESS_THAN_HALF_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<RandomNumberGeneratorTestNextSampleSlowMaxTest, i32> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<i32>::new(), _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_MAX_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest, i32> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<i32>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_MORE_THAN_HALF_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest, FunctionId> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<FunctionId>::new(), _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(TEST_META_FACTORY_BYTECODE_VERIFIER_FORBIDDEN_RUNTIME_FUNCTION_TEST_BASIC_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest, FlagAndName> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<FlagAndName>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_EXPERIMENTAL_FLAG_IMPLICATION_TEST_TEST_EXPERIMENTAL_NOT_ENABLED_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest, FlagAndName> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<FlagAndName>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_EXPERIMENTAL_FLAG_IMPLICATION_TEST_TEST_UNSAFE_NOT_ENABLED_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<MicrotaskQueueTestBufferGrowthTest, MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<MicrotaskQueueTestConfig>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_MICROTASK_QUEUE_TEST_BUFFER_GROWTH_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<MicrotaskQueueTestDetachGlobalChainTest, MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<MicrotaskQueueTestConfig>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_CHAIN_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<MicrotaskQueueTestDetachGlobalEnqueueTest, MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<MicrotaskQueueTestConfig>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_ENQUEUE_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<MicrotaskQueueTestDetachGlobalHandlerContextTest, MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<MicrotaskQueueTestConfig>::new(), _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(TEST_META_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_HANDLER_CONTEXT_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<MicrotaskQueueTestDetachGlobalInactiveHandlerTest, MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<MicrotaskQueueTestConfig>::new(), _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(TEST_META_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_INACTIVE_HANDLER_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest, MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<MicrotaskQueueTestConfig>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_PROMISE_RESOLVE_THENABLE_JOB_TASK_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest, MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<MicrotaskQueueTestConfig>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RESOLVE_THENABLE_FOREIGN_THEN_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest, MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<MicrotaskQueueTestConfig>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RESOLVE_THENABLE_NATIVE_THEN_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<MicrotaskQueueTestDetachGlobalRunTest, MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<MicrotaskQueueTestConfig>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RUN_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<MicrotaskQueueTestEnqueueAndRunTest, MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<MicrotaskQueueTestConfig>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_MICROTASK_QUEUE_TEST_ENQUEUE_AND_RUN_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<MicrotaskQueueTestMicrotasksScopeTest, MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<MicrotaskQueueTestConfig>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_MICROTASK_QUEUE_TEST_MICROTASKS_SCOPE_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<MicrotaskQueueTestPromiseHandlerContextTest, MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<MicrotaskQueueTestConfig>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_MICROTASK_QUEUE_TEST_PROMISE_HANDLER_CONTEXT_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<MicrotaskQueueTestSetMicrotasksPolicyTest, MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<MicrotaskQueueTestConfig>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_MICROTASK_QUEUE_TEST_SET_MICROTASKS_POLICY_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<MicrotaskQueueTestVisitRootTest, MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<MicrotaskQueueTestConfig>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_MICROTASK_QUEUE_TEST_VISIT_ROOT_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<SlotConstraintTestSlotConstraintTest, TupleParameterType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<TupleParameterType>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_SLOT_CONSTRAINT_TEST_SLOT_CONSTRAINT_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<CommonSharedOperatorTestInstancesAreGloballySharedTest, SharedOperator> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<SharedOperator>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_COMMON_SHARED_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<CommonSharedOperatorTestNumberOfInputsAndOutputsTest, SharedOperator> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<SharedOperator>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_COMMON_SHARED_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<CommonSharedOperatorTestOpcodeIsCorrectTest, SharedOperator> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<SharedOperator>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_COMMON_SHARED_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<CommonSharedOperatorTestPropertiesTest, SharedOperator> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<SharedOperator>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_COMMON_SHARED_OPERATOR_TEST_PROPERTIES_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<JSSharedOperatorTestInstancesAreGloballySharedTest, js_operator_unittest::SharedOperator> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: TestMetaFactoryBase::<js_operator_unittest::SharedOperator>::new(), _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(TEST_META_FACTORY_JS_SHARED_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<JSSharedOperatorTestNumberOfInputsAndOutputsTest, js_operator_unittest::SharedOperator> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: TestMetaFactoryBase::<js_operator_unittest::SharedOperator>::new(), _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(TEST_META_FACTORY_JS_SHARED_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<JSSharedOperatorTestOpcodeIsCorrectTest, js_operator_unittest::SharedOperator> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: TestMetaFactoryBase::<js_operator_unittest::SharedOperator>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_JS_SHARED_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<JSSharedOperatorTestPropertiesTest, js_operator_unittest::SharedOperator> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: TestMetaFactoryBase::<js_operator_unittest::SharedOperator>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_JS_SHARED_OPERATOR_TEST_PROPERTIES_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<MachineLoadOperatorTestInstancesAreGloballySharedTest, TupleMachineRepresentationMachineType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: TestMetaFactoryBase::<TupleMachineRepresentationMachineType>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_MACHINE_LOAD_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<MachineLoadOperatorTestNumberOfInputsAndOutputsTest, TupleMachineRepresentationMachineType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: TestMetaFactoryBase::<TupleMachineRepresentationMachineType>::new(), _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(TEST_META_FACTORY_MACHINE_LOAD_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<MachineLoadOperatorTestOpcodeIsCorrectTest, TupleMachineRepresentationMachineType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: TestMetaFactoryBase::<TupleMachineRepresentationMachineType>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_MACHINE_LOAD_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<MachineLoadOperatorTestParameterIsCorrectTest, TupleMachineRepresentationMachineType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: TestMetaFactoryBase::<TupleMachineRepresentationMachineType>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_MACHINE_LOAD_OPERATOR_TEST_PARAMETER_IS_CORRECT_TEST_VTABLE));
        this
    }
}

impl
    TestMetaFactory<
        MachineStoreOperatorTestInstancesAreGloballySharedTest,
        TupleMachineRepresentationMachineRepresentation,
    >
{
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: TestMetaFactoryBase::<TupleMachineRepresentationMachineRepresentation>::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_MACHINE_STORE_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE
        ));
        this
    }
}

impl
    TestMetaFactory<
        MachineStoreOperatorTestNumberOfInputsAndOutputsTest,
        TupleMachineRepresentationMachineRepresentation,
    >
{
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: TestMetaFactoryBase::<TupleMachineRepresentationMachineRepresentation>::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_MACHINE_STORE_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<MachineStoreOperatorTestOpcodeIsCorrectTest, TupleMachineRepresentationMachineRepresentation> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: TestMetaFactoryBase::<TupleMachineRepresentationMachineRepresentation>::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_MACHINE_STORE_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<MachineStoreOperatorTestParameterIsCorrectTest, TupleMachineRepresentationMachineRepresentation> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: TestMetaFactoryBase::<TupleMachineRepresentationMachineRepresentation>::new(),
            _of: PhantomData,
        };
        this.vptr =
            Ptr::new(rt::table!(TEST_META_FACTORY_MACHINE_STORE_OPERATOR_TEST_PARAMETER_IS_CORRECT_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<SimplifiedElementAccessOperatorTestLoadElementTest, ElementAccess> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<ElementAccess>::new(), _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(TEST_META_FACTORY_SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_LOAD_ELEMENT_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<SimplifiedElementAccessOperatorTestStoreElementTest, ElementAccess> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<ElementAccess>::new(), _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(TEST_META_FACTORY_SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_STORE_ELEMENT_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<SimplifiedPureOperatorTestInstancesAreGloballySharedTest, PureOperator> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<PureOperator>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_SIMPLIFIED_PURE_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest, PureOperator> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<PureOperator>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_SIMPLIFIED_PURE_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<SimplifiedPureOperatorTestOpcodeIsCorrectTest, PureOperator> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<PureOperator>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_SIMPLIFIED_PURE_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<SimplifiedPureOperatorTestPropertiesTest, PureOperator> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<PureOperator>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_SIMPLIFIED_PURE_OPERATOR_TEST_PROPERTIES_TEST_VTABLE));
        this
    }
}

impl
    TestMetaFactory<
        TurboshaftInstructionSelectorChangeInt32ToInt64TestChangeInt32ToInt64WithLoadTest,
        LoadWithToInt64Extension,
    >
{
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<LoadWithToInt64Extension>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_CHANGE_INT32_TO_INT64_TEST_CHANGE_INT32_TO_INT64_WITH_LOAD_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<TurboshaftInstructionSelectorChangeUint32ToUint64TestChangeUint32ToUint64Test, BinaryOperation> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<BinaryOperation>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_CHANGE_UINT32_TO_UINT64_TEST_CHANGE_UINT32_TO_UINT64_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<TurboshaftInstructionSelectorElidedChangeUint32ToUint64TestParameterTest, MachInst2> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<MachInst2>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_ELIDED_CHANGE_UINT32_TO_UINT64_TEST_PARAMETER_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<TurboshaftInstructionSelectorMemoryAccessTestLoadWithParametersTest, MemoryAccess> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<MemoryAccess>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_MEMORY_ACCESS_TEST_LOAD_WITH_PARAMETERS_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<TurboshaftInstructionSelectorMemoryAccessTestStoreWithParametersTest, MemoryAccess> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<MemoryAccess>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_MEMORY_ACCESS_TEST_STORE_WITH_PARAMETERS_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest, BoundedLoop> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<BoundedLoop>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_LOOP_UNROLLING_ANALYZER_LARGE_LOOP_TEST_LARGE_LOOP_ITER_COUNT_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest, BoundedLoop> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<BoundedLoop>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_LOOP_UNROLLING_ANALYZER_OVERFLOW_TEST_LARGE_LOOP_ITER_COUNT_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest, BoundedPartialLoop> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<BoundedPartialLoop>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_LOOP_UNROLLING_ANALYZER_PARTIAL_UNROLL_TEST_PARTIAL_UNROLL_COUNT_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest, BoundedLoop> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<BoundedLoop>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_LOOP_UNROLLING_ANALYZER_SMALL_LOOP_TEST_EXACT_LOOP_ITER_COUNT_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128AliasingTest, AddOrSub128> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<AddOrSub128>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_ADD_SUB128_TEST_WORD64_ADD_SUB128_ALIASING_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128ImmediateTest, AddOrSub128> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<AddOrSub128>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_ADD_SUB128_TEST_WORD64_ADD_SUB128_IMMEDIATE_TEST_VTABLE
        ));
        this
    }
}

impl
    TestMetaFactory<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128UsesSameLoadForBothHalvesTest, AddOrSub128>
{
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<AddOrSub128>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_ADD_SUB128_TEST_WORD64_ADD_SUB128_USES_SAME_LOAD_FOR_BOTH_HALVES_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithBothMemoryOperandsTest, AddOrSub128> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<AddOrSub128>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_ADD_SUB128_TEST_WORD64_ADD_SUB128_WITH_BOTH_MEMORY_OPERANDS_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithMemoryOperandHighTest, AddOrSub128> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<AddOrSub128>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_ADD_SUB128_TEST_WORD64_ADD_SUB128_WITH_MEMORY_OPERAND_HIGH_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128Test, AddOrSub128> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<AddOrSub128>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_ADD_SUB128_TEST_WORD64_ADD_SUB128_TEST_VTABLE
        ));
        this
    }
}

impl
    TestMetaFactory<TurboshaftInstructionSelectorBranchIfOverflowTestBranchIfNotZeroWithParametersTest, OverflowBinopOp>
{
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<OverflowBinopOp>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_BRANCH_IF_OVERFLOW_TEST_BRANCH_IF_NOT_ZERO_WITH_PARAMETERS_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<TurboshaftInstructionSelectorBranchIfOverflowTestBranchIfOverflowWithLoopTest, OverflowBinopOp> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<OverflowBinopOp>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_BRANCH_IF_OVERFLOW_TEST_BRANCH_IF_OVERFLOW_WITH_LOOP_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<TurboshaftInstructionSelectorBranchIfOverflowTestBranchIfZeroWithParametersTest, OverflowBinopOp> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<OverflowBinopOp>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_BRANCH_IF_OVERFLOW_TEST_BRANCH_IF_ZERO_WITH_PARAMETERS_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<TurboshaftInstructionSelectorPhiTestDoublenessTest, MachineType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<MachineType>::new(), _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_DOUBLENESS_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<TurboshaftInstructionSelectorPhiTestReferencenessTest, MachineType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<MachineType>::new(), _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_REFERENCENESS_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<TurboshaftInstructionSelectorPhiTestSingleInputTest, MachineType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<MachineType>::new(), _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_SINGLE_INPUT_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<TurboshaftInstructionSelectorSIMDArchShuffleTestSIMDArchShuffleTest, ArchShuffle> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<ArchShuffle>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_SIMD_ARCH_SHUFFLE_TEST_SIMD_ARCH_SHUFFLE_TEST_VTABLE
        ));
        this
    }
}

impl
    TestMetaFactory<
        TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTestSIMDShuffleWithZeroInputTestTest,
        ShuffleWithZeroInput,
    >
{
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<ShuffleWithZeroInput>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_SIMD_SHUFFLE_WITH_ZERO_INPUT_TEST_SIMD_SHUFFLE_WITH_ZERO_INPUT_TEST_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<TurboshaftInstructionSelectorSIMDSwizzleConstantTestSimdSwizzleConstantTest, SwizzleConstants> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<SwizzleConstants>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_SIMD_SWIZZLE_CONSTANT_TEST_SIMD_SWIZZLE_CONSTANT_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<BytecodeGeneratorTestCompilationMatchesExpectationTest, path> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<path>::new(), _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(TEST_META_FACTORY_BYTECODE_GENERATOR_TEST_COMPILATION_MATCHES_EXPECTATION_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<BytecodeGeneratorTestExpectationNonEmptyTest, path> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<path>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_BYTECODE_GENERATOR_TEST_EXPECTATION_NON_EMPTY_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<SourcePositionTestSourcePositionsEquivalentTest, TupleI32TestCaseData> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<TupleI32TestCaseData>::new(), _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(TEST_META_FACTORY_SOURCE_POSITION_TEST_SOURCE_POSITIONS_EQUIVALENT_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<FunctionBodyDecoderTestAtomicInvalidPackedArrayTest, TupleValueTypeSharedFlagSharedFlagTag> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: TestMetaFactoryBase::<TupleValueTypeSharedFlagSharedFlagTag>::new(), _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_ATOMIC_INVALID_PACKED_ARRAY_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<FunctionBodyDecoderTestAtomicInvalidPackedStructTest, TupleValueTypeSharedFlagSharedFlagTag> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: TestMetaFactoryBase::<TupleValueTypeSharedFlagSharedFlagTag>::new(), _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_ATOMIC_INVALID_PACKED_STRUCT_TEST_VTABLE));
        this
    }
}

impl TestMetaFactoryFunctionBodyDecoderTestAtomicInvalidArrayTest {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: TestMetaFactoryBase::<tuple<ValueType, bool, SharedFlag>>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_ATOMIC_INVALID_ARRAY_TEST_VTABLE));
        this
    }
}

impl TestMetaFactoryFunctionBodyDecoderTestAtomicInvalidStructTest {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: TestMetaFactoryBase::<tuple<ValueType, bool, SharedFlag>>::new(), _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_ATOMIC_INVALID_STRUCT_TEST_VTABLE));
        this
    }
}

impl TestMetaFactoryFunctionBodyDecoderTestAtomicRMWInvalidArrayTest {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: TestMetaFactoryBase::<tuple<ValueType, bool, SharedFlag>>::new(), _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_ATOMIC_RMW_INVALID_ARRAY_TEST_VTABLE));
        this
    }
}

impl TestMetaFactoryFunctionBodyDecoderTestAtomicRMWInvalidStructTest {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: TestMetaFactoryBase::<tuple<ValueType, bool, SharedFlag>>::new(), _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_ATOMIC_RMW_INVALID_STRUCT_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory32Test, AddressType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<AddressType>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_ON_BOTH_MEMORY_TYPES_64_BIT_OFFSET_ON_MEMORY32_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory64Test, AddressType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<AddressType>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_ON_BOTH_MEMORY_TYPES_64_BIT_OFFSET_ON_MEMORY64_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<FunctionBodyDecoderTestOnBothMemoryTypesAddressTypesTest, AddressType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<AddressType>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_ON_BOTH_MEMORY_TYPES_ADDRESS_TYPES_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<FunctionBodyDecoderTestOnBothMemoryTypesCopyDifferentMemTypesTest, AddressType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<AddressType>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_ON_BOTH_MEMORY_TYPES_COPY_DIFFERENT_MEM_TYPES_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<FunctionBodyDecoderTestOnBothMemoryTypesMemoryGrowTest, AddressType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<AddressType>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_ON_BOTH_MEMORY_TYPES_MEMORY_GROW_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<FunctionBodyDecoderTestOnBothMemoryTypesMemorySizeTest, AddressType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<AddressType>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_ON_BOTH_MEMORY_TYPES_MEMORY_SIZE_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<FunctionBodyDecoderTestTable64Table64CallIndirectTest, AddressType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<AddressType>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_CALL_INDIRECT_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<FunctionBodyDecoderTestTable64Table64CopyDifferentTypesTest, AddressType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<AddressType>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_COPY_DIFFERENT_TYPES_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<FunctionBodyDecoderTestTable64Table64CopyTest, AddressType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<AddressType>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_COPY_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<FunctionBodyDecoderTestTable64Table64FillTest, AddressType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<AddressType>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_FILL_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<FunctionBodyDecoderTestTable64Table64GetTest, AddressType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<AddressType>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_GET_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<FunctionBodyDecoderTestTable64Table64GrowTest, AddressType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<AddressType>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_GROW_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<FunctionBodyDecoderTestTable64Table64InitTest, AddressType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<AddressType>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_INIT_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<FunctionBodyDecoderTestTable64Table64ReturnCallIndirectTest, AddressType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<AddressType>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_RETURN_CALL_INDIRECT_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<FunctionBodyDecoderTestTable64Table64SetTest, AddressType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<AddressType>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_SET_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<FunctionBodyDecoderTestTable64Table64SizeTest, AddressType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<AddressType>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_SIZE_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest, TupleBoolBool> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<TupleBoolBool>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_PARAMETERIZED_MEMORY_PROTECTION_TEST_WITH_SIGNAL_HANDLING_TEST_SIGNAL_HANDLER_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest, TrapHandlerStyle> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<TrapHandlerStyle>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(
            TEST_META_FACTORY_TRAP_HANDLER_TEST_TEST_CRASH_IN_WASM_NO_PROTECTED_INSTRUCTION_TEST_VTABLE
        ));
        this
    }
}

impl TestMetaFactory<TrapHandlerTestTestCrashInWasmWrongCrashTypeTest, TrapHandlerStyle> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<TrapHandlerStyle>::new(), _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(TEST_META_FACTORY_TRAP_HANDLER_TEST_TEST_CRASH_IN_WASM_WRONG_CRASH_TYPE_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<TrapHandlerTestTestReleaseHandlerDataTest, TrapHandlerStyle> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<TrapHandlerStyle>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_TRAP_HANDLER_TEST_TEST_RELEASE_HANDLER_DATA_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<TrapHandlerTestTestTrapHandlerRecoveryTest, TrapHandlerStyle> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<TrapHandlerStyle>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_TRAP_HANDLER_TEST_TEST_TRAP_HANDLER_RECOVERY_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<WasmUseCounterTestMemory64AndRefTypesTest, CompileType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<CompileType>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_WASM_USE_COUNTER_TEST_MEMORY64_AND_REF_TYPES_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<WasmUseCounterTestMemory64Test, CompileType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<CompileType>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_WASM_USE_COUNTER_TEST_MEMORY64_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<WasmUseCounterTestMemory64TwiceTest, CompileType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<CompileType>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_WASM_USE_COUNTER_TEST_MEMORY64_TWICE_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<WasmUseCounterTestRefTestTest, CompileType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<CompileType>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_WASM_USE_COUNTER_TEST_REF_TEST_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<WasmUseCounterTestSimpleModuleTest, CompileType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<CompileType>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_WASM_USE_COUNTER_TEST_SIMPLE_MODULE_TEST_VTABLE));
        this
    }
}

impl TestMetaFactory<WasmUseCounterTestStructNewTest, CompileType> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestMetaFactoryBase::<CompileType>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_META_FACTORY_WASM_USE_COUNTER_TEST_STRUCT_NEW_TEST_VTABLE));
        this
    }
}

/// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
///
/// TestMetaFactory creates test factories for passing into
/// make_and_register_test_info function. Since make_and_register_test_info receives
/// ownership of test factory pointer, same factory object cannot be passed
/// into that method twice. But ParameterizedTestSuiteInfo is going to call
/// it for each Test/Parameter value combination. Thus it needs meta factory
/// creator class.
pub static TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_BOOLEAN_RETURNS_FALSE_OR_TRUE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest, i32, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_DOUBLE_RETURNS_VALUE_BETWEEN0_AND1_TEST_VTABLE:
    rt::Const<
        (rt::VTable<TestMetaFactoryVtable<RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test, i32>>,),
    > = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test, i32, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_INT_WITH_MAX_VALUE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<RandomNumberGeneratorTestNextIntWithMaxValueTest, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<RandomNumberGeneratorTestNextIntWithMaxValueTest, i32, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE0_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<RandomNumberGeneratorTestNextSample0Test, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<RandomNumberGeneratorTestNextSample0Test, i32, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE1_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<RandomNumberGeneratorTestNextSample1Test, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<RandomNumberGeneratorTestNextSample1Test, i32, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_HALF_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<RandomNumberGeneratorTestNextSampleHalfTest, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<RandomNumberGeneratorTestNextSampleHalfTest, i32, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_LESS_THAN_HALF_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<RandomNumberGeneratorTestNextSampleLessThanHalfTest, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<RandomNumberGeneratorTestNextSampleLessThanHalfTest, i32, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<RandomNumberGeneratorTestNextSampleMaxTest, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<RandomNumberGeneratorTestNextSampleMaxTest, i32, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_MORE_THAN_HALF_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<RandomNumberGeneratorTestNextSampleMoreThanHalfTest, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<RandomNumberGeneratorTestNextSampleMoreThanHalfTest, i32, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW0_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<RandomNumberGeneratorTestNextSampleSlow0Test, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<RandomNumberGeneratorTestNextSampleSlow0Test, i32, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW1_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<RandomNumberGeneratorTestNextSampleSlow1Test, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<RandomNumberGeneratorTestNextSampleSlow1Test, i32, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_MAX1_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test, i32, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_MAX2_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test, i32, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_EXCLUDED_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<RandomNumberGeneratorTestNextSampleSlowExcludedTest, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<RandomNumberGeneratorTestNextSampleSlowExcludedTest, i32, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_HALF_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<RandomNumberGeneratorTestNextSampleSlowHalfTest, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<RandomNumberGeneratorTestNextSampleSlowHalfTest, i32, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_LESS_THAN_HALF_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest, i32, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<RandomNumberGeneratorTestNextSampleSlowMaxTest, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<RandomNumberGeneratorTestNextSampleSlowMaxTest, i32, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_RANDOM_NUMBER_GENERATOR_TEST_NEXT_SAMPLE_SLOW_MORE_THAN_HALF_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest, i32, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_BYTECODE_VERIFIER_FORBIDDEN_RUNTIME_FUNCTION_TEST_BASIC_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest, FunctionId, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest, FunctionId, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(FunctionId::from_raw(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_EXPERIMENTAL_FLAG_IMPLICATION_TEST_TEST_EXPERIMENTAL_NOT_ENABLED_TEST_VTABLE: rt::Const<
    (rt::VTable<TestMetaFactoryVtable<ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest, FlagAndName>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<
        ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest,
        FlagAndName,
        FlagAndName,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_EXPERIMENTAL_FLAG_IMPLICATION_TEST_TEST_UNSAFE_NOT_ENABLED_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest, FlagAndName>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest, FlagAndName, FlagAndName> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_MICROTASK_QUEUE_TEST_BUFFER_GROWTH_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<MicrotaskQueueTestBufferGrowthTest, MicrotaskQueueTestConfig, u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<MicrotaskQueueTestBufferGrowthTest, MicrotaskQueueTestConfig, u16> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_CHAIN_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<MicrotaskQueueTestDetachGlobalChainTest, MicrotaskQueueTestConfig, u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<MicrotaskQueueTestDetachGlobalChainTest, MicrotaskQueueTestConfig, u16> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_ENQUEUE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<MicrotaskQueueTestDetachGlobalEnqueueTest, MicrotaskQueueTestConfig, u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<MicrotaskQueueTestDetachGlobalEnqueueTest, MicrotaskQueueTestConfig, u16> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_HANDLER_CONTEXT_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<MicrotaskQueueTestDetachGlobalHandlerContextTest, MicrotaskQueueTestConfig, u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<MicrotaskQueueTestDetachGlobalHandlerContextTest, MicrotaskQueueTestConfig, u16> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_INACTIVE_HANDLER_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<MicrotaskQueueTestDetachGlobalInactiveHandlerTest, MicrotaskQueueTestConfig, u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<MicrotaskQueueTestDetachGlobalInactiveHandlerTest, MicrotaskQueueTestConfig, u16> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_PROMISE_RESOLVE_THENABLE_JOB_TASK_TEST_VTABLE:
    rt::Const<(
        rt::VTable<
            TestMetaFactoryVtable<
                MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest,
                MicrotaskQueueTestConfig,
                u16,
            >,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<
        MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest,
        MicrotaskQueueTestConfig,
        u16,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RESOLVE_THENABLE_FOREIGN_THEN_TEST_VTABLE: rt::Const<
    (
        rt::VTable<
            TestMetaFactoryVtable<
                MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest,
                MicrotaskQueueTestConfig,
                u16,
            >,
        >,
    ),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<
        MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest,
        MicrotaskQueueTestConfig,
        u16,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RESOLVE_THENABLE_NATIVE_THEN_TEST_VTABLE: rt::Const<(
    rt::VTable<
        TestMetaFactoryVtable<
            MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest,
            MicrotaskQueueTestConfig,
            u16,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<
        MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest,
        MicrotaskQueueTestConfig,
        u16,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RUN_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<MicrotaskQueueTestDetachGlobalRunTest, MicrotaskQueueTestConfig, u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<MicrotaskQueueTestDetachGlobalRunTest, MicrotaskQueueTestConfig, u16> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_MICROTASK_QUEUE_TEST_ENQUEUE_AND_RUN_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<MicrotaskQueueTestEnqueueAndRunTest, MicrotaskQueueTestConfig, u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<MicrotaskQueueTestEnqueueAndRunTest, MicrotaskQueueTestConfig, u16> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_MICROTASK_QUEUE_TEST_MICROTASKS_SCOPE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<MicrotaskQueueTestMicrotasksScopeTest, MicrotaskQueueTestConfig, u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<MicrotaskQueueTestMicrotasksScopeTest, MicrotaskQueueTestConfig, u16> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_MICROTASK_QUEUE_TEST_PROMISE_HANDLER_CONTEXT_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<MicrotaskQueueTestPromiseHandlerContextTest, MicrotaskQueueTestConfig, u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<MicrotaskQueueTestPromiseHandlerContextTest, MicrotaskQueueTestConfig, u16> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_MICROTASK_QUEUE_TEST_SET_MICROTASKS_POLICY_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<MicrotaskQueueTestSetMicrotasksPolicyTest, MicrotaskQueueTestConfig, u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<MicrotaskQueueTestSetMicrotasksPolicyTest, MicrotaskQueueTestConfig, u16> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_MICROTASK_QUEUE_TEST_VISIT_ROOT_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<MicrotaskQueueTestVisitRootTest, MicrotaskQueueTestConfig, u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<MicrotaskQueueTestVisitRootTest, MicrotaskQueueTestConfig, u16> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_SLOT_CONSTRAINT_TEST_SLOT_CONSTRAINT_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<SlotConstraintTestSlotConstraintTest, TupleParameterType, usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<SlotConstraintTestSlotConstraintTest, TupleParameterType, usize> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_COMMON_SHARED_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<CommonSharedOperatorTestInstancesAreGloballySharedTest, SharedOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<
        CommonSharedOperatorTestInstancesAreGloballySharedTest,
        SharedOperator,
        SharedOperator,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_COMMON_SHARED_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<CommonSharedOperatorTestNumberOfInputsAndOutputsTest, SharedOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<
        CommonSharedOperatorTestNumberOfInputsAndOutputsTest,
        SharedOperator,
        SharedOperator,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_COMMON_SHARED_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<CommonSharedOperatorTestOpcodeIsCorrectTest, SharedOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<CommonSharedOperatorTestOpcodeIsCorrectTest, SharedOperator, SharedOperator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_COMMON_SHARED_OPERATOR_TEST_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<CommonSharedOperatorTestPropertiesTest, SharedOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<CommonSharedOperatorTestPropertiesTest, SharedOperator, SharedOperator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_JS_SHARED_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE: rt::Const<(
    rt::VTable<
        TestMetaFactoryVtable<JSSharedOperatorTestInstancesAreGloballySharedTest, js_operator_unittest::SharedOperator>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<
        JSSharedOperatorTestInstancesAreGloballySharedTest,
        js_operator_unittest::SharedOperator,
        js_operator_unittest::SharedOperator,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_JS_SHARED_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE: rt::Const<(
    rt::VTable<
        TestMetaFactoryVtable<JSSharedOperatorTestNumberOfInputsAndOutputsTest, js_operator_unittest::SharedOperator>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<
        JSSharedOperatorTestNumberOfInputsAndOutputsTest,
        js_operator_unittest::SharedOperator,
        js_operator_unittest::SharedOperator,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_JS_SHARED_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<JSSharedOperatorTestOpcodeIsCorrectTest, js_operator_unittest::SharedOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<
        JSSharedOperatorTestOpcodeIsCorrectTest,
        js_operator_unittest::SharedOperator,
        js_operator_unittest::SharedOperator,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_JS_SHARED_OPERATOR_TEST_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<JSSharedOperatorTestPropertiesTest, js_operator_unittest::SharedOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<
        JSSharedOperatorTestPropertiesTest,
        js_operator_unittest::SharedOperator,
        js_operator_unittest::SharedOperator,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_MACHINE_LOAD_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE: rt::Const<(
    rt::VTable<
        TestMetaFactoryVtable<
            MachineLoadOperatorTestInstancesAreGloballySharedTest,
            TupleMachineRepresentationMachineType,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<
        MachineLoadOperatorTestInstancesAreGloballySharedTest,
        TupleMachineRepresentationMachineType,
        TupleMachineRepresentationMachineType,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_MACHINE_LOAD_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE: rt::Const<(
    rt::VTable<
        TestMetaFactoryVtable<
            MachineLoadOperatorTestNumberOfInputsAndOutputsTest,
            TupleMachineRepresentationMachineType,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<
        MachineLoadOperatorTestNumberOfInputsAndOutputsTest,
        TupleMachineRepresentationMachineType,
        TupleMachineRepresentationMachineType,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_MACHINE_LOAD_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<
        TestMetaFactoryVtable<MachineLoadOperatorTestOpcodeIsCorrectTest, TupleMachineRepresentationMachineType>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<
        MachineLoadOperatorTestOpcodeIsCorrectTest,
        TupleMachineRepresentationMachineType,
        TupleMachineRepresentationMachineType,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_MACHINE_LOAD_OPERATOR_TEST_PARAMETER_IS_CORRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<
        TestMetaFactoryVtable<MachineLoadOperatorTestParameterIsCorrectTest, TupleMachineRepresentationMachineType>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<
        MachineLoadOperatorTestParameterIsCorrectTest,
        TupleMachineRepresentationMachineType,
        TupleMachineRepresentationMachineType,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_MACHINE_STORE_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE: rt::Const<(
    rt::VTable<
        TestMetaFactoryVtable<
            MachineStoreOperatorTestInstancesAreGloballySharedTest,
            TupleMachineRepresentationMachineRepresentation,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<
        MachineStoreOperatorTestInstancesAreGloballySharedTest,
        TupleMachineRepresentationMachineRepresentation,
        TupleMachineRepresentationMachineRepresentation,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_MACHINE_STORE_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE: rt::Const<(
    rt::VTable<
        TestMetaFactoryVtable<
            MachineStoreOperatorTestNumberOfInputsAndOutputsTest,
            TupleMachineRepresentationMachineRepresentation,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<
        MachineStoreOperatorTestNumberOfInputsAndOutputsTest,
        TupleMachineRepresentationMachineRepresentation,
        TupleMachineRepresentationMachineRepresentation,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_MACHINE_STORE_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<
        TestMetaFactoryVtable<
            MachineStoreOperatorTestOpcodeIsCorrectTest,
            TupleMachineRepresentationMachineRepresentation,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<
        MachineStoreOperatorTestOpcodeIsCorrectTest,
        TupleMachineRepresentationMachineRepresentation,
        TupleMachineRepresentationMachineRepresentation,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_MACHINE_STORE_OPERATOR_TEST_PARAMETER_IS_CORRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<
        TestMetaFactoryVtable<
            MachineStoreOperatorTestParameterIsCorrectTest,
            TupleMachineRepresentationMachineRepresentation,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<
        MachineStoreOperatorTestParameterIsCorrectTest,
        TupleMachineRepresentationMachineRepresentation,
        TupleMachineRepresentationMachineRepresentation,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_LOAD_ELEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<SimplifiedElementAccessOperatorTestLoadElementTest, ElementAccess>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<SimplifiedElementAccessOperatorTestLoadElementTest, ElementAccess, ElementAccess> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_STORE_ELEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<SimplifiedElementAccessOperatorTestStoreElementTest, ElementAccess>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<SimplifiedElementAccessOperatorTestStoreElementTest, ElementAccess, ElementAccess> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_SIMPLIFIED_PURE_OPERATOR_TEST_INSTANCES_ARE_GLOBALLY_SHARED_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<SimplifiedPureOperatorTestInstancesAreGloballySharedTest, PureOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<
        SimplifiedPureOperatorTestInstancesAreGloballySharedTest,
        PureOperator,
        PureOperator,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_SIMPLIFIED_PURE_OPERATOR_TEST_NUMBER_OF_INPUTS_AND_OUTPUTS_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest, PureOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest, PureOperator, PureOperator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_SIMPLIFIED_PURE_OPERATOR_TEST_OPCODE_IS_CORRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<SimplifiedPureOperatorTestOpcodeIsCorrectTest, PureOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<SimplifiedPureOperatorTestOpcodeIsCorrectTest, PureOperator, PureOperator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_SIMPLIFIED_PURE_OPERATOR_TEST_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<SimplifiedPureOperatorTestPropertiesTest, PureOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<SimplifiedPureOperatorTestPropertiesTest, PureOperator, PureOperator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_CHANGE_INT32_TO_INT64_TEST_CHANGE_INT32_TO_INT64_WITH_LOAD_TEST_VTABLE: rt::Const<(rt::VTable<TestMetaFactoryVtable<TurboshaftInstructionSelectorChangeInt32ToInt64TestChangeInt32ToInt64WithLoadTest, LoadWithToInt64Extension, usize>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: TestMetaFactoryVtable::<TurboshaftInstructionSelectorChangeInt32ToInt64TestChangeInt32ToInt64WithLoadTest, LoadWithToInt64Extension, usize> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test_factory: |p0, p1| unsafe {
        let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
        p_.raw()
    }, _of: PhantomData } },
));

pub static TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_CHANGE_UINT32_TO_UINT64_TEST_CHANGE_UINT32_TO_UINT64_TEST_VTABLE: rt::Const<(rt::VTable<TestMetaFactoryVtable<TurboshaftInstructionSelectorChangeUint32ToUint64TestChangeUint32ToUint64Test, BinaryOperation>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: TestMetaFactoryVtable::<TurboshaftInstructionSelectorChangeUint32ToUint64TestChangeUint32ToUint64Test, BinaryOperation, BinaryOperation> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test_factory: |p0, p1| unsafe {
        let p_ = (*p0).create_test_factory(p1);
        p_.raw()
    }, _of: PhantomData } },
));

pub static TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_ELIDED_CHANGE_UINT32_TO_UINT64_TEST_PARAMETER_TEST_VTABLE: rt::Const<(rt::VTable<TestMetaFactoryVtable<TurboshaftInstructionSelectorElidedChangeUint32ToUint64TestParameterTest, MachInst2>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: TestMetaFactoryVtable::<TurboshaftInstructionSelectorElidedChangeUint32ToUint64TestParameterTest, MachInst2, MachInst2> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test_factory: |p0, p1| unsafe {
        let p_ = (*p0).create_test_factory(p1);
        p_.raw()
    }, _of: PhantomData } },
));

pub static TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_MEMORY_ACCESS_TEST_LOAD_WITH_PARAMETERS_TEST_VTABLE:
    rt::Const<(
        rt::VTable<
            TestMetaFactoryVtable<TurboshaftInstructionSelectorMemoryAccessTestLoadWithParametersTest, MemoryAccess>,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<
        TurboshaftInstructionSelectorMemoryAccessTestLoadWithParametersTest,
        MemoryAccess,
        MemoryAccess,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_MEMORY_ACCESS_TEST_STORE_WITH_PARAMETERS_TEST_VTABLE:
    rt::Const<(
        rt::VTable<
            TestMetaFactoryVtable<TurboshaftInstructionSelectorMemoryAccessTestStoreWithParametersTest, MemoryAccess>,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<
        TurboshaftInstructionSelectorMemoryAccessTestStoreWithParametersTest,
        MemoryAccess,
        MemoryAccess,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_LOOP_UNROLLING_ANALYZER_LARGE_LOOP_TEST_LARGE_LOOP_ITER_COUNT_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest, BoundedLoop>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest, BoundedLoop, BoundedLoop> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_LOOP_UNROLLING_ANALYZER_OVERFLOW_TEST_LARGE_LOOP_ITER_COUNT_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest, BoundedLoop>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest, BoundedLoop, BoundedLoop> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_LOOP_UNROLLING_ANALYZER_PARTIAL_UNROLL_TEST_PARTIAL_UNROLL_COUNT_TEST_VTABLE: rt::Const<
    (
        rt::VTable<
            TestMetaFactoryVtable<LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest, BoundedPartialLoop>,
        >,
    ),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<
        LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest,
        BoundedPartialLoop,
        BoundedPartialLoop,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_LOOP_UNROLLING_ANALYZER_SMALL_LOOP_TEST_EXACT_LOOP_ITER_COUNT_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest, BoundedLoop>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest, BoundedLoop, BoundedLoop> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_ADD_SUB128_TEST_WORD64_ADD_SUB128_ALIASING_TEST_VTABLE:
    rt::Const<(
        rt::VTable<
            TestMetaFactoryVtable<
                TurboshaftInstructionSelectorAddSub128TestWord64AddSub128AliasingTest,
                AddOrSub128,
                usize,
            >,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<
        TurboshaftInstructionSelectorAddSub128TestWord64AddSub128AliasingTest,
        AddOrSub128,
        usize,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_ADD_SUB128_TEST_WORD64_ADD_SUB128_IMMEDIATE_TEST_VTABLE:
    rt::Const<(
        rt::VTable<
            TestMetaFactoryVtable<
                TurboshaftInstructionSelectorAddSub128TestWord64AddSub128ImmediateTest,
                AddOrSub128,
                usize,
            >,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<
        TurboshaftInstructionSelectorAddSub128TestWord64AddSub128ImmediateTest,
        AddOrSub128,
        usize,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_ADD_SUB128_TEST_WORD64_ADD_SUB128_USES_SAME_LOAD_FOR_BOTH_HALVES_TEST_VTABLE: rt::Const<(rt::VTable<TestMetaFactoryVtable<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128UsesSameLoadForBothHalvesTest, AddOrSub128, usize>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: TestMetaFactoryVtable::<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128UsesSameLoadForBothHalvesTest, AddOrSub128, usize> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test_factory: |p0, p1| unsafe {
        let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
        p_.raw()
    }, _of: PhantomData } },
));

pub static TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_ADD_SUB128_TEST_WORD64_ADD_SUB128_WITH_BOTH_MEMORY_OPERANDS_TEST_VTABLE: rt::Const<(rt::VTable<TestMetaFactoryVtable<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithBothMemoryOperandsTest, AddOrSub128, usize>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: TestMetaFactoryVtable::<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithBothMemoryOperandsTest, AddOrSub128, usize> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test_factory: |p0, p1| unsafe {
        let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
        p_.raw()
    }, _of: PhantomData } },
));

pub static TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_ADD_SUB128_TEST_WORD64_ADD_SUB128_WITH_MEMORY_OPERAND_HIGH_TEST_VTABLE: rt::Const<(rt::VTable<TestMetaFactoryVtable<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithMemoryOperandHighTest, AddOrSub128, usize>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: TestMetaFactoryVtable::<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithMemoryOperandHighTest, AddOrSub128, usize> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test_factory: |p0, p1| unsafe {
        let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
        p_.raw()
    }, _of: PhantomData } },
));

pub static TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_ADD_SUB128_TEST_WORD64_ADD_SUB128_TEST_VTABLE: rt::Const<
    (
        rt::VTable<
            TestMetaFactoryVtable<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128Test, AddOrSub128, usize>,
        >,
    ),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128Test, AddOrSub128, usize> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_BRANCH_IF_OVERFLOW_TEST_BRANCH_IF_NOT_ZERO_WITH_PARAMETERS_TEST_VTABLE: rt::Const<(rt::VTable<TestMetaFactoryVtable<TurboshaftInstructionSelectorBranchIfOverflowTestBranchIfNotZeroWithParametersTest, OverflowBinopOp>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: TestMetaFactoryVtable::<TurboshaftInstructionSelectorBranchIfOverflowTestBranchIfNotZeroWithParametersTest, OverflowBinopOp, OverflowBinopOp> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test_factory: |p0, p1| unsafe {
        let p_ = (*p0).create_test_factory(p1);
        p_.raw()
    }, _of: PhantomData } },
));

pub static TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_BRANCH_IF_OVERFLOW_TEST_BRANCH_IF_OVERFLOW_WITH_LOOP_TEST_VTABLE: rt::Const<(rt::VTable<TestMetaFactoryVtable<TurboshaftInstructionSelectorBranchIfOverflowTestBranchIfOverflowWithLoopTest, OverflowBinopOp>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: TestMetaFactoryVtable::<TurboshaftInstructionSelectorBranchIfOverflowTestBranchIfOverflowWithLoopTest, OverflowBinopOp, OverflowBinopOp> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test_factory: |p0, p1| unsafe {
        let p_ = (*p0).create_test_factory(p1);
        p_.raw()
    }, _of: PhantomData } },
));

pub static TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_BRANCH_IF_OVERFLOW_TEST_BRANCH_IF_ZERO_WITH_PARAMETERS_TEST_VTABLE: rt::Const<(rt::VTable<TestMetaFactoryVtable<TurboshaftInstructionSelectorBranchIfOverflowTestBranchIfZeroWithParametersTest, OverflowBinopOp>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: TestMetaFactoryVtable::<TurboshaftInstructionSelectorBranchIfOverflowTestBranchIfZeroWithParametersTest, OverflowBinopOp, OverflowBinopOp> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test_factory: |p0, p1| unsafe {
        let p_ = (*p0).create_test_factory(p1);
        p_.raw()
    }, _of: PhantomData } },
));

pub static TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_DOUBLENESS_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<TurboshaftInstructionSelectorPhiTestDoublenessTest, MachineType, u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<TurboshaftInstructionSelectorPhiTestDoublenessTest, MachineType, u16> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_REFERENCENESS_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<TurboshaftInstructionSelectorPhiTestReferencenessTest, MachineType, u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<TurboshaftInstructionSelectorPhiTestReferencenessTest, MachineType, u16> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_PHI_TEST_SINGLE_INPUT_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<TurboshaftInstructionSelectorPhiTestSingleInputTest, MachineType, u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<TurboshaftInstructionSelectorPhiTestSingleInputTest, MachineType, u16> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_SIMD_ARCH_SHUFFLE_TEST_SIMD_ARCH_SHUFFLE_TEST_VTABLE:
    rt::Const<(
        rt::VTable<
            TestMetaFactoryVtable<TurboshaftInstructionSelectorSIMDArchShuffleTestSIMDArchShuffleTest, ArchShuffle>,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<
        TurboshaftInstructionSelectorSIMDArchShuffleTestSIMDArchShuffleTest,
        ArchShuffle,
        ArchShuffle,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_SIMD_SHUFFLE_WITH_ZERO_INPUT_TEST_SIMD_SHUFFLE_WITH_ZERO_INPUT_TEST_TEST_VTABLE: rt::Const<(rt::VTable<TestMetaFactoryVtable<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTestSIMDShuffleWithZeroInputTestTest, ShuffleWithZeroInput>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: TestMetaFactoryVtable::<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTestSIMDShuffleWithZeroInputTestTest, ShuffleWithZeroInput, ShuffleWithZeroInput> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test_factory: |p0, p1| unsafe {
        let p_ = (*p0).create_test_factory(p1);
        p_.raw()
    }, _of: PhantomData } },
));

pub static TEST_META_FACTORY_TURBOSHAFT_INSTRUCTION_SELECTOR_SIMD_SWIZZLE_CONSTANT_TEST_SIMD_SWIZZLE_CONSTANT_TEST_VTABLE: rt::Const<(rt::VTable<TestMetaFactoryVtable<TurboshaftInstructionSelectorSIMDSwizzleConstantTestSimdSwizzleConstantTest, SwizzleConstants>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: TestMetaFactoryVtable::<TurboshaftInstructionSelectorSIMDSwizzleConstantTestSimdSwizzleConstantTest, SwizzleConstants, SwizzleConstants> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test_factory: |p0, p1| unsafe {
        let p_ = (*p0).create_test_factory(p1);
        p_.raw()
    }, _of: PhantomData } },
));

pub static TEST_META_FACTORY_BYTECODE_GENERATOR_TEST_COMPILATION_MATCHES_EXPECTATION_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<BytecodeGeneratorTestCompilationMatchesExpectationTest, path, *mut path>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<BytecodeGeneratorTestCompilationMatchesExpectationTest, path, *mut path> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory_path(Ptr::new(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_BYTECODE_GENERATOR_TEST_EXPECTATION_NON_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<BytecodeGeneratorTestExpectationNonEmptyTest, path, *mut path>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<BytecodeGeneratorTestExpectationNonEmptyTest, path, *mut path> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory_path(Ptr::new(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_SOURCE_POSITION_TEST_SOURCE_POSITIONS_EQUIVALENT_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<SourcePositionTestSourcePositionsEquivalentTest, TupleI32TestCaseData>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<
        SourcePositionTestSourcePositionsEquivalentTest,
        TupleI32TestCaseData,
        TupleI32TestCaseData,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(p1);
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_ATOMIC_INVALID_PACKED_ARRAY_TEST_VTABLE: rt::Const<(
    rt::VTable<
        TestMetaFactoryVtable<
            FunctionBodyDecoderTestAtomicInvalidPackedArrayTest,
            TupleValueTypeSharedFlagSharedFlagTag,
            usize,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<
        FunctionBodyDecoderTestAtomicInvalidPackedArrayTest,
        TupleValueTypeSharedFlagSharedFlagTag,
        usize,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_ATOMIC_INVALID_PACKED_STRUCT_TEST_VTABLE: rt::Const<(
    rt::VTable<
        TestMetaFactoryVtable<
            FunctionBodyDecoderTestAtomicInvalidPackedStructTest,
            TupleValueTypeSharedFlagSharedFlagTag,
            usize,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<
        FunctionBodyDecoderTestAtomicInvalidPackedStructTest,
        TupleValueTypeSharedFlagSharedFlagTag,
        usize,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_ATOMIC_INVALID_ARRAY_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtableFunctionBodyDecoderTestAtomicInvalidArrayTest>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtableFunctionBodyDecoderTestAtomicInvalidArrayTest {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_ATOMIC_INVALID_STRUCT_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtableFunctionBodyDecoderTestAtomicInvalidStructTest>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtableFunctionBodyDecoderTestAtomicInvalidStructTest {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_ATOMIC_RMW_INVALID_ARRAY_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtableFunctionBodyDecoderTestAtomicRMWInvalidArrayTest>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtableFunctionBodyDecoderTestAtomicRMWInvalidArrayTest {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_ATOMIC_RMW_INVALID_STRUCT_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtableFunctionBodyDecoderTestAtomicRMWInvalidStructTest>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtableFunctionBodyDecoderTestAtomicRMWInvalidStructTest {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_ON_BOTH_MEMORY_TYPES_64_BIT_OFFSET_ON_MEMORY32_TEST_VTABLE:
    rt::Const<(
        rt::VTable<
            TestMetaFactoryVtable<FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory32Test, AddressType, u8>,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory32Test, AddressType, u8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(AddressType::from_raw(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_ON_BOTH_MEMORY_TYPES_64_BIT_OFFSET_ON_MEMORY64_TEST_VTABLE:
    rt::Const<(
        rt::VTable<
            TestMetaFactoryVtable<FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory64Test, AddressType, u8>,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory64Test, AddressType, u8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(AddressType::from_raw(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_ON_BOTH_MEMORY_TYPES_ADDRESS_TYPES_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<FunctionBodyDecoderTestOnBothMemoryTypesAddressTypesTest, AddressType, u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<FunctionBodyDecoderTestOnBothMemoryTypesAddressTypesTest, AddressType, u8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(AddressType::from_raw(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_ON_BOTH_MEMORY_TYPES_COPY_DIFFERENT_MEM_TYPES_TEST_VTABLE:
    rt::Const<(
        rt::VTable<
            TestMetaFactoryVtable<FunctionBodyDecoderTestOnBothMemoryTypesCopyDifferentMemTypesTest, AddressType, u8>,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<FunctionBodyDecoderTestOnBothMemoryTypesCopyDifferentMemTypesTest, AddressType, u8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(AddressType::from_raw(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_ON_BOTH_MEMORY_TYPES_MEMORY_GROW_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<FunctionBodyDecoderTestOnBothMemoryTypesMemoryGrowTest, AddressType, u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<FunctionBodyDecoderTestOnBothMemoryTypesMemoryGrowTest, AddressType, u8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(AddressType::from_raw(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_ON_BOTH_MEMORY_TYPES_MEMORY_SIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<FunctionBodyDecoderTestOnBothMemoryTypesMemorySizeTest, AddressType, u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<FunctionBodyDecoderTestOnBothMemoryTypesMemorySizeTest, AddressType, u8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(AddressType::from_raw(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_CALL_INDIRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<FunctionBodyDecoderTestTable64Table64CallIndirectTest, AddressType, u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<FunctionBodyDecoderTestTable64Table64CallIndirectTest, AddressType, u8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(AddressType::from_raw(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_COPY_DIFFERENT_TYPES_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<FunctionBodyDecoderTestTable64Table64CopyDifferentTypesTest, AddressType, u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<FunctionBodyDecoderTestTable64Table64CopyDifferentTypesTest, AddressType, u8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(AddressType::from_raw(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_COPY_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<FunctionBodyDecoderTestTable64Table64CopyTest, AddressType, u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<FunctionBodyDecoderTestTable64Table64CopyTest, AddressType, u8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(AddressType::from_raw(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_FILL_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<FunctionBodyDecoderTestTable64Table64FillTest, AddressType, u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<FunctionBodyDecoderTestTable64Table64FillTest, AddressType, u8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(AddressType::from_raw(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_GET_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<FunctionBodyDecoderTestTable64Table64GetTest, AddressType, u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<FunctionBodyDecoderTestTable64Table64GetTest, AddressType, u8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(AddressType::from_raw(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_GROW_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<FunctionBodyDecoderTestTable64Table64GrowTest, AddressType, u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<FunctionBodyDecoderTestTable64Table64GrowTest, AddressType, u8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(AddressType::from_raw(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_INIT_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<FunctionBodyDecoderTestTable64Table64InitTest, AddressType, u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<FunctionBodyDecoderTestTable64Table64InitTest, AddressType, u8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(AddressType::from_raw(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_RETURN_CALL_INDIRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<FunctionBodyDecoderTestTable64Table64ReturnCallIndirectTest, AddressType, u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<FunctionBodyDecoderTestTable64Table64ReturnCallIndirectTest, AddressType, u8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(AddressType::from_raw(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_SET_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<FunctionBodyDecoderTestTable64Table64SetTest, AddressType, u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<FunctionBodyDecoderTestTable64Table64SetTest, AddressType, u8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(AddressType::from_raw(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_FUNCTION_BODY_DECODER_TEST_TABLE64_TABLE64_SIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<FunctionBodyDecoderTestTable64Table64SizeTest, AddressType, u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<FunctionBodyDecoderTestTable64Table64SizeTest, AddressType, u8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(AddressType::from_raw(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_PARAMETERIZED_MEMORY_PROTECTION_TEST_WITH_SIGNAL_HANDLING_TEST_SIGNAL_HANDLER_TEST_VTABLE: rt::Const<(rt::VTable<TestMetaFactoryVtable<ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest, TupleBoolBool, u16>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: TestMetaFactoryVtable::<ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest, TupleBoolBool, u16> { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, create_test_factory: |p0, p1| unsafe {
        let p_ = (*p0).create_test_factory(rt::same_bytes(p1));
        p_.raw()
    }, _of: PhantomData } },
));

pub static TEST_META_FACTORY_TRAP_HANDLER_TEST_TEST_CRASH_IN_WASM_NO_PROTECTED_INSTRUCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest, TrapHandlerStyle, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest, TrapHandlerStyle, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(TrapHandlerStyle::from_raw(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_TRAP_HANDLER_TEST_TEST_CRASH_IN_WASM_WRONG_CRASH_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<TrapHandlerTestTestCrashInWasmWrongCrashTypeTest, TrapHandlerStyle, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<TrapHandlerTestTestCrashInWasmWrongCrashTypeTest, TrapHandlerStyle, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(TrapHandlerStyle::from_raw(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_TRAP_HANDLER_TEST_TEST_RELEASE_HANDLER_DATA_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<TrapHandlerTestTestReleaseHandlerDataTest, TrapHandlerStyle, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<TrapHandlerTestTestReleaseHandlerDataTest, TrapHandlerStyle, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(TrapHandlerStyle::from_raw(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_TRAP_HANDLER_TEST_TEST_TRAP_HANDLER_RECOVERY_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<TrapHandlerTestTestTrapHandlerRecoveryTest, TrapHandlerStyle, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<TrapHandlerTestTestTrapHandlerRecoveryTest, TrapHandlerStyle, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(TrapHandlerStyle::from_raw(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_WASM_USE_COUNTER_TEST_MEMORY64_AND_REF_TYPES_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<WasmUseCounterTestMemory64AndRefTypesTest, CompileType, u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<WasmUseCounterTestMemory64AndRefTypesTest, CompileType, u32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(CompileType::from_raw(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_WASM_USE_COUNTER_TEST_MEMORY64_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<WasmUseCounterTestMemory64Test, CompileType, u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<WasmUseCounterTestMemory64Test, CompileType, u32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(CompileType::from_raw(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_WASM_USE_COUNTER_TEST_MEMORY64_TWICE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<WasmUseCounterTestMemory64TwiceTest, CompileType, u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<WasmUseCounterTestMemory64TwiceTest, CompileType, u32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(CompileType::from_raw(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_WASM_USE_COUNTER_TEST_REF_TEST_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<WasmUseCounterTestRefTestTest, CompileType, u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<WasmUseCounterTestRefTestTest, CompileType, u32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(CompileType::from_raw(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_WASM_USE_COUNTER_TEST_SIMPLE_MODULE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<WasmUseCounterTestSimpleModuleTest, CompileType, u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<WasmUseCounterTestSimpleModuleTest, CompileType, u32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(CompileType::from_raw(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_META_FACTORY_WASM_USE_COUNTER_TEST_STRUCT_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<TestMetaFactoryVtable<WasmUseCounterTestStructNewTest, CompileType, u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestMetaFactoryVtable::<WasmUseCounterTestStructNewTest, CompileType, u32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test_factory: |p0, p1| unsafe {
            let p_ = (*p0).create_test_factory(CompileType::from_raw(p1));
            p_.raw()
        },
        _of: PhantomData,
    },
},));

impl ParameterizedTestSuiteInfo<RandomNumberGeneratorTest, i32> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_RANDOM_NUMBER_GENERATOR_TEST_VTABLE));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo::new(),
            instantiations: VectorInstantiationInfo::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_RANDOM_NUMBER_GENERATOR_TEST_VTABLE));
        this
    }

    /// Test suite id to verify identity.
    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> { get_type_id_random_number_generator_test() }

    /// UnitTest class invokes this method to register tests in this test suite
    /// right before running tests in RUN_ALL_TESTS macro.
    /// This method should not be called more than once on any single
    /// instance of a ParameterizedTestSuiteInfoBase derived class.
    /// UnitTest has a guard to prevent from calling this method more than once.
    /// register_tests
    #[inline]
    pub unsafe fn register_tests_random_number_generator_test(&self) {
        let mut generated_instantiations = false;
        rt::scoped!(string, test_suite_name = string::new());
        rt::scoped!(string, test_name = string::new());
        for test_info in rt::each(self.tests.begin_mut().__i, self.tests.end_mut().__i) {
            for instantiation in rt::each(self.instantiations.begin_mut().__i, self.instantiations.end_mut().__i) {
                let instantiation_name = instantiation.name.p();
                let mut generator = rt::room!(ParamGenerator<i32>);
                rt::known(instantiation.generator)(generator.p().raw());
                let _generator = rt::guard(generator.p());
                let name_func = instantiation.name_func;
                let file = instantiation.file;
                let line = instantiation.line;
                if !instantiation_name.empty() {
                    rt::object!(string, t = add_string_copy(instantiation_name, c"/".p()));
                    test_suite_name.assign_move(t);
                } else {
                    test_suite_name.clear();
                }
                test_suite_name.add_assign(self.test_suite_name.p());
                let mut i: usize = 0;
                rt::object!(test_param_names = SetStringString::construct());
                rt::object!(ParamIterator<i32>, mut begin = generator.begin_i32());
                rt::object!(ParamIterator<i32>, mut end = generator.end_i32());
                while begin.ne(end.p()) {
                    {
                        let param = begin.deref_i32();
                        generated_instantiations = true;
                        test_name.clear();
                        let mut param_name = rt::room!(string);
                        rt::known(name_func)(param_name.p().raw(), Ptr::to(&mut TestParamInfo::new(*param, i)).raw());
                        let _param_name = rt::guard(param_name.p());
                        if !is_true(Self::is_valid_param_name(param_name.p())) {
                            rt::object!(t = GTestLog::construct(GTestLogSeverity::GTEST_FATAL, c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".p(), 585));
                            print_str(print_str(print_str(print_str(print_string(print_str(print_str(t.get_stream(), c"Condition IsValidParamName(param_name) failed. ".p()), c"Parameterized test name '".p()), param_name.p()), c"' is invalid (contains spaces, dashes, or any non-alphanumeric characters other than underscores), in ".p()), file), c" line ".p()).shl_i32(line), Ptr::new(rt::EMPTY.as_ptr())).shl(Some(endl_plain));
                        }
                        if !is_true(test_param_names.count_string(param_name.p()) == 0) {
                            rt::object!(t = GTestLog::construct(GTestLogSeverity::GTEST_FATAL, c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".p(), 591));
                            print_str(
                                print_str(
                                    print_str(
                                        print_string(
                                            print_str(
                                                print_str(
                                                    t.get_stream(),
                                                    c"Condition test_param_names.count(param_name) == 0 failed. ".p(),
                                                ),
                                                c"Duplicate parameterized test name '".p(),
                                            ),
                                            param_name.p(),
                                        ),
                                        c"', in ".p(),
                                    ),
                                    file,
                                ),
                                c" line ".p(),
                            )
                            .shl_i32(line)
                            .shl(Some(endl_plain));
                        }
                        if !test_info.test_base_name.empty() {
                            test_name.append(test_info.test_base_name.p()).append_i8(c"/".p());
                        }
                        test_name.add_assign(param_name.p());
                        test_param_names.insert_move_2(param_name.p());
                        // No type parameter.
                        {
                            rt::scoped!(string, t = string::new_copy(test_suite_name.p()));
                            let a = test_name.c_str();
                            rt::object!(string, t_2 = print_to_string_2::<i32>(param));
                            let a_2 = t_2.c_str();
                            rt::scoped!(CodeLocation, t_3 = CodeLocation::new_copy(test_info.code_location.p()));
                            make_and_register_test_info(
                                t.p(),
                                a,
                                /* type_param= */ Ptr::null(),
                                a_2,
                                t_3.p(),
                                self.get_test_suite_type_id(),
                                SuiteApiResolver::<RandomNumberGeneratorTest>::get_set_up_case_or_suite(file, line),
                                SuiteApiResolver::<RandomNumberGeneratorTest>::get_tear_down_case_or_suite(file, line),
                                test_info.test_meta_factory.arrow().create_test_factory(*param),
                            );
                        }
                        i = i.wrapping_add(1);
                    }
                    begin.inc_i32();
                }
            }
        }
        if !generated_instantiations {
            // There are no generaotrs, or they all generate nothing ...
            insert_synthetic_test_case(
                self.get_test_suite_name(),
                Ptr::to(&mut rt::scoped(CodeLocation::new_copy(self.code_location.p())).0),
                !self.tests.empty(),
            );
        }
    }
}

impl ParameterizedTestSuiteInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_SUITE_INFO_BYTECODE_VERIFIER_FORBIDDEN_RUNTIME_FUNCTION_TEST_VTABLE
        ));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_2::new(),
            instantiations: VectorInstantiationInfo_2::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_SUITE_INFO_BYTECODE_VERIFIER_FORBIDDEN_RUNTIME_FUNCTION_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> {
        get_type_id_bytecode_verifier_forbidden_runtime_function_test()
    }
}

impl ParameterizedTestSuiteInfo<ExperimentalFlagImplicationTest, FlagAndName> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_EXPERIMENTAL_FLAG_IMPLICATION_TEST_VTABLE));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_3::new(),
            instantiations: VectorInstantiationInfo_3::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_EXPERIMENTAL_FLAG_IMPLICATION_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> { get_type_id_experimental_flag_implication_test() }

    #[inline]
    pub unsafe fn register_tests_experimental_flag_implication_test(&self) {
        let mut generated_instantiations = false;
        rt::scoped!(string, test_suite_name = string::new());
        rt::scoped!(string, test_name = string::new());
        for test_info in rt::each(self.tests.begin_mut().__i, self.tests.end_mut().__i) {
            for instantiation in rt::each(self.instantiations.begin_mut().__i, self.instantiations.end_mut().__i) {
                let instantiation_name = instantiation.name.p();
                let mut generator = rt::room!(ParamGenerator<FlagAndName>);
                rt::known(instantiation.generator)(generator.p().raw());
                let _generator = rt::guard(generator.p());
                let name_func = instantiation.name_func;
                let file = instantiation.file;
                let line = instantiation.line;
                if !instantiation_name.empty() {
                    rt::object!(string, t = add_string_copy(instantiation_name, c"/".p()));
                    test_suite_name.assign_move(t);
                } else {
                    test_suite_name.clear();
                }
                test_suite_name.add_assign(self.test_suite_name.p());
                let mut i: usize = 0;
                rt::object!(test_param_names = SetStringString::construct());
                rt::object!(ParamIterator<FlagAndName>, mut begin = generator.begin::<ValuesInIteratorRangeGenerator<FlagAndName>, ()>());
                rt::object!(ParamIterator<FlagAndName>, mut end = generator.end::<ValuesInIteratorRangeGenerator<FlagAndName>, ()>());
                while begin.ne(end.p()) {
                    {
                        let param = begin.deref::<ValuesInIteratorRangeGeneratorIterator<FlagAndName>>();
                        generated_instantiations = true;
                        test_name.clear();
                        let mut param_name = rt::room!(string);
                        rt::known(name_func)(param_name.p().raw(), Ptr::to(&mut TestParamInfo::new_2(param, i)).raw());
                        let _param_name = rt::guard(param_name.p());
                        if !is_true(Self::is_valid_param_name(param_name.p())) {
                            rt::object!(t = GTestLog::construct(GTestLogSeverity::GTEST_FATAL, c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".p(), 585));
                            print_str(print_str(print_str(print_str(print_string(print_str(print_str(t.get_stream(), c"Condition IsValidParamName(param_name) failed. ".p()), c"Parameterized test name '".p()), param_name.p()), c"' is invalid (contains spaces, dashes, or any non-alphanumeric characters other than underscores), in ".p()), file), c" line ".p()).shl_i32(line), Ptr::new(rt::EMPTY.as_ptr())).shl(Some(endl_plain));
                        }
                        if !is_true(test_param_names.count_string(param_name.p()) == 0) {
                            rt::object!(t = GTestLog::construct(GTestLogSeverity::GTEST_FATAL, c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".p(), 591));
                            print_str(
                                print_str(
                                    print_str(
                                        print_string(
                                            print_str(
                                                print_str(
                                                    t.get_stream(),
                                                    c"Condition test_param_names.count(param_name) == 0 failed. ".p(),
                                                ),
                                                c"Duplicate parameterized test name '".p(),
                                            ),
                                            param_name.p(),
                                        ),
                                        c"', in ".p(),
                                    ),
                                    file,
                                ),
                                c" line ".p(),
                            )
                            .shl_i32(line)
                            .shl(Some(endl_plain));
                        }
                        if !test_info.test_base_name.empty() {
                            test_name.append(test_info.test_base_name.p()).append_i8(c"/".p());
                        }
                        test_name.add_assign(param_name.p());
                        test_param_names.insert_move_2(param_name.p());
                        // No type parameter.
                        {
                            rt::scoped!(string, t = string::new_copy(test_suite_name.p()));
                            let a = test_name.c_str();
                            rt::object!(string, t_2 = print_to_string_4::<FlagAndName>(param));
                            let a_2 = t_2.c_str();
                            rt::scoped!(CodeLocation, t_3 = CodeLocation::new_copy(test_info.code_location.p()));
                            make_and_register_test_info(
                                t.p(),
                                a,
                                /* type_param= */ Ptr::null(),
                                a_2,
                                t_3.p(),
                                self.get_test_suite_type_id(),
                                SuiteApiResolver::<ExperimentalFlagImplicationTest>::get_set_up_case_or_suite(
                                    file, line,
                                ),
                                SuiteApiResolver::<ExperimentalFlagImplicationTest>::get_tear_down_case_or_suite(
                                    file, line,
                                ),
                                test_info.test_meta_factory.arrow().create_test_factory(*param),
                            );
                        }
                        i = i.wrapping_add(1);
                    }
                    begin.inc::<ValuesInIteratorRangeGeneratorIterator<FlagAndName>, (), (), (), (), ()>();
                }
            }
        }
        if !generated_instantiations {
            // There are no generaotrs, or they all generate nothing ...
            insert_synthetic_test_case(
                self.get_test_suite_name(),
                Ptr::to(&mut rt::scoped(CodeLocation::new_copy(self.code_location.p())).0),
                !self.tests.empty(),
            );
        }
    }
}

impl ParameterizedTestSuiteInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_MICROTASK_QUEUE_TEST_VTABLE));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_4::new(),
            instantiations: VectorInstantiationInfo_4::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_MICROTASK_QUEUE_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> { get_type_id_microtask_queue_test() }

    #[inline]
    pub unsafe fn register_tests_microtask_queue_test(&self) {
        let mut generated_instantiations = false;
        rt::scoped!(string, test_suite_name = string::new());
        rt::scoped!(string, test_name = string::new());
        for test_info in rt::each(self.tests.begin_mut().__i, self.tests.end_mut().__i) {
            for instantiation in rt::each(self.instantiations.begin_mut().__i, self.instantiations.end_mut().__i) {
                let instantiation_name = instantiation.name.p();
                let mut generator = rt::room!(ParamGenerator<MicrotaskQueueTestConfig>);
                rt::known(instantiation.generator)(generator.p().raw());
                let _generator = rt::guard(generator.p());
                let name_func = instantiation.name_func;
                let file = instantiation.file;
                let line = instantiation.line;
                if !instantiation_name.empty() {
                    rt::object!(string, t = add_string_copy(instantiation_name, c"/".p()));
                    test_suite_name.assign_move(t);
                } else {
                    test_suite_name.clear();
                }
                test_suite_name.add_assign(self.test_suite_name.p());
                let mut i: usize = 0;
                rt::object!(test_param_names = SetStringString::construct());
                rt::object!(ParamIterator<MicrotaskQueueTestConfig>, mut begin = generator.begin::<ValuesInIteratorRangeGenerator<MicrotaskQueueTestConfig>, ()>());
                rt::object!(ParamIterator<MicrotaskQueueTestConfig>, mut end = generator.end::<ValuesInIteratorRangeGenerator<MicrotaskQueueTestConfig>, ()>());
                while begin.ne(end.p()) {
                    {
                        let param = begin.deref::<ValuesInIteratorRangeGeneratorIterator<MicrotaskQueueTestConfig>>();
                        generated_instantiations = true;
                        test_name.clear();
                        let mut param_name = rt::room!(string);
                        rt::known(name_func)(param_name.p().raw(), Ptr::to(&mut TestParamInfo::new(*param, i)).raw());
                        let _param_name = rt::guard(param_name.p());
                        if !is_true(Self::is_valid_param_name(param_name.p())) {
                            rt::object!(t = GTestLog::construct(GTestLogSeverity::GTEST_FATAL, c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".p(), 585));
                            print_str(print_str(print_str(print_str(print_string(print_str(print_str(t.get_stream(), c"Condition IsValidParamName(param_name) failed. ".p()), c"Parameterized test name '".p()), param_name.p()), c"' is invalid (contains spaces, dashes, or any non-alphanumeric characters other than underscores), in ".p()), file), c" line ".p()).shl_i32(line), Ptr::new(rt::EMPTY.as_ptr())).shl(Some(endl_plain));
                        }
                        if !is_true(test_param_names.count_string(param_name.p()) == 0) {
                            rt::object!(t = GTestLog::construct(GTestLogSeverity::GTEST_FATAL, c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".p(), 591));
                            print_str(
                                print_str(
                                    print_str(
                                        print_string(
                                            print_str(
                                                print_str(
                                                    t.get_stream(),
                                                    c"Condition test_param_names.count(param_name) == 0 failed. ".p(),
                                                ),
                                                c"Duplicate parameterized test name '".p(),
                                            ),
                                            param_name.p(),
                                        ),
                                        c"', in ".p(),
                                    ),
                                    file,
                                ),
                                c" line ".p(),
                            )
                            .shl_i32(line)
                            .shl(Some(endl_plain));
                        }
                        if !test_info.test_base_name.empty() {
                            test_name.append(test_info.test_base_name.p()).append_i8(c"/".p());
                        }
                        test_name.add_assign(param_name.p());
                        test_param_names.insert_move_2(param_name.p());
                        // No type parameter.
                        {
                            rt::scoped!(string, t = string::new_copy(test_suite_name.p()));
                            let a = test_name.c_str();
                            rt::object!(string, t_2 = print_to_string_4::<MicrotaskQueueTestConfig>(param));
                            let a_2 = t_2.c_str();
                            rt::scoped!(CodeLocation, t_3 = CodeLocation::new_copy(test_info.code_location.p()));
                            make_and_register_test_info(t.p(), a, /* type_param= */ Ptr::null(), a_2, t_3.p(), self.get_test_suite_type_id(), SuiteApiResolver::<MicrotaskQueueTest>::get_set_up_case_or_suite_microtask_queue_test(file, line), SuiteApiResolver::<MicrotaskQueueTest>::get_tear_down_case_or_suite_microtask_queue_test(file, line), test_info.test_meta_factory.arrow().create_test_factory_2::<u16>(*param));
                        }
                        i = i.wrapping_add(1);
                    }
                    begin.inc::<ValuesInIteratorRangeGeneratorIterator<MicrotaskQueueTestConfig>, (), (), (), (), ()>();
                }
            }
        }
        if !generated_instantiations {
            // There are no generaotrs, or they all generate nothing ...
            insert_synthetic_test_case(
                self.get_test_suite_name(),
                Ptr::to(&mut rt::scoped(CodeLocation::new_copy(self.code_location.p())).0),
                !self.tests.empty(),
            );
        }
    }
}

impl ParameterizedTestSuiteInfo<SlotConstraintTest, TupleParameterType> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_SLOT_CONSTRAINT_TEST_VTABLE));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_5::new(),
            instantiations: VectorInstantiationInfo_5::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_SLOT_CONSTRAINT_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> { get_type_id_slot_constraint_test() }

    #[inline]
    pub unsafe fn register_tests_slot_constraint_test(&self) {
        let mut generated_instantiations = false;
        rt::scoped!(string, test_suite_name = string::new());
        rt::scoped!(string, test_name = string::new());
        for test_info in rt::each(self.tests.begin_mut().__i, self.tests.end_mut().__i) {
            for instantiation in rt::each(self.instantiations.begin_mut().__i, self.instantiations.end_mut().__i) {
                let instantiation_name = instantiation.name.p();
                let mut generator = rt::room!(ParamGenerator<TupleParameterType>);
                rt::known(instantiation.generator)(generator.p().raw());
                let _generator = rt::guard(generator.p());
                let name_func = instantiation.name_func;
                let file = instantiation.file;
                let line = instantiation.line;
                if !instantiation_name.empty() {
                    rt::object!(string, t = add_string_copy(instantiation_name, c"/".p()));
                    test_suite_name.assign_move(t);
                } else {
                    test_suite_name.clear();
                }
                test_suite_name.add_assign(self.test_suite_name.p());
                let mut i: usize = 0;
                rt::object!(test_param_names = SetStringString::construct());
                rt::object!(ParamIterator<TupleParameterType>, mut begin = generator.begin::<CartesianProductGeneratorI32, TupleParamIterator<ParamIterator<ParameterType>, ParamIterator<i32>>>());
                rt::object!(ParamIterator<TupleParameterType>, mut end = generator.end::<CartesianProductGeneratorI32, TupleParamIterator<ParamIterator<ParameterType>, ParamIterator<i32>>>());
                while begin.ne(end.p()) {
                    {
                        let param = begin.deref::<CartesianProductGeneratorIteratorImplI32>();
                        generated_instantiations = true;
                        test_name.clear();
                        let mut param_name = rt::room!(string);
                        rt::known(name_func)(param_name.p().raw(), Ptr::to(&mut TestParamInfo::new(*param, i)).raw());
                        let _param_name = rt::guard(param_name.p());
                        if !is_true(Self::is_valid_param_name(param_name.p())) {
                            rt::object!(t = GTestLog::construct(GTestLogSeverity::GTEST_FATAL, c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".p(), 585));
                            print_str(print_str(print_str(print_str(print_string(print_str(print_str(t.get_stream(), c"Condition IsValidParamName(param_name) failed. ".p()), c"Parameterized test name '".p()), param_name.p()), c"' is invalid (contains spaces, dashes, or any non-alphanumeric characters other than underscores), in ".p()), file), c" line ".p()).shl_i32(line), Ptr::new(rt::EMPTY.as_ptr())).shl(Some(endl_plain));
                        }
                        if !is_true(test_param_names.count_string(param_name.p()) == 0) {
                            rt::object!(t = GTestLog::construct(GTestLogSeverity::GTEST_FATAL, c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".p(), 591));
                            print_str(
                                print_str(
                                    print_str(
                                        print_string(
                                            print_str(
                                                print_str(
                                                    t.get_stream(),
                                                    c"Condition test_param_names.count(param_name) == 0 failed. ".p(),
                                                ),
                                                c"Duplicate parameterized test name '".p(),
                                            ),
                                            param_name.p(),
                                        ),
                                        c"', in ".p(),
                                    ),
                                    file,
                                ),
                                c" line ".p(),
                            )
                            .shl_i32(line)
                            .shl(Some(endl_plain));
                        }
                        if !test_info.test_base_name.empty() {
                            test_name.append(test_info.test_base_name.p()).append_i8(c"/".p());
                        }
                        test_name.add_assign(param_name.p());
                        test_param_names.insert_move_2(param_name.p());
                        // No type parameter.
                        {
                            rt::scoped!(string, t = string::new_copy(test_suite_name.p()));
                            let a = test_name.c_str();
                            rt::object!(
                                string,
                                t_2 = print_to_string_3::<Ptr<TupleParameterType>, UniversalPrinter>(param)
                            );
                            let a_2 = t_2.c_str();
                            rt::scoped!(CodeLocation, t_3 = CodeLocation::new_copy(test_info.code_location.p()));
                            make_and_register_test_info(
                                t.p(),
                                a,
                                /* type_param= */ Ptr::null(),
                                a_2,
                                t_3.p(),
                                self.get_test_suite_type_id(),
                                SuiteApiResolver::<SlotConstraintTest>::get_set_up_case_or_suite(file, line),
                                SuiteApiResolver::<SlotConstraintTest>::get_tear_down_case_or_suite(file, line),
                                test_info
                                    .test_meta_factory
                                    .arrow()
                                    .cast::<TestMetaFactory<SlotConstraintTestSlotConstraintTest, TupleParameterType>>()
                                    .create_test_factory(*param),
                            );
                        }
                        i = i.wrapping_add(1);
                    }
                    begin.inc_parameter_type();
                }
            }
        }
        if !generated_instantiations {
            // There are no generaotrs, or they all generate nothing ...
            insert_synthetic_test_case(
                self.get_test_suite_name(),
                Ptr::to(&mut rt::scoped(CodeLocation::new_copy(self.code_location.p())).0),
                !self.tests.empty(),
            );
        }
    }
}

impl ParameterizedTestSuiteInfo<CommonSharedOperatorTest, SharedOperator> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_COMMON_SHARED_OPERATOR_TEST_VTABLE));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_6::new(),
            instantiations: VectorInstantiationInfo_6::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_COMMON_SHARED_OPERATOR_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> { get_type_id_common_shared_operator_test() }
}

impl ParameterizedTestSuiteInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_JS_SHARED_OPERATOR_TEST_VTABLE));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_7::new(),
            instantiations: VectorInstantiationInfo_7::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_JS_SHARED_OPERATOR_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> { get_type_id_js_shared_operator_test() }
}

impl ParameterizedTestSuiteInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_MACHINE_LOAD_OPERATOR_TEST_VTABLE));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_8::new(),
            instantiations: VectorInstantiationInfo_8::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_MACHINE_LOAD_OPERATOR_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> { get_type_id_machine_load_operator_test() }
}

impl ParameterizedTestSuiteInfo<MachineStoreOperatorTest, TupleMachineRepresentationMachineRepresentation> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_MACHINE_STORE_OPERATOR_TEST_VTABLE));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_9::new(),
            instantiations: VectorInstantiationInfo_9::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_MACHINE_STORE_OPERATOR_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> { get_type_id_machine_store_operator_test() }
}

impl ParameterizedTestSuiteInfo<SimplifiedElementAccessOperatorTest, ElementAccess> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_VTABLE));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_10::new(),
            instantiations: VectorInstantiationInfo_10::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> {
        get_type_id_simplified_element_access_operator_test()
    }
}

impl ParameterizedTestSuiteInfo<SimplifiedPureOperatorTest, PureOperator> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_SIMPLIFIED_PURE_OPERATOR_TEST_VTABLE));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_11::new(),
            instantiations: VectorInstantiationInfo_11::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_SIMPLIFIED_PURE_OPERATOR_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> { get_type_id_simplified_pure_operator_test() }
}

impl ParameterizedTestSuiteInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_LOOP_UNROLLING_ANALYZER_SMALL_LOOP_TEST_VTABLE));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_12::new(),
            instantiations: VectorInstantiationInfo_12::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_LOOP_UNROLLING_ANALYZER_SMALL_LOOP_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> {
        get_type_id_loop_unrolling_analyzer_small_loop_test()
    }
}

impl ParameterizedTestSuiteInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_LOOP_UNROLLING_ANALYZER_PARTIAL_UNROLL_TEST_VTABLE));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_13::new(),
            instantiations: VectorInstantiationInfo_13::new(),
            _of: PhantomData,
        };
        this.vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_LOOP_UNROLLING_ANALYZER_PARTIAL_UNROLL_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> {
        get_type_id_loop_unrolling_analyzer_partial_unroll_test()
    }

    #[inline]
    pub unsafe fn register_tests_loop_unrolling_analyzer_partial_unroll_test(&self) {
        let mut generated_instantiations = false;
        rt::scoped!(string, test_suite_name = string::new());
        rt::scoped!(string, test_name = string::new());
        for test_info in rt::each(self.tests.begin_mut().__i, self.tests.end_mut().__i) {
            for instantiation in rt::each(self.instantiations.begin_mut().__i, self.instantiations.end_mut().__i) {
                let instantiation_name = instantiation.name.p();
                let mut generator = rt::room!(ParamGenerator<BoundedPartialLoop>);
                rt::known(instantiation.generator)(generator.p().raw());
                let _generator = rt::guard(generator.p());
                let name_func = instantiation.name_func;
                let file = instantiation.file;
                let line = instantiation.line;
                if !instantiation_name.empty() {
                    rt::object!(string, t = add_string_copy(instantiation_name, c"/".p()));
                    test_suite_name.assign_move(t);
                } else {
                    test_suite_name.clear();
                }
                test_suite_name.add_assign(self.test_suite_name.p());
                let mut i: usize = 0;
                rt::object!(test_param_names = SetStringString::construct());
                rt::object!(ParamIterator<BoundedPartialLoop>, mut begin = generator.begin::<ValuesInIteratorRangeGenerator<BoundedPartialLoop>, ()>());
                rt::object!(ParamIterator<BoundedPartialLoop>, mut end = generator.end::<ValuesInIteratorRangeGenerator<BoundedPartialLoop>, ()>());
                while begin.ne(end.p()) {
                    {
                        let param = begin.deref::<ValuesInIteratorRangeGeneratorIterator<BoundedPartialLoop>>();
                        generated_instantiations = true;
                        test_name.clear();
                        let mut param_name = rt::room!(string);
                        rt::known(name_func)(param_name.p().raw(), Ptr::to(&mut TestParamInfo::new_2(param, i)).raw());
                        let _param_name = rt::guard(param_name.p());
                        if !is_true(Self::is_valid_param_name(param_name.p())) {
                            rt::object!(t = GTestLog::construct(GTestLogSeverity::GTEST_FATAL, c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".p(), 585));
                            print_str(print_str(print_str(print_str(print_string(print_str(print_str(t.get_stream(), c"Condition IsValidParamName(param_name) failed. ".p()), c"Parameterized test name '".p()), param_name.p()), c"' is invalid (contains spaces, dashes, or any non-alphanumeric characters other than underscores), in ".p()), file), c" line ".p()).shl_i32(line), Ptr::new(rt::EMPTY.as_ptr())).shl(Some(endl_plain));
                        }
                        if !is_true(test_param_names.count_string(param_name.p()) == 0) {
                            rt::object!(t = GTestLog::construct(GTestLogSeverity::GTEST_FATAL, c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".p(), 591));
                            print_str(
                                print_str(
                                    print_str(
                                        print_string(
                                            print_str(
                                                print_str(
                                                    t.get_stream(),
                                                    c"Condition test_param_names.count(param_name) == 0 failed. ".p(),
                                                ),
                                                c"Duplicate parameterized test name '".p(),
                                            ),
                                            param_name.p(),
                                        ),
                                        c"', in ".p(),
                                    ),
                                    file,
                                ),
                                c" line ".p(),
                            )
                            .shl_i32(line)
                            .shl(Some(endl_plain));
                        }
                        if !test_info.test_base_name.empty() {
                            test_name.append(test_info.test_base_name.p()).append_i8(c"/".p());
                        }
                        test_name.add_assign(param_name.p());
                        test_param_names.insert_move_2(param_name.p());
                        // No type parameter.
                        {
                            rt::scoped!(string, t = string::new_copy(test_suite_name.p()));
                            let a = test_name.c_str();
                            rt::object!(
                                string,
                                t_2 = print_to_string_3::<Ptr<BoundedPartialLoop>, UniversalPrinter>(param)
                            );
                            let a_2 = t_2.c_str();
                            rt::scoped!(CodeLocation, t_3 = CodeLocation::new_copy(test_info.code_location.p()));
                            make_and_register_test_info(
                                t.p(),
                                a,
                                /* type_param= */ Ptr::null(),
                                a_2,
                                t_3.p(),
                                self.get_test_suite_type_id(),
                                SuiteApiResolver::<LoopUnrollingAnalyzerPartialUnrollTest>::get_set_up_case_or_suite(
                                    file, line,
                                ),
                                SuiteApiResolver::<LoopUnrollingAnalyzerPartialUnrollTest>::get_tear_down_case_or_suite(
                                    file, line,
                                ),
                                test_info
                                    .test_meta_factory
                                    .arrow()
                                    .cast::<TestMetaFactory<
                                        LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest,
                                        BoundedPartialLoop,
                                    >>()
                                    .create_test_factory(*param),
                            );
                        }
                        i = i.wrapping_add(1);
                    }
                    begin.inc::<ValuesInIteratorRangeGeneratorIterator<BoundedPartialLoop>, (), (), (), (), ()>();
                }
            }
        }
        if !generated_instantiations {
            // There are no generaotrs, or they all generate nothing ...
            insert_synthetic_test_case(
                self.get_test_suite_name(),
                Ptr::to(&mut rt::scoped(CodeLocation::new_copy(self.code_location.p())).0),
                !self.tests.empty(),
            );
        }
    }
}

impl ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_MACHINE_TYPE_VTABLE));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_14::new(),
            instantiations: VectorInstantiationInfo_14::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_MACHINE_TYPE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> { get_type_id_machine_type() }
}

impl ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_SUITE_INFO_TURBOSHAFT_INSTRUCTION_SELECTOR_CHANGE_UINT32_TO_UINT64_TEST_VTABLE
        ));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_15::new(),
            instantiations: VectorInstantiationInfo_15::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_SUITE_INFO_TURBOSHAFT_INSTRUCTION_SELECTOR_CHANGE_UINT32_TO_UINT64_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> {
        get_type_id_turboshaft_instruction_selector_change_uint32_to_uint64_test()
    }
}

impl ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorChangeInt32ToInt64Test, LoadWithToInt64Extension> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_SUITE_INFO_TURBOSHAFT_INSTRUCTION_SELECTOR_CHANGE_INT32_TO_INT64_TEST_VTABLE
        ));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_16::new(),
            instantiations: VectorInstantiationInfo_16::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_SUITE_INFO_TURBOSHAFT_INSTRUCTION_SELECTOR_CHANGE_INT32_TO_INT64_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> {
        get_type_id_turboshaft_instruction_selector_change_int32_to_int64_test()
    }
}

impl ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_SUITE_INFO_TURBOSHAFT_INSTRUCTION_SELECTOR_ELIDED_CHANGE_UINT32_TO_UINT64_TEST_VTABLE
        ));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_17::new(),
            instantiations: VectorInstantiationInfo_17::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_SUITE_INFO_TURBOSHAFT_INSTRUCTION_SELECTOR_ELIDED_CHANGE_UINT32_TO_UINT64_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> {
        get_type_id_turboshaft_instruction_selector_elided_change_uint32_to_uint64_test()
    }
}

impl ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_SUITE_INFO_TURBOSHAFT_INSTRUCTION_SELECTOR_MEMORY_ACCESS_TEST_VTABLE
        ));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_18::new(),
            instantiations: VectorInstantiationInfo_18::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_SUITE_INFO_TURBOSHAFT_INSTRUCTION_SELECTOR_MEMORY_ACCESS_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> {
        get_type_id_turboshaft_instruction_selector_memory_access_test()
    }
}

impl ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_TURBOSHAFT_INSTRUCTION_SELECTOR_ADD_SUB128_TEST_VTABLE));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_19::new(),
            instantiations: VectorInstantiationInfo_19::new(),
            _of: PhantomData,
        };
        this.vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_TURBOSHAFT_INSTRUCTION_SELECTOR_ADD_SUB128_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> {
        get_type_id_turboshaft_instruction_selector_add_sub128_test()
    }
}

impl ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_SUITE_INFO_TURBOSHAFT_INSTRUCTION_SELECTOR_SIMD_ARCH_SHUFFLE_TEST_VTABLE
        ));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_20::new(),
            instantiations: VectorInstantiationInfo_20::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_SUITE_INFO_TURBOSHAFT_INSTRUCTION_SELECTOR_SIMD_ARCH_SHUFFLE_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> {
        get_type_id_turboshaft_instruction_selector_simd_arch_shuffle_test()
    }
}

impl ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_SUITE_INFO_TURBOSHAFT_INSTRUCTION_SELECTOR_BRANCH_IF_OVERFLOW_TEST_VTABLE
        ));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_21::new(),
            instantiations: VectorInstantiationInfo_21::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_SUITE_INFO_TURBOSHAFT_INSTRUCTION_SELECTOR_BRANCH_IF_OVERFLOW_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> {
        get_type_id_turboshaft_instruction_selector_branch_if_overflow_test()
    }
}

impl ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest, ShuffleWithZeroInput> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_SUITE_INFO_TURBOSHAFT_INSTRUCTION_SELECTOR_SIMD_SHUFFLE_WITH_ZERO_INPUT_TEST_VTABLE
        ));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_22::new(),
            instantiations: VectorInstantiationInfo_22::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_SUITE_INFO_TURBOSHAFT_INSTRUCTION_SELECTOR_SIMD_SHUFFLE_WITH_ZERO_INPUT_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> {
        get_type_id_turboshaft_instruction_selector_simd_shuffle_with_zero_input_test()
    }
}

impl ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_SUITE_INFO_TURBOSHAFT_INSTRUCTION_SELECTOR_SIMD_SWIZZLE_CONSTANT_TEST_VTABLE
        ));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_23::new(),
            instantiations: VectorInstantiationInfo_23::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_SUITE_INFO_TURBOSHAFT_INSTRUCTION_SELECTOR_SIMD_SWIZZLE_CONSTANT_TEST_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> {
        get_type_id_turboshaft_instruction_selector_simd_swizzle_constant_test()
    }
}

impl ParameterizedTestSuiteInfo<BytecodeGeneratorTest, path> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_BYTECODE_GENERATOR_TEST_VTABLE));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_24::new(),
            instantiations: VectorInstantiationInfo_24::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_BYTECODE_GENERATOR_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> { get_type_id_bytecode_generator_test() }

    #[inline]
    pub unsafe fn register_tests_bytecode_generator_test(&self) {
        let mut generated_instantiations = false;
        rt::scoped!(string, test_suite_name = string::new());
        rt::scoped!(string, test_name = string::new());
        for test_info in rt::each(self.tests.begin_mut().__i, self.tests.end_mut().__i) {
            for instantiation in rt::each(self.instantiations.begin_mut().__i, self.instantiations.end_mut().__i) {
                let instantiation_name = instantiation.name.p();
                let mut generator = rt::room!(ParamGenerator<path>);
                rt::known(instantiation.generator)(generator.p().raw());
                let _generator = rt::guard(generator.p());
                let name_func = instantiation.name_func;
                let file = instantiation.file;
                let line = instantiation.line;
                if !instantiation_name.empty() {
                    rt::object!(string, t = add_string_copy(instantiation_name, c"/".p()));
                    test_suite_name.assign_move(t);
                } else {
                    test_suite_name.clear();
                }
                test_suite_name.add_assign(self.test_suite_name.p());
                let mut i: usize = 0;
                rt::object!(test_param_names = SetStringString::construct());
                rt::object!(ParamIterator<path>, mut begin = generator.begin::<ValuesInIteratorRangeGenerator<path>, ()>());
                rt::object!(ParamIterator<path>, mut end = generator.end::<ValuesInIteratorRangeGenerator<path>, ()>());
                while begin.ne(end.p()) {
                    {
                        let param = begin.deref_path();
                        generated_instantiations = true;
                        test_name.clear();
                        let mut param_name = rt::room!(string);
                        rt::known(name_func)(
                            param_name.p().raw(),
                            Ptr::to(&mut rt::scoped(TestParamInfo::<path>::new_path(param, i)).0).raw(),
                        );
                        let _param_name = rt::guard(param_name.p());
                        if !is_true(Self::is_valid_param_name(param_name.p())) {
                            rt::object!(t = GTestLog::construct(GTestLogSeverity::GTEST_FATAL, c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".p(), 585));
                            print_str(print_str(print_str(print_str(print_string(print_str(print_str(t.get_stream(), c"Condition IsValidParamName(param_name) failed. ".p()), c"Parameterized test name '".p()), param_name.p()), c"' is invalid (contains spaces, dashes, or any non-alphanumeric characters other than underscores), in ".p()), file), c" line ".p()).shl_i32(line), Ptr::new(rt::EMPTY.as_ptr())).shl(Some(endl_plain));
                        }
                        if !is_true(test_param_names.count_string(param_name.p()) == 0) {
                            rt::object!(t = GTestLog::construct(GTestLogSeverity::GTEST_FATAL, c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".p(), 591));
                            print_str(
                                print_str(
                                    print_str(
                                        print_string(
                                            print_str(
                                                print_str(
                                                    t.get_stream(),
                                                    c"Condition test_param_names.count(param_name) == 0 failed. ".p(),
                                                ),
                                                c"Duplicate parameterized test name '".p(),
                                            ),
                                            param_name.p(),
                                        ),
                                        c"', in ".p(),
                                    ),
                                    file,
                                ),
                                c" line ".p(),
                            )
                            .shl_i32(line)
                            .shl(Some(endl_plain));
                        }
                        if !test_info.test_base_name.empty() {
                            test_name.append(test_info.test_base_name.p()).append_i8(c"/".p());
                        }
                        test_name.add_assign(param_name.p());
                        test_param_names.insert_move_2(param_name.p());
                        // No type parameter.
                        {
                            rt::scoped!(string, t = string::new_copy(test_suite_name.p()));
                            let a = test_name.c_str();
                            rt::object!(string, t_2 = print_to_string_3::<Ptr<path>, UniversalPrinter>(param));
                            let a_2 = t_2.c_str();
                            rt::scoped!(CodeLocation, t_3 = CodeLocation::new_copy(test_info.code_location.p()));
                            rt::temp!(t_4, path);
                            make_and_register_test_info(t.p(), a, /* type_param= */ Ptr::null(), a_2, t_3.p(), self.get_test_suite_type_id(), SuiteApiResolver::<BytecodeGeneratorTest>::get_set_up_case_or_suite_bytecode_generator_test(file, line), SuiteApiResolver::<BytecodeGeneratorTest>::get_tear_down_case_or_suite(file, line), test_info.test_meta_factory.arrow().create_test_factory_path({
                                *t_4.p().m() = path::new_copy(param);
                                t_4.live()
                            }));
                        }
                        i = i.wrapping_add(1);
                    }
                    begin.inc_path();
                }
            }
        }
        if !generated_instantiations {
            // There are no generaotrs, or they all generate nothing ...
            insert_synthetic_test_case(
                self.get_test_suite_name(),
                Ptr::to(&mut rt::scoped(CodeLocation::new_copy(self.code_location.p())).0),
                !self.tests.empty(),
            );
        }
    }
}

impl ParameterizedTestSuiteInfo<SourcePositionTest, TupleI32TestCaseData> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_SOURCE_POSITION_TEST_VTABLE));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_25::new(),
            instantiations: VectorInstantiationInfo_25::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_SOURCE_POSITION_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> { get_type_id_source_position_test() }

    #[inline]
    pub unsafe fn register_tests_source_position_test(&self) {
        let mut generated_instantiations = false;
        rt::scoped!(string, test_suite_name = string::new());
        rt::scoped!(string, test_name = string::new());
        for test_info in rt::each(self.tests.begin_mut().__i, self.tests.end_mut().__i) {
            for instantiation in rt::each(self.instantiations.begin_mut().__i, self.instantiations.end_mut().__i) {
                let instantiation_name = instantiation.name.p();
                let mut generator = rt::room!(ParamGenerator<TupleI32TestCaseData>);
                rt::known(instantiation.generator)(generator.p().raw());
                let _generator = rt::guard(generator.p());
                let name_func = instantiation.name_func;
                let file = instantiation.file;
                let line = instantiation.line;
                if !instantiation_name.empty() {
                    rt::object!(string, t = add_string_copy(instantiation_name, c"/".p()));
                    test_suite_name.assign_move(t);
                } else {
                    test_suite_name.clear();
                }
                test_suite_name.add_assign(self.test_suite_name.p());
                let mut i: usize = 0;
                rt::object!(test_param_names = SetStringString::construct());
                rt::object!(ParamIterator<TupleI32TestCaseData>, mut begin = generator.begin::<CartesianProductGeneratorTestCaseData, TupleParamIterator<ParamIterator<i32>, ParamIterator<TestCaseData>>>());
                rt::object!(ParamIterator<TupleI32TestCaseData>, mut end = generator.end::<CartesianProductGeneratorTestCaseData, TupleParamIterator<ParamIterator<i32>, ParamIterator<TestCaseData>>>());
                while begin.ne(end.p()) {
                    {
                        let param = begin.deref::<CartesianProductGeneratorIteratorImplTestCaseData>();
                        generated_instantiations = true;
                        test_name.clear();
                        let mut param_name = rt::room!(string);
                        rt::known(name_func)(param_name.p().raw(), Ptr::to(&mut TestParamInfo::new_2(param, i)).raw());
                        let _param_name = rt::guard(param_name.p());
                        if !is_true(Self::is_valid_param_name(param_name.p())) {
                            rt::object!(t = GTestLog::construct(GTestLogSeverity::GTEST_FATAL, c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".p(), 585));
                            print_str(print_str(print_str(print_str(print_string(print_str(print_str(t.get_stream(), c"Condition IsValidParamName(param_name) failed. ".p()), c"Parameterized test name '".p()), param_name.p()), c"' is invalid (contains spaces, dashes, or any non-alphanumeric characters other than underscores), in ".p()), file), c" line ".p()).shl_i32(line), Ptr::new(rt::EMPTY.as_ptr())).shl(Some(endl_plain));
                        }
                        if !is_true(test_param_names.count_string(param_name.p()) == 0) {
                            rt::object!(t = GTestLog::construct(GTestLogSeverity::GTEST_FATAL, c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".p(), 591));
                            print_str(
                                print_str(
                                    print_str(
                                        print_string(
                                            print_str(
                                                print_str(
                                                    t.get_stream(),
                                                    c"Condition test_param_names.count(param_name) == 0 failed. ".p(),
                                                ),
                                                c"Duplicate parameterized test name '".p(),
                                            ),
                                            param_name.p(),
                                        ),
                                        c"', in ".p(),
                                    ),
                                    file,
                                ),
                                c" line ".p(),
                            )
                            .shl_i32(line)
                            .shl(Some(endl_plain));
                        }
                        if !test_info.test_base_name.empty() {
                            test_name.append(test_info.test_base_name.p()).append_i8(c"/".p());
                        }
                        test_name.add_assign(param_name.p());
                        test_param_names.insert_move_2(param_name.p());
                        // No type parameter.
                        {
                            rt::scoped!(string, t = string::new_copy(test_suite_name.p()));
                            let a = test_name.c_str();
                            rt::object!(
                                string,
                                t_2 = print_to_string_3::<Ptr<TupleI32TestCaseData>, UniversalPrinter>(param)
                            );
                            let a_2 = t_2.c_str();
                            rt::scoped!(CodeLocation, t_3 = CodeLocation::new_copy(test_info.code_location.p()));
                            make_and_register_test_info(
                                t.p(),
                                a,
                                /* type_param= */ Ptr::null(),
                                a_2,
                                t_3.p(),
                                self.get_test_suite_type_id(),
                                SuiteApiResolver::<SourcePositionTest>::get_set_up_case_or_suite_source_position_test(
                                    file, line,
                                ),
                                SuiteApiResolver::<SourcePositionTest>::get_tear_down_case_or_suite(file, line),
                                test_info
                                    .test_meta_factory
                                    .arrow()
                                    .cast::<TestMetaFactory<
                                        SourcePositionTestSourcePositionsEquivalentTest,
                                        TupleI32TestCaseData,
                                    >>()
                                    .create_test_factory(*param),
                            );
                        }
                        i = i.wrapping_add(1);
                    }
                    begin.inc::<CartesianProductGeneratorIteratorImplTestCaseData, (), (), ValuesInIteratorRangeGeneratorIterator<TestCaseData>, (), ()>();
                }
            }
        }
        if !generated_instantiations {
            // There are no generaotrs, or they all generate nothing ...
            insert_synthetic_test_case(
                self.get_test_suite_name(),
                Ptr::to(&mut rt::scoped(CodeLocation::new_copy(self.code_location.p())).0),
                !self.tests.empty(),
            );
        }
    }
}

impl ParameterizedTestSuiteInfoFunctionBodyDecoderTestAtomicInvalid {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_FUNCTION_BODY_DECODER_TEST_ATOMIC_INVALID_VTABLE));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_26::new(),
            instantiations: vector::new(),
            _of: PhantomData,
        };
        this.vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_FUNCTION_BODY_DECODER_TEST_ATOMIC_INVALID_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> {
        get_type_id_function_body_decoder_test_atomic_invalid()
    }
}

impl ParameterizedTestSuiteInfo<FunctionBodyDecoderTestAtomicInvalidPacked, TupleValueTypeSharedFlagSharedFlagTag> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_FUNCTION_BODY_DECODER_TEST_ATOMIC_INVALID_PACKED_VTABLE));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_27::new(),
            instantiations: VectorInstantiationInfo_26::new(),
            _of: PhantomData,
        };
        this.vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_FUNCTION_BODY_DECODER_TEST_ATOMIC_INVALID_PACKED_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> {
        get_type_id_function_body_decoder_test_atomic_invalid_packed()
    }
}

impl ParameterizedTestSuiteInfoFunctionBodyDecoderTestAtomicRMWInvalid {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_FUNCTION_BODY_DECODER_TEST_ATOMIC_RMW_INVALID_VTABLE));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_28::new(),
            instantiations: vector::new(),
            _of: PhantomData,
        };
        this.vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_FUNCTION_BODY_DECODER_TEST_ATOMIC_RMW_INVALID_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> {
        get_type_id_function_body_decoder_test_atomic_rmw_invalid()
    }
}

impl ParameterizedTestSuiteInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_FUNCTION_BODY_DECODER_TEST_ON_BOTH_MEMORY_TYPES_VTABLE));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_29::new(),
            instantiations: VectorInstantiationInfo_27::new(),
            _of: PhantomData,
        };
        this.vptr =
            Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_FUNCTION_BODY_DECODER_TEST_ON_BOTH_MEMORY_TYPES_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> {
        get_type_id_function_body_decoder_test_on_both_memory_types()
    }
}

impl ParameterizedTestSuiteInfo<FunctionBodyDecoderTestTable64, AddressType> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_FUNCTION_BODY_DECODER_TEST_TABLE64_VTABLE));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_30::new(),
            instantiations: VectorInstantiationInfo_28::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_FUNCTION_BODY_DECODER_TEST_TABLE64_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> { get_type_id_function_body_decoder_test_table64() }
}

impl ParameterizedTestSuiteInfo<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_SUITE_INFO_PARAMETERIZED_MEMORY_PROTECTION_TEST_WITH_SIGNAL_HANDLING_VTABLE
        ));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_31::new(),
            instantiations: VectorInstantiationInfo_29::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(
            PARAMETERIZED_TEST_SUITE_INFO_PARAMETERIZED_MEMORY_PROTECTION_TEST_WITH_SIGNAL_HANDLING_VTABLE
        ));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> {
        get_type_id_parameterized_memory_protection_test_with_signal_handling()
    }

    #[inline]
    pub unsafe fn register_tests_parameterized_memory_protection_test_with_signal_handling(&self) {
        let mut generated_instantiations = false;
        rt::scoped!(string, test_suite_name = string::new());
        rt::scoped!(string, test_name = string::new());
        for test_info in rt::each(self.tests.begin_mut().__i, self.tests.end_mut().__i) {
            for instantiation in rt::each(self.instantiations.begin_mut().__i, self.instantiations.end_mut().__i) {
                let instantiation_name = instantiation.name.p();
                let mut generator = rt::room!(ParamGenerator<TupleBoolBool>);
                rt::known(instantiation.generator)(generator.p().raw());
                let _generator = rt::guard(generator.p());
                let name_func = instantiation.name_func;
                let file = instantiation.file;
                let line = instantiation.line;
                if !instantiation_name.empty() {
                    rt::object!(string, t = add_string_copy(instantiation_name, c"/".p()));
                    test_suite_name.assign_move(t);
                } else {
                    test_suite_name.clear();
                }
                test_suite_name.add_assign(self.test_suite_name.p());
                let mut i: usize = 0;
                rt::object!(test_param_names = SetStringString::construct());
                rt::object!(ParamIterator<TupleBoolBool>, mut begin = generator.begin::<CartesianProductGeneratorBoolBool, TupleParamIterator<ParamIterator<bool>, ParamIterator<bool>>>());
                rt::object!(ParamIterator<TupleBoolBool>, mut end = generator.end::<CartesianProductGeneratorBoolBool, TupleParamIterator<ParamIterator<bool>, ParamIterator<bool>>>());
                while begin.ne(end.p()) {
                    {
                        let param = begin.deref::<CartesianProductGeneratorIteratorImplBoolBool>();
                        generated_instantiations = true;
                        test_name.clear();
                        let mut param_name = rt::room!(string);
                        rt::known(name_func)(param_name.p().raw(), Ptr::to(&mut TestParamInfo::new(*param, i)).raw());
                        let _param_name = rt::guard(param_name.p());
                        if !is_true(Self::is_valid_param_name(param_name.p())) {
                            rt::object!(t = GTestLog::construct(GTestLogSeverity::GTEST_FATAL, c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".p(), 585));
                            print_str(print_str(print_str(print_str(print_string(print_str(print_str(t.get_stream(), c"Condition IsValidParamName(param_name) failed. ".p()), c"Parameterized test name '".p()), param_name.p()), c"' is invalid (contains spaces, dashes, or any non-alphanumeric characters other than underscores), in ".p()), file), c" line ".p()).shl_i32(line), Ptr::new(rt::EMPTY.as_ptr())).shl(Some(endl_plain));
                        }
                        if !is_true(test_param_names.count_string(param_name.p()) == 0) {
                            rt::object!(t = GTestLog::construct(GTestLogSeverity::GTEST_FATAL, c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".p(), 591));
                            print_str(
                                print_str(
                                    print_str(
                                        print_string(
                                            print_str(
                                                print_str(
                                                    t.get_stream(),
                                                    c"Condition test_param_names.count(param_name) == 0 failed. ".p(),
                                                ),
                                                c"Duplicate parameterized test name '".p(),
                                            ),
                                            param_name.p(),
                                        ),
                                        c"', in ".p(),
                                    ),
                                    file,
                                ),
                                c" line ".p(),
                            )
                            .shl_i32(line)
                            .shl(Some(endl_plain));
                        }
                        if !test_info.test_base_name.empty() {
                            test_name.append(test_info.test_base_name.p()).append_i8(c"/".p());
                        }
                        test_name.add_assign(param_name.p());
                        test_param_names.insert_move_2(param_name.p());
                        // No type parameter.
                        {
                            rt::scoped!(string, t = string::new_copy(test_suite_name.p()));
                            let a = test_name.c_str();
                            rt::object!(string, t_2 = print_to_string_3::<Ptr<TupleBoolBool>, UniversalPrinter>(param));
                            let a_2 = t_2.c_str();
                            rt::scoped!(CodeLocation, t_3 = CodeLocation::new_copy(test_info.code_location.p()));
                            make_and_register_test_info(t.p(), a, /* type_param= */ Ptr::null(), a_2, t_3.p(), self.get_test_suite_type_id(), SuiteApiResolver::<ParameterizedMemoryProtectionTestWithSignalHandling>::get_set_up_case_or_suite(file, line), SuiteApiResolver::<ParameterizedMemoryProtectionTestWithSignalHandling>::get_tear_down_case_or_suite(file, line), test_info.test_meta_factory.arrow().cast::<TestMetaFactory<ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest, TupleBoolBool>>().create_test_factory(*param));
                        }
                        i = i.wrapping_add(1);
                    }
                    begin.inc::<CartesianProductGeneratorIteratorImplBoolBool, (), (), ValuesInIteratorRangeGeneratorIterator<bool, __bit_iterator<VectorBool, true>>, (), ()>();
                }
            }
        }
        if !generated_instantiations {
            // There are no generaotrs, or they all generate nothing ...
            insert_synthetic_test_case(
                self.get_test_suite_name(),
                Ptr::to(&mut rt::scoped(CodeLocation::new_copy(self.code_location.p())).0),
                !self.tests.empty(),
            );
        }
    }
}

impl ParameterizedTestSuiteInfo<TrapHandlerTest, TrapHandlerStyle> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_TRAP_HANDLER_TEST_VTABLE));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_32::new(),
            instantiations: VectorInstantiationInfo_30::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_TRAP_HANDLER_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> { get_type_id_trap_handler_test() }
}

impl ParameterizedTestSuiteInfo<WasmUseCounterTest, CompileType> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_WASM_USE_COUNTER_TEST_VTABLE));
        self.instantiations.destroy_2();
        self.tests.destroy_2();
        self.code_location.destroy();
        self.test_suite_name.destroy();
        ParameterizedTestSuiteInfoBase::destroy(self);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<string>, code_location: Ptr<CodeLocation>) -> Self {
        let mut this = Self {
            base: ParameterizedTestSuiteInfoBase::new(),
            test_suite_name: string::new_move(name),
            code_location: CodeLocation::new_move(code_location),
            tests: VectorTestInfo_33::new(),
            instantiations: VectorInstantiationInfo_31::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_WASM_USE_COUNTER_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> { get_type_id_wasm_use_counter_test() }
}

/// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
///
/// ParameterizedTestSuiteInfo accumulates tests obtained from TEST_P
/// macro invocations for a particular test suite and generators
/// obtained from INSTANTIATE_TEST_SUITE_P macro invocations for that
/// test suite. It registers tests with all values generated by all
/// generators when asked.
/// class ParameterizedTestSuiteInfo
pub static PARAMETERIZED_TEST_SUITE_INFO_RANDOM_NUMBER_GENERATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestSuiteInfoVtable<RandomNumberGeneratorTest, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<RandomNumberGeneratorTest, i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe { (*p0).register_tests_random_number_generator_test() },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_BYTECODE_VERIFIER_FORBIDDEN_RUNTIME_FUNCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestSuiteInfoVtable<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe {
            (*p0).register_tests_5::<BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest>()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_EXPERIMENTAL_FLAG_IMPLICATION_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestSuiteInfoVtable<ExperimentalFlagImplicationTest, FlagAndName>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<ExperimentalFlagImplicationTest, FlagAndName> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe { (*p0).register_tests_experimental_flag_implication_test() },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_MICROTASK_QUEUE_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestSuiteInfoVtable<MicrotaskQueueTest, MicrotaskQueueTestConfig>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<MicrotaskQueueTest, MicrotaskQueueTestConfig> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe { (*p0).register_tests_microtask_queue_test() },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_SLOT_CONSTRAINT_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestSuiteInfoVtable<SlotConstraintTest, TupleParameterType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<SlotConstraintTest, TupleParameterType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe { (*p0).register_tests_slot_constraint_test() },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_COMMON_SHARED_OPERATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestSuiteInfoVtable<CommonSharedOperatorTest, SharedOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<CommonSharedOperatorTest, SharedOperator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe { (*p0).register_tests() },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_JS_SHARED_OPERATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestSuiteInfoVtable<JSSharedOperatorTest, js_operator_unittest::SharedOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<JSSharedOperatorTest, js_operator_unittest::SharedOperator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe { (*p0).register_tests() },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_MACHINE_LOAD_OPERATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestSuiteInfoVtable<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<MachineLoadOperatorTest, TupleMachineRepresentationMachineType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe {
            (*p0).register_tests_2::<CartesianProductGeneratorMachineType, TupleParamIterator<ParamIterator<MachineRepresentation>, ParamIterator<MachineType>>, CartesianProductGeneratorIteratorImplMachineType, MachineType, ValuesInIteratorRangeGeneratorIterator<MachineType>, ValuesInIteratorRangeGeneratorIterator<MachineType>, (), ()>()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_MACHINE_STORE_OPERATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<
        ParameterizedTestSuiteInfoVtable<MachineStoreOperatorTest, TupleMachineRepresentationMachineRepresentation>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<
        MachineStoreOperatorTest,
        TupleMachineRepresentationMachineRepresentation,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe {
            (*p0).register_tests_2::<CartesianProductGeneratorMachineRepresentation, TupleParamIterator<ParamIterator<MachineRepresentation>, ParamIterator<TupleMachineRepresentationWriteBarrierKind>>, CartesianProductGeneratorIteratorImplMachineRepresentation, TupleMachineRepresentationWriteBarrierKind, CartesianProductGeneratorIteratorImplWriteBarrierKind, CartesianProductGeneratorIteratorImplWriteBarrierKind, WriteBarrierKind, ValuesInIteratorRangeGeneratorIterator<WriteBarrierKind>>()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_SIMPLIFIED_ELEMENT_ACCESS_OPERATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestSuiteInfoVtable<SimplifiedElementAccessOperatorTest, ElementAccess>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<SimplifiedElementAccessOperatorTest, ElementAccess> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe { (*p0).register_tests() },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_SIMPLIFIED_PURE_OPERATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestSuiteInfoVtable<SimplifiedPureOperatorTest, PureOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<SimplifiedPureOperatorTest, PureOperator> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe { (*p0).register_tests() },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_LOOP_UNROLLING_ANALYZER_SMALL_LOOP_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestSuiteInfoVtable<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe { (*p0).register_tests() },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_LOOP_UNROLLING_ANALYZER_PARTIAL_UNROLL_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestSuiteInfoVtable<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe { (*p0).register_tests_loop_unrolling_analyzer_partial_unroll_test() },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_MACHINE_TYPE_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestSuiteInfoVtable<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe { (*p0).register_tests_3() },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_TURBOSHAFT_INSTRUCTION_SELECTOR_CHANGE_UINT32_TO_UINT64_TEST_VTABLE:
    rt::Const<(
        rt::VTable<
            ParameterizedTestSuiteInfoVtable<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe {
            (*p0).register_tests_5::<TurboshaftInstructionSelectorChangeUint32ToUint64TestChangeUint32ToUint64Test>()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_TURBOSHAFT_INSTRUCTION_SELECTOR_CHANGE_INT32_TO_INT64_TEST_VTABLE: rt::Const<
    (
        rt::VTable<
            ParameterizedTestSuiteInfoVtable<
                TurboshaftInstructionSelectorChangeInt32ToInt64Test,
                LoadWithToInt64Extension,
            >,
        >,
    ),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<
        TurboshaftInstructionSelectorChangeInt32ToInt64Test,
        LoadWithToInt64Extension,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe {
            (*p0)
                .register_tests_5::<TurboshaftInstructionSelectorChangeInt32ToInt64TestChangeInt32ToInt64WithLoadTest>()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_TURBOSHAFT_INSTRUCTION_SELECTOR_ELIDED_CHANGE_UINT32_TO_UINT64_TEST_VTABLE:
    rt::Const<(
        rt::VTable<
            ParameterizedTestSuiteInfoVtable<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe {
            (*p0).register_tests_4::<TurboshaftInstructionSelectorElidedChangeUint32ToUint64TestParameterTest>()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_TURBOSHAFT_INSTRUCTION_SELECTOR_MEMORY_ACCESS_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestSuiteInfoVtable<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe { (*p0).register_tests_3() },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_TURBOSHAFT_INSTRUCTION_SELECTOR_ADD_SUB128_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestSuiteInfoVtable<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe {
            (*p0).register_tests_2::<ValuesInIteratorRangeGenerator<AddOrSub128>, (), ValuesInIteratorRangeGeneratorIterator<AddOrSub128>, (), (), (), (), ()>()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_TURBOSHAFT_INSTRUCTION_SELECTOR_SIMD_ARCH_SHUFFLE_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestSuiteInfoVtable<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe {
            (*p0).register_tests_4::<TurboshaftInstructionSelectorSIMDArchShuffleTestSIMDArchShuffleTest>()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_TURBOSHAFT_INSTRUCTION_SELECTOR_BRANCH_IF_OVERFLOW_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestSuiteInfoVtable<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe { (*p0).register_tests() },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_TURBOSHAFT_INSTRUCTION_SELECTOR_SIMD_SHUFFLE_WITH_ZERO_INPUT_TEST_VTABLE:
    rt::Const<(
        rt::VTable<
            ParameterizedTestSuiteInfoVtable<
                TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
                ShuffleWithZeroInput,
            >,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<
        TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
        ShuffleWithZeroInput,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe {
            (*p0).register_tests_4::<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTestSIMDShuffleWithZeroInputTestTest>()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_TURBOSHAFT_INSTRUCTION_SELECTOR_SIMD_SWIZZLE_CONSTANT_TEST_VTABLE: rt::Const<
    (
        rt::VTable<
            ParameterizedTestSuiteInfoVtable<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>,
        >,
    ),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe {
            (*p0).register_tests_4::<TurboshaftInstructionSelectorSIMDSwizzleConstantTestSimdSwizzleConstantTest>()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_BYTECODE_GENERATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestSuiteInfoVtable<BytecodeGeneratorTest, path>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<BytecodeGeneratorTest, path> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe { (*p0).register_tests_bytecode_generator_test() },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_SOURCE_POSITION_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestSuiteInfoVtable<SourcePositionTest, TupleI32TestCaseData>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<SourcePositionTest, TupleI32TestCaseData> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe { (*p0).register_tests_source_position_test() },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_FUNCTION_BODY_DECODER_TEST_ATOMIC_INVALID_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestSuiteInfoVtableFunctionBodyDecoderTestAtomicInvalid>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtableFunctionBodyDecoderTestAtomicInvalid {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe {
            (*p0).register_tests_2::<CartesianProductGeneratorBoolValueType, TupleValueTypeParamIterator, CartesianProductGeneratorIteratorImplBoolValueType, _, _, _, _, _>()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_FUNCTION_BODY_DECODER_TEST_ATOMIC_INVALID_PACKED_VTABLE: rt::Const<(
    rt::VTable<
        ParameterizedTestSuiteInfoVtable<
            FunctionBodyDecoderTestAtomicInvalidPacked,
            TupleValueTypeSharedFlagSharedFlagTag,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<
        FunctionBodyDecoderTestAtomicInvalidPacked,
        TupleValueTypeSharedFlagSharedFlagTag,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe {
            (*p0).register_tests_2::<CartesianProductGeneratorSharedFlag, TupleParamIterator<ParamIterator<ValueType>, ParamIterator<SharedFlag>>, CartesianProductGeneratorIteratorImplSharedFlag, SharedFlag, (), ValuesInIteratorRangeGeneratorIterator<SharedFlag>, (), ()>()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_FUNCTION_BODY_DECODER_TEST_ATOMIC_RMW_INVALID_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestSuiteInfoVtableFunctionBodyDecoderTestAtomicRMWInvalid>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtableFunctionBodyDecoderTestAtomicRMWInvalid {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe {
            (*p0).register_tests_2::<CartesianProductGeneratorBoolValueType, TupleValueTypeParamIterator, CartesianProductGeneratorIteratorImplBoolValueType, _, _, _, _, _>()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_FUNCTION_BODY_DECODER_TEST_ON_BOTH_MEMORY_TYPES_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestSuiteInfoVtable<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe { (*p0).register_tests_3() },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_FUNCTION_BODY_DECODER_TEST_TABLE64_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestSuiteInfoVtable<FunctionBodyDecoderTestTable64, AddressType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<FunctionBodyDecoderTestTable64, AddressType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe { (*p0).register_tests_3() },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_PARAMETERIZED_MEMORY_PROTECTION_TEST_WITH_SIGNAL_HANDLING_VTABLE: rt::Const<
    (
        rt::VTable<
            ParameterizedTestSuiteInfoVtable<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool>,
        >,
    ),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe {
            (*p0).register_tests_parameterized_memory_protection_test_with_signal_handling()
        },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_TRAP_HANDLER_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestSuiteInfoVtable<TrapHandlerTest, TrapHandlerStyle>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<TrapHandlerTest, TrapHandlerStyle> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe { (*p0).register_tests_3() },
        _of: PhantomData,
    },
},));

pub static PARAMETERIZED_TEST_SUITE_INFO_WASM_USE_COUNTER_TEST_VTABLE: rt::Const<(
    rt::VTable<ParameterizedTestSuiteInfoVtable<WasmUseCounterTest, CompileType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParameterizedTestSuiteInfoVtable::<WasmUseCounterTest, CompileType> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_test_suite_name: |p0| unsafe {
            let p_ = (*p0).get_test_suite_name();
            p_.raw() as *const string
        },
        get_test_suite_type_id: |p0| unsafe { (*p0).get_test_suite_type_id().raw() as *const rt::c_void },
        register_tests: |p0| unsafe { (*p0).register_tests_3() },
        _of: PhantomData,
    },
},));

impl ParameterizedTestSuiteRegistry {
    /// Looks up or creates and returns a structure containing information about
    /// tests and instantiations of a particular test suite.
    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_random_number_generator_test(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfo<RandomNumberGeneratorTest, i32>> {
        let mut typed_test_info: Ptr<ParameterizedTestSuiteInfo<RandomNumberGeneratorTest, i32>> = Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id() != get_type_id_random_number_generator_test() {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<RandomNumberGeneratorTest, i32>,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(
                rt::operator_new(size_of::<ParameterizedTestSuiteInfo<RandomNumberGeneratorTest, i32>>())
                    .cast::<ParameterizedTestSuiteInfo<RandomNumberGeneratorTest, i32>>(),
                ParameterizedTestSuiteInfo::<RandomNumberGeneratorTest, i32>::new(
                    Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0),
                    Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0),
                ),
            );
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_bytecode_verifier_forbidden_runtime_function_test(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>> {
        let mut typed_test_info: Ptr<
            ParameterizedTestSuiteInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>,
        > = Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id()
                != get_type_id_bytecode_verifier_forbidden_runtime_function_test()
            {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(
                rt::operator_new(size_of::<
                    ParameterizedTestSuiteInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>,
                >())
                .cast::<ParameterizedTestSuiteInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>>(),
                ParameterizedTestSuiteInfo::<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>::new(
                    Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0),
                    Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0),
                ),
            );
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_experimental_flag_implication_test(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfo<ExperimentalFlagImplicationTest, FlagAndName>> {
        let mut typed_test_info: Ptr<ParameterizedTestSuiteInfo<ExperimentalFlagImplicationTest, FlagAndName>> =
            Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id() != get_type_id_experimental_flag_implication_test() {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<ExperimentalFlagImplicationTest, FlagAndName>,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(
                rt::operator_new(size_of::<ParameterizedTestSuiteInfo<ExperimentalFlagImplicationTest, FlagAndName>>())
                    .cast::<ParameterizedTestSuiteInfo<ExperimentalFlagImplicationTest, FlagAndName>>(),
                ParameterizedTestSuiteInfo::<ExperimentalFlagImplicationTest, FlagAndName>::new(
                    Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0),
                    Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0),
                ),
            );
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_microtask_queue_test(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>> {
        let mut typed_test_info: Ptr<ParameterizedTestSuiteInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>> =
            Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id() != get_type_id_microtask_queue_test() {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(
                rt::operator_new(size_of::<ParameterizedTestSuiteInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>>())
                    .cast::<ParameterizedTestSuiteInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>>(),
                ParameterizedTestSuiteInfo::<MicrotaskQueueTest, MicrotaskQueueTestConfig>::new(
                    Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0),
                    Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0),
                ),
            );
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_slot_constraint_test(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfo<SlotConstraintTest, TupleParameterType>> {
        let mut typed_test_info: Ptr<ParameterizedTestSuiteInfo<SlotConstraintTest, TupleParameterType>> = Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id() != get_type_id_slot_constraint_test() {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<SlotConstraintTest, TupleParameterType>,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(
                rt::operator_new(size_of::<ParameterizedTestSuiteInfo<SlotConstraintTest, TupleParameterType>>())
                    .cast::<ParameterizedTestSuiteInfo<SlotConstraintTest, TupleParameterType>>(),
                ParameterizedTestSuiteInfo::<SlotConstraintTest, TupleParameterType>::new(
                    Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0),
                    Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0),
                ),
            );
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_common_shared_operator_test(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfo<CommonSharedOperatorTest, SharedOperator>> {
        let mut typed_test_info: Ptr<ParameterizedTestSuiteInfo<CommonSharedOperatorTest, SharedOperator>> =
            Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id() != get_type_id_common_shared_operator_test() {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<CommonSharedOperatorTest, SharedOperator>,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(
                rt::operator_new(size_of::<ParameterizedTestSuiteInfo<CommonSharedOperatorTest, SharedOperator>>())
                    .cast::<ParameterizedTestSuiteInfo<CommonSharedOperatorTest, SharedOperator>>(),
                ParameterizedTestSuiteInfo::<CommonSharedOperatorTest, SharedOperator>::new(
                    Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0),
                    Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0),
                ),
            );
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_js_shared_operator_test(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>> {
        let mut typed_test_info: Ptr<
            ParameterizedTestSuiteInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>,
        > = Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id() != get_type_id_js_shared_operator_test() {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(
                rt::operator_new(size_of::<
                    ParameterizedTestSuiteInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>,
                >())
                .cast::<ParameterizedTestSuiteInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>>(),
                ParameterizedTestSuiteInfo::<JSSharedOperatorTest, js_operator_unittest::SharedOperator>::new(
                    Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0),
                    Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0),
                ),
            );
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_machine_load_operator_test(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>> {
        let mut typed_test_info: Ptr<
            ParameterizedTestSuiteInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>,
        > = Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id() != get_type_id_machine_load_operator_test() {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(
                rt::operator_new(size_of::<
                    ParameterizedTestSuiteInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>,
                >())
                .cast::<ParameterizedTestSuiteInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>>(),
                ParameterizedTestSuiteInfo::<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>::new(
                    Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0),
                    Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0),
                ),
            );
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_machine_store_operator_test(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfo<MachineStoreOperatorTest, TupleMachineRepresentationMachineRepresentation>>
    {
        let mut typed_test_info: Ptr<
            ParameterizedTestSuiteInfo<MachineStoreOperatorTest, TupleMachineRepresentationMachineRepresentation>,
        > = Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id() != get_type_id_machine_store_operator_test() {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<
                        MachineStoreOperatorTest,
                        TupleMachineRepresentationMachineRepresentation,
                    >,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info =
                rt::new_at(
                    rt::operator_new(size_of::<
                        ParameterizedTestSuiteInfo<
                            MachineStoreOperatorTest,
                            TupleMachineRepresentationMachineRepresentation,
                        >,
                    >())
                    .cast::<ParameterizedTestSuiteInfo<
                        MachineStoreOperatorTest,
                        TupleMachineRepresentationMachineRepresentation,
                    >>(),
                    ParameterizedTestSuiteInfo::<
                        MachineStoreOperatorTest,
                        TupleMachineRepresentationMachineRepresentation,
                    >::new(
                        Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0),
                        Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0),
                    ),
                );
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_simplified_element_access_operator_test(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfo<SimplifiedElementAccessOperatorTest, ElementAccess>> {
        let mut typed_test_info: Ptr<ParameterizedTestSuiteInfo<SimplifiedElementAccessOperatorTest, ElementAccess>> =
            Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id() != get_type_id_simplified_element_access_operator_test() {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<SimplifiedElementAccessOperatorTest, ElementAccess>,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(
                rt::operator_new(size_of::<
                    ParameterizedTestSuiteInfo<SimplifiedElementAccessOperatorTest, ElementAccess>,
                >())
                .cast::<ParameterizedTestSuiteInfo<SimplifiedElementAccessOperatorTest, ElementAccess>>(),
                ParameterizedTestSuiteInfo::<SimplifiedElementAccessOperatorTest, ElementAccess>::new(
                    Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0),
                    Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0),
                ),
            );
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_simplified_pure_operator_test(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfo<SimplifiedPureOperatorTest, PureOperator>> {
        let mut typed_test_info: Ptr<ParameterizedTestSuiteInfo<SimplifiedPureOperatorTest, PureOperator>> =
            Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id() != get_type_id_simplified_pure_operator_test() {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<SimplifiedPureOperatorTest, PureOperator>,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(
                rt::operator_new(size_of::<ParameterizedTestSuiteInfo<SimplifiedPureOperatorTest, PureOperator>>())
                    .cast::<ParameterizedTestSuiteInfo<SimplifiedPureOperatorTest, PureOperator>>(),
                ParameterizedTestSuiteInfo::<SimplifiedPureOperatorTest, PureOperator>::new(
                    Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0),
                    Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0),
                ),
            );
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_loop_unrolling_analyzer_small_loop_test(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>> {
        let mut typed_test_info: Ptr<ParameterizedTestSuiteInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>> =
            Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id() != get_type_id_loop_unrolling_analyzer_small_loop_test() {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(
                rt::operator_new(
                    size_of::<ParameterizedTestSuiteInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>>(),
                )
                .cast::<ParameterizedTestSuiteInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>>(),
                ParameterizedTestSuiteInfo::<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>::new(
                    Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0),
                    Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0),
                ),
            );
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_loop_unrolling_analyzer_partial_unroll_test(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>> {
        let mut typed_test_info: Ptr<
            ParameterizedTestSuiteInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>,
        > = Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id() != get_type_id_loop_unrolling_analyzer_partial_unroll_test() {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(
                rt::operator_new(size_of::<
                    ParameterizedTestSuiteInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>,
                >())
                .cast::<ParameterizedTestSuiteInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>>(),
                ParameterizedTestSuiteInfo::<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>::new(
                    Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0),
                    Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0),
                ),
            );
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_machine_type(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType>> {
        let mut typed_test_info: Ptr<
            ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType>,
        > = Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id() != get_type_id_machine_type() {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType>,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(rt::operator_new(size_of::<ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType>>()).cast::<ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType>>(), ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType>::new(Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0), Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0)));
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_turboshaft_instruction_selector_change_uint32_to_uint64_test(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>> {
        let mut typed_test_info: Ptr<
            ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>,
        > = Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id()
                != get_type_id_turboshaft_instruction_selector_change_uint32_to_uint64_test()
            {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(rt::operator_new(size_of::<ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>>()).cast::<ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>>(), ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>::new(Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0), Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0)));
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_turboshaft_instruction_selector_change_int32_to_int64_test(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorChangeInt32ToInt64Test, LoadWithToInt64Extension>>
    {
        let mut typed_test_info: Ptr<
            ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorChangeInt32ToInt64Test, LoadWithToInt64Extension>,
        > = Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id()
                != get_type_id_turboshaft_instruction_selector_change_int32_to_int64_test()
            {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<
                        TurboshaftInstructionSelectorChangeInt32ToInt64Test,
                        LoadWithToInt64Extension,
                    >,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(
                rt::operator_new(size_of::<
                    ParameterizedTestSuiteInfo<
                        TurboshaftInstructionSelectorChangeInt32ToInt64Test,
                        LoadWithToInt64Extension,
                    >,
                >())
                .cast::<ParameterizedTestSuiteInfo<
                    TurboshaftInstructionSelectorChangeInt32ToInt64Test,
                    LoadWithToInt64Extension,
                >>(),
                ParameterizedTestSuiteInfo::<
                    TurboshaftInstructionSelectorChangeInt32ToInt64Test,
                    LoadWithToInt64Extension,
                >::new(
                    Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0),
                    Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0),
                ),
            );
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_turboshaft_instruction_selector_elided_change_uint32_to_uint64_test(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>> {
        let mut typed_test_info: Ptr<
            ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>,
        > = Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id()
                != get_type_id_turboshaft_instruction_selector_elided_change_uint32_to_uint64_test()
            {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(rt::operator_new(size_of::<ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>>()).cast::<ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>>(), ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>::new(Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0), Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0)));
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_turboshaft_instruction_selector_memory_access_test(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>> {
        let mut typed_test_info: Ptr<
            ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>,
        > = Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id()
                != get_type_id_turboshaft_instruction_selector_memory_access_test()
            {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(
                rt::operator_new(size_of::<
                    ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>,
                >())
                .cast::<ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>>(),
                ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>::new(
                    Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0),
                    Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0),
                ),
            );
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_turboshaft_instruction_selector_add_sub128_test(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>> {
        let mut typed_test_info: Ptr<
            ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>,
        > = Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id() != get_type_id_turboshaft_instruction_selector_add_sub128_test()
            {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(
                rt::operator_new(size_of::<
                    ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>,
                >())
                .cast::<ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>>(),
                ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>::new(
                    Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0),
                    Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0),
                ),
            );
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_turboshaft_instruction_selector_simd_arch_shuffle_test(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>> {
        let mut typed_test_info: Ptr<
            ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>,
        > = Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id()
                != get_type_id_turboshaft_instruction_selector_simd_arch_shuffle_test()
            {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(
                rt::operator_new(size_of::<
                    ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>,
                >())
                .cast::<ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>>(),
                ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>::new(
                    Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0),
                    Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0),
                ),
            );
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_turboshaft_instruction_selector_branch_if_overflow_test(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>> {
        let mut typed_test_info: Ptr<
            ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>,
        > = Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id()
                != get_type_id_turboshaft_instruction_selector_branch_if_overflow_test()
            {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(
                rt::operator_new(size_of::<
                    ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>,
                >())
                .cast::<ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>>(
                ),
                ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>::new(
                    Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0),
                    Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0),
                ),
            );
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_turboshaft_instruction_selector_simd_shuffle_with_zero_input_test(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest, ShuffleWithZeroInput>>
    {
        let mut typed_test_info: Ptr<
            ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest, ShuffleWithZeroInput>,
        > = Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id()
                != get_type_id_turboshaft_instruction_selector_simd_shuffle_with_zero_input_test()
            {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<
                        TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
                        ShuffleWithZeroInput,
                    >,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(
                rt::operator_new(size_of::<
                    ParameterizedTestSuiteInfo<
                        TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
                        ShuffleWithZeroInput,
                    >,
                >())
                .cast::<ParameterizedTestSuiteInfo<
                    TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
                    ShuffleWithZeroInput,
                >>(),
                ParameterizedTestSuiteInfo::<
                    TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
                    ShuffleWithZeroInput,
                >::new(
                    Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0),
                    Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0),
                ),
            );
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_turboshaft_instruction_selector_simd_swizzle_constant_test(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>> {
        let mut typed_test_info: Ptr<
            ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>,
        > = Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id()
                != get_type_id_turboshaft_instruction_selector_simd_swizzle_constant_test()
            {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(rt::operator_new(size_of::<ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>>()).cast::<ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>>(), ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>::new(Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0), Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0)));
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_bytecode_generator_test(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfo<BytecodeGeneratorTest, path>> {
        let mut typed_test_info: Ptr<ParameterizedTestSuiteInfo<BytecodeGeneratorTest, path>> = Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id() != get_type_id_bytecode_generator_test() {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<BytecodeGeneratorTest, path>,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(
                rt::operator_new(size_of::<ParameterizedTestSuiteInfo<BytecodeGeneratorTest, path>>())
                    .cast::<ParameterizedTestSuiteInfo<BytecodeGeneratorTest, path>>(),
                ParameterizedTestSuiteInfo::<BytecodeGeneratorTest, path>::new(
                    Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0),
                    Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0),
                ),
            );
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_source_position_test(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfo<SourcePositionTest, TupleI32TestCaseData>> {
        let mut typed_test_info: Ptr<ParameterizedTestSuiteInfo<SourcePositionTest, TupleI32TestCaseData>> =
            Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id() != get_type_id_source_position_test() {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<SourcePositionTest, TupleI32TestCaseData>,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(
                rt::operator_new(size_of::<ParameterizedTestSuiteInfo<SourcePositionTest, TupleI32TestCaseData>>())
                    .cast::<ParameterizedTestSuiteInfo<SourcePositionTest, TupleI32TestCaseData>>(),
                ParameterizedTestSuiteInfo::<SourcePositionTest, TupleI32TestCaseData>::new(
                    Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0),
                    Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0),
                ),
            );
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_function_body_decoder_test_atomic_invalid(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfoFunctionBodyDecoderTestAtomicInvalid> {
        let mut typed_test_info: Ptr<ParameterizedTestSuiteInfoFunctionBodyDecoderTestAtomicInvalid> = Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id() != get_type_id_function_body_decoder_test_atomic_invalid() {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfoFunctionBodyDecoderTestAtomicInvalid,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(
                rt::operator_new(size_of::<ParameterizedTestSuiteInfoFunctionBodyDecoderTestAtomicInvalid>())
                    .cast::<ParameterizedTestSuiteInfoFunctionBodyDecoderTestAtomicInvalid>(),
                ParameterizedTestSuiteInfoFunctionBodyDecoderTestAtomicInvalid::new(
                    Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0),
                    Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0),
                ),
            );
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_function_body_decoder_test_atomic_invalid_packed(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<
        ParameterizedTestSuiteInfo<FunctionBodyDecoderTestAtomicInvalidPacked, TupleValueTypeSharedFlagSharedFlagTag>,
    > {
        let mut typed_test_info: Ptr<
            ParameterizedTestSuiteInfo<
                FunctionBodyDecoderTestAtomicInvalidPacked,
                TupleValueTypeSharedFlagSharedFlagTag,
            >,
        > = Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id()
                != get_type_id_function_body_decoder_test_atomic_invalid_packed()
            {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<
                        FunctionBodyDecoderTestAtomicInvalidPacked,
                        TupleValueTypeSharedFlagSharedFlagTag,
                    >,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(
                rt::operator_new(size_of::<
                    ParameterizedTestSuiteInfo<
                        FunctionBodyDecoderTestAtomicInvalidPacked,
                        TupleValueTypeSharedFlagSharedFlagTag,
                    >,
                >())
                .cast::<ParameterizedTestSuiteInfo<
                    FunctionBodyDecoderTestAtomicInvalidPacked,
                    TupleValueTypeSharedFlagSharedFlagTag,
                >>(),
                ParameterizedTestSuiteInfo::<
                    FunctionBodyDecoderTestAtomicInvalidPacked,
                    TupleValueTypeSharedFlagSharedFlagTag,
                >::new(
                    Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0),
                    Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0),
                ),
            );
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_function_body_decoder_test_atomic_rmw_invalid(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfoFunctionBodyDecoderTestAtomicRMWInvalid> {
        let mut typed_test_info: Ptr<ParameterizedTestSuiteInfoFunctionBodyDecoderTestAtomicRMWInvalid> = Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id() != get_type_id_function_body_decoder_test_atomic_rmw_invalid() {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfoFunctionBodyDecoderTestAtomicRMWInvalid,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(
                rt::operator_new(size_of::<ParameterizedTestSuiteInfoFunctionBodyDecoderTestAtomicRMWInvalid>())
                    .cast::<ParameterizedTestSuiteInfoFunctionBodyDecoderTestAtomicRMWInvalid>(),
                ParameterizedTestSuiteInfoFunctionBodyDecoderTestAtomicRMWInvalid::new(
                    Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0),
                    Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0),
                ),
            );
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_function_body_decoder_test_on_both_memory_types(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>> {
        let mut typed_test_info: Ptr<
            ParameterizedTestSuiteInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>,
        > = Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id() != get_type_id_function_body_decoder_test_on_both_memory_types()
            {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(
                rt::operator_new(size_of::<
                    ParameterizedTestSuiteInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>,
                >())
                .cast::<ParameterizedTestSuiteInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>>(),
                ParameterizedTestSuiteInfo::<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>::new(
                    Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0),
                    Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0),
                ),
            );
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_function_body_decoder_test_table64(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfo<FunctionBodyDecoderTestTable64, AddressType>> {
        let mut typed_test_info: Ptr<ParameterizedTestSuiteInfo<FunctionBodyDecoderTestTable64, AddressType>> =
            Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id() != get_type_id_function_body_decoder_test_table64() {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<FunctionBodyDecoderTestTable64, AddressType>,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(
                rt::operator_new(size_of::<ParameterizedTestSuiteInfo<FunctionBodyDecoderTestTable64, AddressType>>())
                    .cast::<ParameterizedTestSuiteInfo<FunctionBodyDecoderTestTable64, AddressType>>(),
                ParameterizedTestSuiteInfo::<FunctionBodyDecoderTestTable64, AddressType>::new(
                    Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0),
                    Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0),
                ),
            );
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_parameterized_memory_protection_test_with_signal_handling(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfo<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool>> {
        let mut typed_test_info: Ptr<
            ParameterizedTestSuiteInfo<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool>,
        > = Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id()
                != get_type_id_parameterized_memory_protection_test_with_signal_handling()
            {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool>,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(
                rt::operator_new(size_of::<
                    ParameterizedTestSuiteInfo<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool>,
                >())
                .cast::<ParameterizedTestSuiteInfo<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool>>(
                ),
                ParameterizedTestSuiteInfo::<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool>::new(
                    Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0),
                    Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0),
                ),
            );
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_trap_handler_test(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfo<TrapHandlerTest, TrapHandlerStyle>> {
        let mut typed_test_info: Ptr<ParameterizedTestSuiteInfo<TrapHandlerTest, TrapHandlerStyle>> = Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id() != get_type_id_trap_handler_test() {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<TrapHandlerTest, TrapHandlerStyle>,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(
                rt::operator_new(size_of::<ParameterizedTestSuiteInfo<TrapHandlerTest, TrapHandlerStyle>>())
                    .cast::<ParameterizedTestSuiteInfo<TrapHandlerTest, TrapHandlerStyle>>(),
                ParameterizedTestSuiteInfo::<TrapHandlerTest, TrapHandlerStyle>::new(
                    Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0),
                    Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0),
                ),
            );
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }

    #[inline]
    pub unsafe fn get_test_suite_pattern_holder_wasm_use_counter_test(
        &self,
        test_suite_name: Ptr<string>,
        code_location: Ptr<CodeLocation>,
    ) -> Ptr<ParameterizedTestSuiteInfo<WasmUseCounterTest, CompileType>> {
        let mut typed_test_info: Ptr<ParameterizedTestSuiteInfo<WasmUseCounterTest, CompileType>> = Ptr::null();
        let item_it = self.suite_name_to_info_index.find_mut(test_suite_name);
        if !unordered_map::eq(item_it, self.suite_name_to_info_index.end_mut()) {
            let test_suite_info = *self.test_suite_infos.index_mut(item_it.second);
            if test_suite_info.get_test_suite_type_id() != get_type_id_wasm_use_counter_test() {
                // Complain about incorrect usage of Google Test facilities
                // and terminate the program since we cannot guaranty correct
                // test suite setup and tear-down in this case.
                report_invalid_test_suite_type(test_suite_name.c_str(), code_location);
                abort();
            } else {
                // At this point we are sure that the object we found is of the same
                // type we are looking for, so we downcast it to that type
                // without further checks.
                typed_test_info = checked_downcast_to_actual_type::<
                    ParameterizedTestSuiteInfo<WasmUseCounterTest, CompileType>,
                    _,
                >(test_suite_info);
            }
        }
        if typed_test_info.is_null() {
            typed_test_info = rt::new_at(
                rt::operator_new(size_of::<ParameterizedTestSuiteInfo<WasmUseCounterTest, CompileType>>())
                    .cast::<ParameterizedTestSuiteInfo<WasmUseCounterTest, CompileType>>(),
                ParameterizedTestSuiteInfo::<WasmUseCounterTest, CompileType>::new(
                    Ptr::to(&mut rt::scoped(string::new_copy(test_suite_name)).0),
                    Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0),
                ),
            );
            self.suite_name_to_info_index
                .emplace_string_basic_string(test_suite_name, Ptr::to(&mut self.test_suite_infos.size()));
            self.test_suite_infos.push_back_move(typed_test_info.cast());
        }
        typed_test_info
    }
}

impl ValueArray<FlatTuple4<FlagAndName>> {
    #[inline]
    pub unsafe fn new(mut v: FlagAndName, mut v_2: FlagAndName, mut v_3: FlagAndName, mut v_4: FlagAndName) -> Self {
        Self { v: FlatTuple4::new(FlatTupleConstructTag { _empty: 0 }, v.p(), v_2.p(), v_3.p(), v_4.p()) }
    }
}

impl ValueArray<FlatTuple4<MicrotaskQueueTestConfig>> {
    #[inline]
    pub unsafe fn new(
        v: MicrotaskQueueTestConfig,
        v_2: MicrotaskQueueTestConfig,
        v_3: MicrotaskQueueTestConfig,
        v_4: MicrotaskQueueTestConfig,
    ) -> Self {
        Self { v: FlatTuple4::new(FlatTupleConstructTag { _empty: 0 }, v, v_2, v_3, v_4) }
    }
}

impl ValueArray<FlatTupleIndependentValueType> {
    #[inline]
    pub unsafe fn new(
        v: IndependentValueType,
        v_2: IndependentValueType,
        v_3: IndependentValueType,
        v_4: IndependentValueType,
        v_5: IndependentValueType,
        v_6: IndependentHeapType,
        v_7: IndependentHeapType,
        v_8: IndependentHeapType,
        v_9: IndependentHeapType,
        v_10: IndependentHeapType,
        v_11: IndependentHeapType,
        v_12: IndependentHeapType,
    ) -> Self {
        Self {
            v: FlatTupleIndependentValueType::new(
                FlatTupleConstructTag { _empty: 0 },
                v,
                v_2,
                v_3,
                v_4,
                v_5,
                v_6,
                v_7,
                v_8,
                v_9,
                v_10,
                v_11,
                v_12,
            ),
        }
    }

    #[inline]
    pub unsafe fn to_param_generator(&self, ret: Ptr<ParamGenerator<ValueType>>) {
        // NOLINT
        rt::object!(vector<ValueType, allocator<ValueType>>, t = self.make_vector(rt::zeroed!(integer_sequence_12)));
        values_in_vector(ret, t);
    }

    #[inline]
    pub unsafe fn make_vector(&self, ret: Ptr<vector<ValueType, allocator<ValueType>>>, p1: integer_sequence_12) {
        *ret.m() = vector::from_initializer_list(initializer_list::of(&[
            self.v.get_0().to_value_type(),
            self.v.get_1().to_value_type(),
            self.v.get_2().to_value_type(),
            self.v.get_3().to_value_type(),
            self.v.get_4().to_value_type(),
            self.v.get_5().to_value_type(),
            self.v.get_6().to_value_type(),
            self.v.get_7().to_value_type(),
            self.v.get_8().to_value_type(),
            self.v.get_9().to_value_type(),
            self.v.get_10().to_value_type(),
            self.v.get_11().to_value_type(),
        ]));
    }
}

impl ValueArray<FlatTuple<bool>> {
    #[inline]
    pub unsafe fn make_vector_bool(&self, ret: Ptr<VectorBool>, p1: integer_sequence_2<usize>) {
        ret.construct_from_bool(initializer_list::of(&[*self.v.get(), *self.v.get_1()]));
    }

    #[inline]
    pub unsafe fn make_vector_shared_flag(
        &self,
        ret: Ptr<vector<SharedFlag, allocator<SharedFlag>>>,
        p1: integer_sequence_2<usize>,
    ) {
        *ret.m() = vector::from_initializer_list(initializer_list::of(&[
            SharedFlag::from_copy(*self.v.get()),
            SharedFlag::from_copy(*self.v.get_1()),
        ]));
    }
}

impl ValueArray<FlatTuple9<i32, i32>> {
    #[inline]
    pub unsafe fn make_vector(&self, ret: Ptr<vector<i32, allocator<i32>>>, p1: integer_sequence_9<usize>) {
        *ret.m() = vector::from_initializer_list(initializer_list::of(&[
            *self.v.get(),
            *self.v.get_1(),
            *self.v.get_2(),
            *self.v.get_3(),
            *self.v.get_4(),
            *self.v.get_5(),
            *self.v.get_6(),
            *self.v.get_7(),
            *self.v.get_8(),
        ]));
    }
}

impl ValueArray<FlatTuple11<MachineType, MachineType>> {
    #[inline]
    pub unsafe fn make_vector(&self, ret: Ptr<vector<MachineType, allocator<MachineType>>>, p1: integer_sequence_11) {
        *ret.m() = vector::from_initializer_list(initializer_list::of(&[
            *self.v.get(),
            *self.v.get_1(),
            *self.v.get_2(),
            *self.v.get_3(),
            *self.v.get_4(),
            *self.v.get_5(),
            *self.v.get_6(),
            *self.v.get_7(),
            *self.v.get_8(),
            *self.v.get_9(),
            *self.v.get_10(),
        ]));
    }
}

impl ValueArray<FlatTuple11<IndependentValueType, IndependentHeapType>> {
    #[inline]
    pub unsafe fn make_vector(&self, ret: Ptr<vector<ValueType, allocator<ValueType>>>, p1: integer_sequence_11) {
        *ret.m() = vector::from_initializer_list(initializer_list::of(&[
            self.v.get().to_value_type(),
            self.v.get_1().to_value_type(),
            self.v.get_2().to_value_type(),
            self.v.get_3().to_value_type(),
            self.v.get_4().to_value_type(),
            self.v.get_5().to_value_type(),
            self.v.get_6().to_value_type(),
            self.v.get_7().to_value_type(),
            self.v.get_8().to_value_type(),
            self.v.get_9().to_value_type(),
            self.v.get_10().to_value_type(),
        ]));
    }
}

impl ValueArray<FlatTuple9<IndependentValueType, IndependentHeapType>> {
    #[inline]
    pub unsafe fn make_vector(&self, ret: Ptr<vector<ValueType, allocator<ValueType>>>, p1: integer_sequence_9<usize>) {
        *ret.m() = vector::from_initializer_list(initializer_list::of(&[
            self.v.get().to_value_type(),
            self.v.get_1().to_value_type(),
            self.v.get_2().to_value_type(),
            self.v.get_3().to_value_type(),
            self.v.get_4().to_value_type(),
            self.v.get_5().to_value_type(),
            self.v.get_6().to_value_type(),
            self.v.get_7().to_value_type(),
            self.v.get_8().to_value_type(),
        ]));
    }
}

impl CartesianProductGeneratorIteratorImplBoolBool {
    #[inline]
    pub unsafe fn construct(
        &self,
        base: Ptr<ParamGeneratorInterface<TupleBoolBool>>,
        generators: Ptr<TupleParamGeneratorParamGenerator<ParamGenerator<bool>, ParamGenerator<bool>>>,
        is_end: bool,
    ) {
        *self.p().cast::<ParamIteratorInterface<TupleBoolBool>>().m() = ParamIteratorInterface::<TupleBoolBool>::new();
        self.m().vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_BOOL_BOOL_VTABLE));
        self.m().base = base;
        self.m().begin = {
            rt::object!(
                ParamIterator<bool>,
                t = get_copy_param_generator_0(generators)
                    .begin::<ValuesInIteratorRangeGenerator<bool, VectorBool>, ()>()
            );
            rt::object!(
                ParamIterator<bool>,
                t_2 = get_copy_param_generator_1(generators)
                    .begin::<ValuesInIteratorRangeGenerator<bool, VectorBool>, ()>()
            );
            TupleParamIterator::new(t, t_2)
        };
        self.m().end = {
            rt::object!(
                ParamIterator<bool>,
                t = get_copy_param_generator_0(generators)
                    .end::<ValuesInIteratorRangeGenerator<bool, VectorBool>, ()>()
            );
            rt::object!(
                ParamIterator<bool>,
                t_2 = get_copy_param_generator_1(generators)
                    .end::<ValuesInIteratorRangeGenerator<bool, VectorBool>, ()>()
            );
            TupleParamIterator::new(t, t_2)
        };
        self.m().current = TupleParamIterator::<ParamIterator<bool>, ParamIterator<bool>>::new_copy(if is_end {
            self.end.p()
        } else {
            self.begin.p()
        });
        self.m().current_value = <shared_ptr<TupleBoolBool>>::new();
        self.compute_current_value::<__bit_iterator<VectorBool, true>, ValuesInIteratorRangeGeneratorIterator<bool, __bit_iterator<VectorBool, true>>>();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_BOOL_BOOL_VTABLE));
        self.current_value.destroy();
        self.current.destroy();
        self.end.destroy();
        self.begin.destroy();
        ParamIteratorInterface::<TupleBoolBool>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<TupleBoolBool>::new_copy(other.cast()),
            base: other.base,
            begin: TupleParamIterator::new_copy(other.begin.p()),
            end: TupleParamIterator::new_copy(other.end.p()),
            current: TupleParamIterator::new_copy(other.current.p()),
            current_value: shared_ptr::new_copy(other.current_value),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_BOOL_BOOL_VTABLE));
        this
    }
}

impl CartesianProductGeneratorIteratorImplTestCaseData {
    #[inline]
    pub unsafe fn construct(
        &self,
        base: Ptr<ParamGeneratorInterface<TupleI32TestCaseData>>,
        generators: Ptr<TupleParamGeneratorParamGenerator<ParamGenerator<i32>, ParamGenerator<TestCaseData>>>,
        is_end: bool,
    ) {
        *self.p().cast::<ParamIteratorInterface<TupleI32TestCaseData>>().m() =
            ParamIteratorInterface::<TupleI32TestCaseData>::new();
        self.m().vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_TEST_CASE_DATA_VTABLE));
        self.m().base = base;
        self.m().begin = {
            rt::object!(ParamIterator<i32>, t = get_copy_param_generator_0(generators).begin_i32());
            rt::object!(
                ParamIterator<TestCaseData>,
                t_2 =
                    get_copy_param_generator_1(generators).begin::<ValuesInIteratorRangeGenerator<TestCaseData>, ()>()
            );
            TupleParamIterator::new(t, t_2)
        };
        self.m().end = {
            rt::object!(ParamIterator<i32>, t = get_copy_param_generator_0(generators).end_i32());
            rt::object!(
                ParamIterator<TestCaseData>,
                t_2 = get_copy_param_generator_1(generators).end::<ValuesInIteratorRangeGenerator<TestCaseData>, ()>()
            );
            TupleParamIterator::new(t, t_2)
        };
        self.m().current = TupleParamIterator::<ParamIterator<i32>, ParamIterator<TestCaseData>>::new_copy(if is_end {
            self.end.p()
        } else {
            self.begin.p()
        });
        self.m().current_value = <shared_ptr<TupleI32TestCaseData>>::new();
        self.compute_current_value_i32();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_TEST_CASE_DATA_VTABLE));
        self.current_value.destroy();
        self.current.destroy();
        self.end.destroy();
        self.begin.destroy();
        ParamIteratorInterface::<TupleI32TestCaseData>::destroy(self);
    }

    #[inline]
    pub unsafe fn advance_if_end_0(&self) {
        if (*get_mut_param_iterator_0(self.current.p())).ne(get_mut_param_iterator_0(self.end.p())) {
            return;
        }
        let last = true;
        if last {
            // We are done. Nothing else to propagate.
            return;
        }
        get_mut_param_iterator_0(self.current.p()).assign_i32(get_mut_param_iterator_0(self.begin.p()));
        get_mut_param_iterator_0(self.current.p()).inc_i32();
        self.advance_if_end_0();
    }

    #[inline]
    pub unsafe fn advance_if_end_1(&self) {
        if (*get_mut_param_iterator_1(self.current.p())).ne(get_mut_param_iterator_1(self.end.p())) {
            return;
        }
        let last = false;
        if last {
            // We are done. Nothing else to propagate.
            return;
        }
        get_mut_param_iterator_1(self.current.p())
            .assign::<ValuesInIteratorRangeGeneratorIterator<TestCaseData>>(get_mut_param_iterator_1(self.begin.p()));
        get_mut_param_iterator_0(self.current.p()).inc_i32();
        self.advance_if_end_0();
    }

    #[inline]
    pub unsafe fn compute_current_value_i32(&self) {
        if !self.at_end() {
            self.current_value.assign_move(Ptr::to(
                &mut rt::scoped({
                    let p = (*get_mut_param_iterator_0(self.current.p())).deref_i32();
                    let a = (*get_mut_param_iterator_1(self.current.p()))
                        .deref::<ValuesInIteratorRangeGeneratorIterator<TestCaseData>>();
                    make_shared_with_2_args::<TupleI32TestCaseData, _, _, _, _>(*p, a)
                })
                .0,
            ));
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<TupleI32TestCaseData>::new_copy(other.cast()),
            base: other.base,
            begin: TupleParamIterator::new_copy(other.begin.p()),
            end: TupleParamIterator::new_copy(other.end.p()),
            current: TupleParamIterator::new_copy(other.current.p()),
            current_value: shared_ptr::new_copy(other.current_value),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_TEST_CASE_DATA_VTABLE));
        this
    }
}

impl CartesianProductGeneratorIteratorImplMachineRepresentation {
    #[inline]
    pub unsafe fn construct(
        &self,
        base: Ptr<ParamGeneratorInterface<TupleMachineRepresentationMachineRepresentation>>,
        generators: Ptr<
            TupleParamGeneratorParamGenerator<
                ParamGenerator<MachineRepresentation>,
                ParamGenerator<TupleMachineRepresentationWriteBarrierKind>,
            >,
        >,
        is_end: bool,
    ) {
        *self.p().cast::<ParamIteratorInterface<TupleMachineRepresentationMachineRepresentation>>().m() =
            ParamIteratorInterface::<TupleMachineRepresentationMachineRepresentation>::new();
        self.m().vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_MACHINE_REPRESENTATION_VTABLE));
        self.m().base = base;
        self.m().begin = {
            rt::object!(
                ParamIterator<MachineRepresentation>,
                t = get_copy_param_generator_0(generators)
                    .begin::<ValuesInIteratorRangeGenerator<MachineRepresentation>, ()>()
            );
            rt::object!(ParamIterator<TupleMachineRepresentationWriteBarrierKind>, t_2 = get_copy_param_generator_1(generators).begin::<CartesianProductGeneratorWriteBarrierKind, TupleParamIterator<ParamIterator<MachineRepresentation>, ParamIterator<WriteBarrierKind>>>());
            TupleParamIterator::new(t, t_2)
        };
        self.m().end = {
            rt::object!(
                ParamIterator<MachineRepresentation>,
                t = get_copy_param_generator_0(generators)
                    .end::<ValuesInIteratorRangeGenerator<MachineRepresentation>, ()>()
            );
            rt::object!(ParamIterator<TupleMachineRepresentationWriteBarrierKind>, t_2 = get_copy_param_generator_1(generators).end::<CartesianProductGeneratorWriteBarrierKind, TupleParamIterator<ParamIterator<MachineRepresentation>, ParamIterator<WriteBarrierKind>>>());
            TupleParamIterator::new(t, t_2)
        };
        self.m().current = TupleParamIterator::<
            ParamIterator<MachineRepresentation>,
            ParamIterator<TupleMachineRepresentationWriteBarrierKind>,
        >::new_copy(if is_end { self.end.p() } else { self.begin.p() });
        self.m().current_value = <shared_ptr<TupleMachineRepresentationMachineRepresentation>>::new();
        self.compute_current_value::<__wrap_iter<Ptr<MachineRepresentation>>, CartesianProductGeneratorIteratorImplWriteBarrierKind>();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_MACHINE_REPRESENTATION_VTABLE));
        self.current_value.destroy();
        self.current.destroy();
        self.end.destroy();
        self.begin.destroy();
        ParamIteratorInterface::<TupleMachineRepresentationMachineRepresentation>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<TupleMachineRepresentationMachineRepresentation>::new_copy(other.cast()),
            base: other.base,
            begin: TupleParamIterator::new_copy(other.begin.p()),
            end: TupleParamIterator::new_copy(other.end.p()),
            current: TupleParamIterator::new_copy(other.current.p()),
            current_value: shared_ptr::new_copy(other.current_value),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_MACHINE_REPRESENTATION_VTABLE));
        this
    }
}

impl CartesianProductGeneratorIteratorImplMachineType {
    #[inline]
    pub unsafe fn construct(
        &self,
        base: Ptr<ParamGeneratorInterface<TupleMachineRepresentationMachineType>>,
        generators: Ptr<
            TupleParamGeneratorParamGenerator<ParamGenerator<MachineRepresentation>, ParamGenerator<MachineType>>,
        >,
        is_end: bool,
    ) {
        *self.p().cast::<ParamIteratorInterface<TupleMachineRepresentationMachineType>>().m() =
            ParamIteratorInterface::<TupleMachineRepresentationMachineType>::new();
        self.m().vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_MACHINE_TYPE_VTABLE));
        self.m().base = base;
        self.m().begin = {
            rt::object!(
                ParamIterator<MachineRepresentation>,
                t = get_copy_param_generator_0(generators)
                    .begin::<ValuesInIteratorRangeGenerator<MachineRepresentation>, ()>()
            );
            rt::object!(
                ParamIterator<MachineType>,
                t_2 = get_copy_param_generator_1(generators).begin::<ValuesInIteratorRangeGenerator<MachineType>, ()>()
            );
            TupleParamIterator::new(t, t_2)
        };
        self.m().end = {
            rt::object!(
                ParamIterator<MachineRepresentation>,
                t = get_copy_param_generator_0(generators)
                    .end::<ValuesInIteratorRangeGenerator<MachineRepresentation>, ()>()
            );
            rt::object!(
                ParamIterator<MachineType>,
                t_2 = get_copy_param_generator_1(generators).end::<ValuesInIteratorRangeGenerator<MachineType>, ()>()
            );
            TupleParamIterator::new(t, t_2)
        };
        self.m().current =
            TupleParamIterator::<ParamIterator<MachineRepresentation>, ParamIterator<MachineType>>::new_copy(
                if is_end { self.end.p() } else { self.begin.p() },
            );
        self.m().current_value = <shared_ptr<TupleMachineRepresentationMachineType>>::new();
        self.compute_current_value::<__wrap_iter<Ptr<MachineRepresentation>>, ValuesInIteratorRangeGeneratorIterator<MachineType>>();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_MACHINE_TYPE_VTABLE));
        self.current_value.destroy();
        self.current.destroy();
        self.end.destroy();
        self.begin.destroy();
        ParamIteratorInterface::<TupleMachineRepresentationMachineType>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<TupleMachineRepresentationMachineType>::new_copy(other.cast()),
            base: other.base,
            begin: TupleParamIterator::new_copy(other.begin.p()),
            end: TupleParamIterator::new_copy(other.end.p()),
            current: TupleParamIterator::new_copy(other.current.p()),
            current_value: shared_ptr::new_copy(other.current_value),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_MACHINE_TYPE_VTABLE));
        this
    }
}

impl CartesianProductGeneratorIteratorImplWriteBarrierKind {
    #[inline]
    pub unsafe fn construct(
        &self,
        base: Ptr<ParamGeneratorInterface<TupleMachineRepresentationWriteBarrierKind>>,
        generators: Ptr<
            TupleParamGeneratorParamGenerator<ParamGenerator<MachineRepresentation>, ParamGenerator<WriteBarrierKind>>,
        >,
        is_end: bool,
    ) {
        *self.p().cast::<ParamIteratorInterface<TupleMachineRepresentationWriteBarrierKind>>().m() =
            ParamIteratorInterface::<TupleMachineRepresentationWriteBarrierKind>::new();
        self.m().vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_WRITE_BARRIER_KIND_VTABLE));
        self.m().base = base;
        self.m().begin = {
            rt::object!(
                ParamIterator<MachineRepresentation>,
                t = get_copy_param_generator_0(generators)
                    .begin::<ValuesInIteratorRangeGenerator<MachineRepresentation>, ()>()
            );
            rt::object!(
                ParamIterator<WriteBarrierKind>,
                t_2 = get_copy_param_generator_1(generators)
                    .begin::<ValuesInIteratorRangeGenerator<WriteBarrierKind>, ()>()
            );
            TupleParamIterator::new(t, t_2)
        };
        self.m().end = {
            rt::object!(
                ParamIterator<MachineRepresentation>,
                t = get_copy_param_generator_0(generators)
                    .end::<ValuesInIteratorRangeGenerator<MachineRepresentation>, ()>()
            );
            rt::object!(
                ParamIterator<WriteBarrierKind>,
                t_2 = get_copy_param_generator_1(generators)
                    .end::<ValuesInIteratorRangeGenerator<WriteBarrierKind>, ()>()
            );
            TupleParamIterator::new(t, t_2)
        };
        self.m().current =
            TupleParamIterator::<ParamIterator<MachineRepresentation>, ParamIterator<WriteBarrierKind>>::new_copy(
                if is_end { self.end.p() } else { self.begin.p() },
            );
        self.m().current_value = <shared_ptr<TupleMachineRepresentationWriteBarrierKind>>::new();
        self.compute_current_value::<__wrap_iter<Ptr<MachineRepresentation>>, ValuesInIteratorRangeGeneratorIterator<WriteBarrierKind>>();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_WRITE_BARRIER_KIND_VTABLE));
        self.current_value.destroy();
        self.current.destroy();
        self.end.destroy();
        self.begin.destroy();
        ParamIteratorInterface::<TupleMachineRepresentationWriteBarrierKind>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<TupleMachineRepresentationWriteBarrierKind>::new_copy(other.cast()),
            base: other.base,
            begin: TupleParamIterator::new_copy(other.begin.p()),
            end: TupleParamIterator::new_copy(other.end.p()),
            current: TupleParamIterator::new_copy(other.current.p()),
            current_value: shared_ptr::new_copy(other.current_value),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_WRITE_BARRIER_KIND_VTABLE));
        this
    }
}

impl CartesianProductGeneratorIteratorImplI32 {
    #[inline]
    pub unsafe fn construct(
        &self,
        base: Ptr<ParamGeneratorInterface<TupleParameterType>>,
        generators: Ptr<TupleParamGeneratorParamGenerator<ParamGenerator<ParameterType>, ParamGenerator<i32>>>,
        is_end: bool,
    ) {
        *self.p().cast::<ParamIteratorInterface<TupleParameterType>>().m() =
            ParamIteratorInterface::<TupleParameterType>::new();
        self.m().vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_I32_VTABLE));
        self.m().base = base;
        self.m().begin = {
            rt::object!(
                ParamIterator<ParameterType>,
                t = get_copy_param_generator_0(generators).begin::<ValuesInIteratorRangeGenerator<ParameterType>, ()>()
            );
            rt::object!(ParamIterator<i32>, t_2 = get_copy_param_generator_1(generators).begin_i32());
            TupleParamIterator::new(t, t_2)
        };
        self.m().end = {
            rt::object!(
                ParamIterator<ParameterType>,
                t = get_copy_param_generator_0(generators).end::<ValuesInIteratorRangeGenerator<ParameterType>, ()>()
            );
            rt::object!(ParamIterator<i32>, t_2 = get_copy_param_generator_1(generators).end_i32());
            TupleParamIterator::new(t, t_2)
        };
        self.m().current =
            TupleParamIterator::<ParamIterator<ParameterType>, ParamIterator<i32>>::new_copy(if is_end {
                self.end.p()
            } else {
                self.begin.p()
            });
        self.m().current_value = <shared_ptr<TupleParameterType>>::new();
        self.compute_current_value_parameter_type();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_I32_VTABLE));
        self.current_value.destroy();
        self.current.destroy();
        self.end.destroy();
        self.begin.destroy();
        ParamIteratorInterface::<TupleParameterType>::destroy(self);
    }

    /// Advance should not be called on beyond-of-range iterators
    /// so no component iterators must be beyond end of range, either.
    #[inline]
    pub unsafe fn advance_usize(&self) {
        // Advance the last iterator.
        get_mut_param_iterator_1(self.current.p()).inc_i32();
        // if that reaches end, propagate that up.
        self.advance_if_end_1();
        self.compute_current_value_parameter_type();
    }

    #[inline]
    pub unsafe fn advance_if_end_1(&self) {
        if (*get_mut_param_iterator_1(self.current.p())).ne(get_mut_param_iterator_1(self.end.p())) {
            return;
        }
        let last = false;
        if last {
            // We are done. Nothing else to propagate.
            return;
        }
        get_mut_param_iterator_1(self.current.p()).assign_i32(get_mut_param_iterator_1(self.begin.p()));
        get_mut_param_iterator_0(self.current.p())
            .inc::<ValuesInIteratorRangeGeneratorIterator<ParameterType>, (), (), (), (), ()>();
        self.advance_if_end::<0, ParameterType, true, ValuesInIteratorRangeGeneratorIterator<ParameterType>, __wrap_iter<Ptr<ParameterType>>>();
    }

    #[inline]
    pub unsafe fn compute_current_value_parameter_type(&self) {
        if !self.at_end() {
            self.current_value.assign_move(Ptr::to(
                &mut rt::scoped({
                    let p = (*get_mut_param_iterator_0(self.current.p()))
                        .deref::<ValuesInIteratorRangeGeneratorIterator<ParameterType>>();
                    let p_2 = (*get_mut_param_iterator_1(self.current.p())).deref_i32();
                    make_shared_with_2_args::<TupleParameterType, _, _, _, _>(*p, *p_2)
                })
                .0,
            ));
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<TupleParameterType>::new_copy(other.cast()),
            base: other.base,
            begin: TupleParamIterator::new_copy(other.begin.p()),
            end: TupleParamIterator::new_copy(other.end.p()),
            current: TupleParamIterator::new_copy(other.current.p()),
            current_value: shared_ptr::new_copy(other.current_value),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_I32_VTABLE));
        this
    }
}

impl CartesianProductGeneratorIteratorImplBoolValueType {
    #[inline]
    pub unsafe fn construct(
        &self,
        base: Ptr<ParamGeneratorInterface<tuple<ValueType, bool, SharedFlag>>>,
        generators: Ptr<TupleValueTypeParamGenerator>,
        is_end: bool,
    ) {
        *self.p().cast::<ParamIteratorInterface<tuple<ValueType, bool, SharedFlag>>>().m() =
            ParamIteratorInterface::<tuple<ValueType, bool, SharedFlag>>::new();
        self.m().vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_BOOL_VALUE_TYPE_VTABLE));
        self.m().base = base;
        self.m().begin = {
            rt::object!(
                ParamIterator<ValueType>,
                t = get_copy_0_tuple(generators).begin::<ValuesInIteratorRangeGenerator<ValueType>, ()>()
            );
            rt::object!(
                ParamIterator<bool>,
                t_2 = get_copy_1_tuple(generators).begin::<ValuesInIteratorRangeGenerator<bool, VectorBool>, ()>()
            );
            rt::object!(
                ParamIterator<SharedFlag>,
                t_3 = get_copy_2_2(generators).begin::<ValuesInIteratorRangeGenerator<SharedFlag>, ()>()
            );
            TupleValueTypeParamIterator::with_3_values_0_move(t, t_2, t_3)
        };
        self.m().end = {
            rt::object!(
                ParamIterator<ValueType>,
                t = get_copy_0_tuple(generators).end::<ValuesInIteratorRangeGenerator<ValueType>, ()>()
            );
            rt::object!(
                ParamIterator<bool>,
                t_2 = get_copy_1_tuple(generators).end::<ValuesInIteratorRangeGenerator<bool, VectorBool>, ()>()
            );
            rt::object!(
                ParamIterator<SharedFlag>,
                t_3 = get_copy_2_2(generators).end::<ValuesInIteratorRangeGenerator<SharedFlag>, ()>()
            );
            TupleValueTypeParamIterator::with_3_values_0_move(t, t_2, t_3)
        };
        self.m().current = TupleValueTypeParamIterator::new_copy(if is_end { self.end.p() } else { self.begin.p() });
        self.m().current_value = <shared_ptr<tuple<ValueType, bool, SharedFlag>>>::new();
        self.compute_current_value();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_BOOL_VALUE_TYPE_VTABLE));
        self.current_value.destroy();
        self.current.destroy();
        self.end.destroy();
        self.begin.destroy();
        ParamIteratorInterface::<tuple<ValueType, bool, SharedFlag>>::destroy(self);
    }

    #[inline]
    pub unsafe fn advance(&self) {
        // Advance the last iterator.
        get_mut_2_2(self.current.p()).inc::<ValuesInIteratorRangeGeneratorIterator<SharedFlag>, (), (), (), (), ()>();
        // if that reaches end, propagate that up.
        self.advance_if_end::<2, SharedFlag, false, __wrap_iter<Ptr<SharedFlag>>, bool, 1, false, __bit_iterator<VectorBool, true>>();
        self.compute_current_value();
    }

    #[inline]
    pub unsafe fn equals(&self, other: Ptr<ParamIteratorInterface<tuple<ValueType, bool, SharedFlag>>>) -> bool {
        // Having the same base generator guarantees that the other
        // iterator is of the same type and we can downcast.
        if !is_true(self.base_generator() == other.cast::<Self>().base_generator()) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".p(),
                    883
                )
            );
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition BaseGenerator() == other.BaseGenerator() failed. ".p()),
                    c"The program attempted to compare iterators ".p(),
                ),
                c"from different generators.".p(),
            )
            .shl(Some(endl_plain));
        }
        let typed_other = checked_downcast_to_actual_type::<Self, _>(other);
        // We must report iterators equal if they both point beyond their
        // respective ranges. That can happen in a variety of fashions,
        // so we have to consult at_end().
        if self.at_end() && typed_other.at_end() {
            return true;
        }
        let mut same = true;
        same = same
            && (*get_copy_0_tuple(self.current.p()))
                .eq::<ValuesInIteratorRangeGeneratorIterator<ValueType>>(get_copy_0_tuple(typed_other.current.p()));
        let dummy: [bool; 3] = [
            same,
            {
                same = same
                    && (*get_copy_1_tuple(self.current.p())).eq::<ValuesInIteratorRangeGeneratorIterator<
                        bool,
                        __bit_iterator<VectorBool, true>,
                    >>(get_copy_1_tuple(
                        typed_other.current.p(),
                    ));
                same
            },
            {
                same = same
                    && (*get_copy_2_2(self.current.p())).eq::<ValuesInIteratorRangeGeneratorIterator<SharedFlag>>(
                        get_copy_2_2(typed_other.current.p()),
                    );
                same
            },
        ];
        same
    }

    #[inline]
    pub unsafe fn compute_current_value(&self) {
        if !self.at_end() {
            self.current_value.assign_move(Ptr::to(
                &mut rt::scoped({
                    let p = (*get_mut_0(self.current.p())).deref::<ValuesInIteratorRangeGeneratorIterator<ValueType>>();
                    let p_2 = (*get_mut_1(self.current.p()))
                        .deref::<ValuesInIteratorRangeGeneratorIterator<bool, __bit_iterator<VectorBool, true>>>();
                    let p_3 =
                        (*get_mut_2_2(self.current.p())).deref::<ValuesInIteratorRangeGeneratorIterator<SharedFlag>>();
                    make_shared_with_3_args::<tuple<ValueType, bool, SharedFlag>, _, _, _, _, _>(*p, *p_2, *p_3)
                })
                .0,
            ));
        }
    }

    #[inline]
    pub unsafe fn at_end(&self) -> bool {
        let mut at_end = false;
        at_end = at_end
            || (*get_copy_0_tuple(self.current.p()))
                .eq::<ValuesInIteratorRangeGeneratorIterator<ValueType>>(get_copy_0_tuple(self.end.p()));
        let dummy: [bool; 3] = [
            at_end,
            {
                at_end = at_end
                    || (*get_copy_1_tuple(self.current.p()))
                        .eq::<ValuesInIteratorRangeGeneratorIterator<bool, __bit_iterator<VectorBool, true>>>(
                            get_copy_1_tuple(self.end.p()),
                        );
                at_end
            },
            {
                at_end = at_end
                    || (*get_copy_2_2(self.current.p()))
                        .eq::<ValuesInIteratorRangeGeneratorIterator<SharedFlag>>(get_copy_2_2(self.end.p()));
                at_end
            },
        ];
        at_end
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<tuple<ValueType, bool, SharedFlag>>::new_copy(other.cast()),
            base: other.base,
            begin: TupleValueTypeParamIterator::new_copy(other.begin.p()),
            end: TupleValueTypeParamIterator::new_copy(other.end.p()),
            current: TupleValueTypeParamIterator::new_copy(other.current.p()),
            current_value: shared_ptr::new_copy(other.current_value),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_BOOL_VALUE_TYPE_VTABLE));
        this
    }
}

impl CartesianProductGeneratorIteratorImplSharedFlag {
    #[inline]
    pub unsafe fn construct(
        &self,
        base: Ptr<ParamGeneratorInterface<TupleValueTypeSharedFlagSharedFlagTag>>,
        generators: Ptr<TupleParamGeneratorParamGenerator<ParamGenerator<ValueType>, ParamGenerator<SharedFlag>>>,
        is_end: bool,
    ) {
        *self.p().cast::<ParamIteratorInterface<TupleValueTypeSharedFlagSharedFlagTag>>().m() =
            ParamIteratorInterface::<TupleValueTypeSharedFlagSharedFlagTag>::new();
        self.m().vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_SHARED_FLAG_VTABLE));
        self.m().base = base;
        self.m().begin = {
            rt::object!(
                ParamIterator<ValueType>,
                t = get_copy_param_generator_0(generators).begin::<ValuesInIteratorRangeGenerator<ValueType>, ()>()
            );
            rt::object!(
                ParamIterator<SharedFlag>,
                t_2 = get_copy_param_generator_1(generators).begin::<ValuesInIteratorRangeGenerator<SharedFlag>, ()>()
            );
            TupleParamIterator::new(t, t_2)
        };
        self.m().end = {
            rt::object!(
                ParamIterator<ValueType>,
                t = get_copy_param_generator_0(generators).end::<ValuesInIteratorRangeGenerator<ValueType>, ()>()
            );
            rt::object!(
                ParamIterator<SharedFlag>,
                t_2 = get_copy_param_generator_1(generators).end::<ValuesInIteratorRangeGenerator<SharedFlag>, ()>()
            );
            TupleParamIterator::new(t, t_2)
        };
        self.m().current =
            TupleParamIterator::<ParamIterator<ValueType>, ParamIterator<SharedFlag>>::new_copy(if is_end {
                self.end.p()
            } else {
                self.begin.p()
            });
        self.m().current_value = <shared_ptr<TupleValueTypeSharedFlagSharedFlagTag>>::new();
        self.compute_current_value::<__wrap_iter<Ptr<ValueType>>, ValuesInIteratorRangeGeneratorIterator<SharedFlag>>();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_SHARED_FLAG_VTABLE));
        self.current_value.destroy();
        self.current.destroy();
        self.end.destroy();
        self.begin.destroy();
        ParamIteratorInterface::<TupleValueTypeSharedFlagSharedFlagTag>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base_: ParamIteratorInterface::<TupleValueTypeSharedFlagSharedFlagTag>::new_copy(other.cast()),
            base: other.base,
            begin: TupleParamIterator::new_copy(other.begin.p()),
            end: TupleParamIterator::new_copy(other.end.p()),
            current: TupleParamIterator::new_copy(other.current.p()),
            current_value: shared_ptr::new_copy(other.current_value),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_SHARED_FLAG_VTABLE));
        this
    }
}

impl CartesianProductGeneratorBoolBool {
    #[inline]
    pub unsafe fn new(g: Ptr<TupleParamGeneratorParamGenerator<ParamGenerator<bool>, ParamGenerator<bool>>>) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<TupleBoolBool>::new(),
            generators: TupleParamGeneratorParamGenerator::new_copy(g),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_BOOL_BOOL_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_BOOL_BOOL_VTABLE));
        self.generators.destroy();
        ParamGeneratorInterface::<TupleBoolBool>::destroy(self);
    }
}

impl CartesianProductGeneratorTestCaseData {
    #[inline]
    pub unsafe fn new(
        g: Ptr<TupleParamGeneratorParamGenerator<ParamGenerator<i32>, ParamGenerator<TestCaseData>>>,
    ) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<TupleI32TestCaseData>::new(),
            generators: TupleParamGeneratorParamGenerator::new_copy(g),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_TEST_CASE_DATA_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_TEST_CASE_DATA_VTABLE));
        self.generators.destroy();
        ParamGeneratorInterface::<TupleI32TestCaseData>::destroy(self);
    }
}

impl CartesianProductGeneratorMachineRepresentation {
    #[inline]
    pub unsafe fn new(
        g: Ptr<
            TupleParamGeneratorParamGenerator<
                ParamGenerator<MachineRepresentation>,
                ParamGenerator<TupleMachineRepresentationWriteBarrierKind>,
            >,
        >,
    ) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<TupleMachineRepresentationMachineRepresentation>::new(),
            generators: TupleParamGeneratorParamGenerator::new_copy(g),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_MACHINE_REPRESENTATION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_MACHINE_REPRESENTATION_VTABLE));
        self.generators.destroy();
        ParamGeneratorInterface::<TupleMachineRepresentationMachineRepresentation>::destroy(self);
    }
}

impl CartesianProductGeneratorMachineType {
    #[inline]
    pub unsafe fn new(
        g: Ptr<TupleParamGeneratorParamGenerator<ParamGenerator<MachineRepresentation>, ParamGenerator<MachineType>>>,
    ) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<TupleMachineRepresentationMachineType>::new(),
            generators: TupleParamGeneratorParamGenerator::new_copy(g),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_MACHINE_TYPE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_MACHINE_TYPE_VTABLE));
        self.generators.destroy();
        ParamGeneratorInterface::<TupleMachineRepresentationMachineType>::destroy(self);
    }
}

impl CartesianProductGeneratorWriteBarrierKind {
    #[inline]
    pub unsafe fn new(
        g: Ptr<
            TupleParamGeneratorParamGenerator<ParamGenerator<MachineRepresentation>, ParamGenerator<WriteBarrierKind>>,
        >,
    ) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<TupleMachineRepresentationWriteBarrierKind>::new(),
            generators: TupleParamGeneratorParamGenerator::new_copy(g),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_WRITE_BARRIER_KIND_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_WRITE_BARRIER_KIND_VTABLE));
        self.generators.destroy();
        ParamGeneratorInterface::<TupleMachineRepresentationWriteBarrierKind>::destroy(self);
    }
}

impl CartesianProductGeneratorI32 {
    #[inline]
    pub unsafe fn new(
        g: Ptr<TupleParamGeneratorParamGenerator<ParamGenerator<ParameterType>, ParamGenerator<i32>>>,
    ) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<TupleParameterType>::new(),
            generators: TupleParamGeneratorParamGenerator::new_copy(g),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_I32_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_I32_VTABLE));
        self.generators.destroy();
        ParamGeneratorInterface::<TupleParameterType>::destroy(self);
    }
}

impl CartesianProductGeneratorBoolValueType {
    #[inline]
    pub unsafe fn new(g: Ptr<TupleValueTypeParamGenerator>) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<tuple<ValueType, bool, SharedFlag>>::new(),
            generators: TupleValueTypeParamGenerator::new_copy(g),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_BOOL_VALUE_TYPE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_BOOL_VALUE_TYPE_VTABLE));
        self.generators.destroy();
        ParamGeneratorInterface::<tuple<ValueType, bool, SharedFlag>>::destroy(self);
    }
}

impl CartesianProductGeneratorSharedFlag {
    #[inline]
    pub unsafe fn new(
        g: Ptr<TupleParamGeneratorParamGenerator<ParamGenerator<ValueType>, ParamGenerator<SharedFlag>>>,
    ) -> Self {
        let mut this = Self {
            base: ParamGeneratorInterface::<TupleValueTypeSharedFlagSharedFlagTag>::new(),
            generators: TupleParamGeneratorParamGenerator::new_copy(g),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_SHARED_FLAG_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CARTESIAN_PRODUCT_GENERATOR_SHARED_FLAG_VTABLE));
        self.generators.destroy();
        ParamGeneratorInterface::<TupleValueTypeSharedFlagSharedFlagTag>::destroy(self);
    }
}

pub static CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_BOOL_BOOL_VTABLE: rt::Const<(
    rt::VTable<IteratorImplVtableBoolBool>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IteratorImplVtableBoolBool {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<TupleBoolBool>
        },
        advance: |p0| unsafe {
            (*p0).advance::<(), (), ValuesInIteratorRangeGeneratorIterator<bool, __bit_iterator<VectorBool, true>>, _, _>()
        },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe {
            let p_ = (*p0).current();
            p_.raw() as *const TupleBoolBool
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_TEST_CASE_DATA_VTABLE: rt::Const<(
    rt::VTable<IteratorImplVtableTestCaseData>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IteratorImplVtableTestCaseData {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<TupleI32TestCaseData>
        },
        advance: |p0| unsafe {
            (*p0).advance::<(), (), ValuesInIteratorRangeGeneratorIterator<TestCaseData>, (), ()>()
        },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe {
            let p_ = (*p0).current();
            p_.raw() as *const TupleI32TestCaseData
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_MACHINE_REPRESENTATION_VTABLE: rt::Const<(
    rt::VTable<IteratorImplVtableMachineRepresentation>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IteratorImplVtableMachineRepresentation {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<TupleMachineRepresentationMachineRepresentation>
        },
        advance: |p0| unsafe {
            (*p0).advance::<TupleMachineRepresentationWriteBarrierKind, CartesianProductGeneratorIteratorImplWriteBarrierKind, CartesianProductGeneratorIteratorImplWriteBarrierKind, WriteBarrierKind, ValuesInIteratorRangeGeneratorIterator<WriteBarrierKind>>()
        },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe {
            let p_ = (*p0).current();
            p_.raw() as *const TupleMachineRepresentationMachineRepresentation
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_MACHINE_TYPE_VTABLE: rt::Const<(
    rt::VTable<IteratorImplVtableMachineType>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IteratorImplVtableMachineType {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<TupleMachineRepresentationMachineType>
        },
        advance: |p0| unsafe {
            (*p0).advance::<MachineType, ValuesInIteratorRangeGeneratorIterator<MachineType>, ValuesInIteratorRangeGeneratorIterator<MachineType>, (), ()>()
        },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe {
            let p_ = (*p0).current();
            p_.raw() as *const TupleMachineRepresentationMachineType
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_WRITE_BARRIER_KIND_VTABLE: rt::Const<(
    rt::VTable<IteratorImplVtableWriteBarrierKind>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IteratorImplVtableWriteBarrierKind {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<TupleMachineRepresentationWriteBarrierKind>
        },
        advance: |p0| unsafe {
            (*p0).advance::<WriteBarrierKind, ValuesInIteratorRangeGeneratorIterator<WriteBarrierKind>, ValuesInIteratorRangeGeneratorIterator<WriteBarrierKind>, (), ()>()
        },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe {
            let p_ = (*p0).current();
            p_.raw() as *const TupleMachineRepresentationWriteBarrierKind
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_I32_VTABLE: rt::Const<(rt::VTable<IteratorImplVtableI32>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IteratorImplVtableI32 {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            base_generator: |p0| unsafe {
                let p_ = (*p0).base_generator();
                p_.raw() as *const ParamGeneratorInterface<TupleParameterType>
            },
            advance: |p0| unsafe { (*p0).advance_usize() },
            clone: |p0| unsafe {
                let p_ = (*p0).clone();
                p_.raw()
            },
            current: |p0| unsafe {
                let p_ = (*p0).current();
                p_.raw() as *const TupleParameterType
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
        },
    },));

pub static CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_BOOL_VALUE_TYPE_VTABLE: rt::Const<(
    rt::VTable<IteratorImplVtableBoolValueType>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IteratorImplVtableBoolValueType {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<tuple<ValueType, bool, SharedFlag>>
        },
        advance: |p0| unsafe { (*p0).advance() },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe {
            let p_ = (*p0).current();
            p_.raw() as *const tuple<ValueType, bool, SharedFlag>
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static CARTESIAN_PRODUCT_GENERATOR_ITERATOR_IMPL_SHARED_FLAG_VTABLE: rt::Const<(
    rt::VTable<IteratorImplVtableSharedFlag>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IteratorImplVtableSharedFlag {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        base_generator: |p0| unsafe {
            let p_ = (*p0).base_generator();
            p_.raw() as *const ParamGeneratorInterface<TupleValueTypeSharedFlagSharedFlagTag>
        },
        advance: |p0| unsafe {
            (*p0).advance::<SharedFlag, (), ValuesInIteratorRangeGeneratorIterator<SharedFlag>, (), ()>()
        },
        clone: |p0| unsafe {
            let p_ = (*p0).clone();
            p_.raw()
        },
        current: |p0| unsafe {
            let p_ = (*p0).current();
            p_.raw() as *const TupleValueTypeSharedFlagSharedFlagTag
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
    },
},));

pub static CARTESIAN_PRODUCT_GENERATOR_BOOL_BOOL_VTABLE: rt::Const<(
    rt::VTable<CartesianProductGeneratorVtableBoolBool>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CartesianProductGeneratorVtableBoolBool {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin::<TupleParamIterator<ParamIterator<bool>, ParamIterator<bool>>>();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end::<TupleParamIterator<ParamIterator<bool>, ParamIterator<bool>>>();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static CARTESIAN_PRODUCT_GENERATOR_TEST_CASE_DATA_VTABLE: rt::Const<(
    rt::VTable<CartesianProductGeneratorVtableTestCaseData>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CartesianProductGeneratorVtableTestCaseData {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin::<TupleParamIterator<ParamIterator<i32>, ParamIterator<TestCaseData>>>();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end::<TupleParamIterator<ParamIterator<i32>, ParamIterator<TestCaseData>>>();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static CARTESIAN_PRODUCT_GENERATOR_MACHINE_REPRESENTATION_VTABLE: rt::Const<(
    rt::VTable<CartesianProductGeneratorVtableMachineRepresentation>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CartesianProductGeneratorVtableMachineRepresentation {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin::<TupleParamIterator<
                ParamIterator<MachineRepresentation>,
                ParamIterator<TupleMachineRepresentationWriteBarrierKind>,
            >>();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end::<TupleParamIterator<
                ParamIterator<MachineRepresentation>,
                ParamIterator<TupleMachineRepresentationWriteBarrierKind>,
            >>();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static CARTESIAN_PRODUCT_GENERATOR_MACHINE_TYPE_VTABLE: rt::Const<(
    rt::VTable<CartesianProductGeneratorVtableMachineType>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CartesianProductGeneratorVtableMachineType {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ =
                (*p0).begin::<TupleParamIterator<ParamIterator<MachineRepresentation>, ParamIterator<MachineType>>>();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ =
                (*p0).end::<TupleParamIterator<ParamIterator<MachineRepresentation>, ParamIterator<MachineType>>>();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static CARTESIAN_PRODUCT_GENERATOR_WRITE_BARRIER_KIND_VTABLE: rt::Const<(
    rt::VTable<CartesianProductGeneratorVtableWriteBarrierKind>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CartesianProductGeneratorVtableWriteBarrierKind {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0)
                .begin::<TupleParamIterator<ParamIterator<MachineRepresentation>, ParamIterator<WriteBarrierKind>>>();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0)
                .end::<TupleParamIterator<ParamIterator<MachineRepresentation>, ParamIterator<WriteBarrierKind>>>();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static CARTESIAN_PRODUCT_GENERATOR_I32_VTABLE: rt::Const<(rt::VTable<CartesianProductGeneratorVtableI32>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CartesianProductGeneratorVtableI32 {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            begin: |p0| unsafe {
                let p_ = (*p0).begin::<TupleParamIterator<ParamIterator<ParameterType>, ParamIterator<i32>>>();
                p_.raw()
            },
            end: |p0| unsafe {
                let p_ = (*p0).end::<TupleParamIterator<ParamIterator<ParameterType>, ParamIterator<i32>>>();
                p_.raw()
            },
            _of: PhantomData,
        },
    },));

pub static CARTESIAN_PRODUCT_GENERATOR_BOOL_VALUE_TYPE_VTABLE: rt::Const<(
    rt::VTable<CartesianProductGeneratorVtableBoolValueType>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CartesianProductGeneratorVtableBoolValueType {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin::<TupleValueTypeParamIterator>();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end::<TupleValueTypeParamIterator>();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static CARTESIAN_PRODUCT_GENERATOR_SHARED_FLAG_VTABLE: rt::Const<(
    rt::VTable<CartesianProductGeneratorVtableSharedFlag>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CartesianProductGeneratorVtableSharedFlag {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        begin: |p0| unsafe {
            let p_ = (*p0).begin::<TupleParamIterator<ParamIterator<ValueType>, ParamIterator<SharedFlag>>>();
            p_.raw()
        },
        end: |p0| unsafe {
            let p_ = (*p0).end::<TupleParamIterator<ParamIterator<ValueType>, ParamIterator<SharedFlag>>>();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

impl CartesianProductHolder<TupleMachineRepresentationParamGeneratorMachineRepresentation> {
    #[inline]
    pub unsafe fn destroy(&self) { self.generators.destroy(); }
}

impl CartesianProductHolder<TupleMachineRepresentationParamGeneratorWriteBarrierKind> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { generators: TupleMachineRepresentationParamGeneratorWriteBarrierKind::new_copy(other.generators.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.generators.destroy(); }
}

impl CartesianProductHolder<TupleI32ValueArray> {
    #[inline]
    pub unsafe fn destroy(&self) { self.generators.destroy(); }
}

impl rt::Destroy for CartesianProductHolderBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut CartesianProductHolderBool) { CartesianProductHolderBool::destroy(&*this) }
}

impl rt::Destroy for CartesianProductHolder<TupleMachineRepresentationParamGeneratorMachineRepresentation> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut CartesianProductHolder<TupleMachineRepresentationParamGeneratorMachineRepresentation>,
    ) {
        CartesianProductHolder::<TupleMachineRepresentationParamGeneratorMachineRepresentation>::destroy(&*this)
    }
}

impl rt::Destroy for CartesianProductHolderMachineRepresentation {
    #[inline(always)]
    unsafe fn destroy(this: *mut CartesianProductHolderMachineRepresentation) {
        CartesianProductHolderMachineRepresentation::destroy(&*this)
    }
}

impl rt::Destroy for CartesianProductHolder<TupleMachineRepresentationParamGeneratorWriteBarrierKind> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CartesianProductHolder<TupleMachineRepresentationParamGeneratorWriteBarrierKind>) {
        CartesianProductHolder::<TupleMachineRepresentationParamGeneratorWriteBarrierKind>::destroy(&*this)
    }
}

impl rt::Destroy for CartesianProductHolderParameterType {
    #[inline(always)]
    unsafe fn destroy(this: *mut CartesianProductHolderParameterType) {
        CartesianProductHolderParameterType::destroy(&*this)
    }
}

impl rt::Destroy for CartesianProductHolder<TupleI32ValueArray> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CartesianProductHolder<TupleI32ValueArray>) {
        CartesianProductHolder::<TupleI32ValueArray>::destroy(&*this)
    }
}

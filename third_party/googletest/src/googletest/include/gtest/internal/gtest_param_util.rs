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
use crate::include::v8_maybe::NewWithZone;
use crate::lib::bit_reference::__bit_iterator;
use crate::lib::filesystem::path;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::map::MapTypeParameterizedTestSuiteInfo;
use crate::lib::memory::{
    ConstructWithValueWasmWrapperHandle, NewWithCardinalityInterface, __allocation_guard, __shared_ptr_emplace,
    __shared_ptr_pointer, allocator, default_delete, make_shared_with_2_args, shared_ptr,
    shared_ptr_shared_ptr_default_delete, unique_ptr,
};
use crate::lib::ostream::{print_str, print_string};
use crate::lib::set::SetStringString;
use crate::lib::split_buffer::__split_buffer;
use crate::lib::string::{add_string_copy, string};
use crate::lib::tuple::{
    Destroy_4, NewWithFromTuple, TupleParamGeneratorParamGenerator, TupleParamIterator, __tuple_impl, tuple,
};
use crate::lib::unordered_map::UnorderedMapUsizeString;
use crate::lib::utility::{integer_sequence_2, integer_sequence_3, integer_sequence_4, integer_sequence_9};
use crate::lib::vector::{VectorConstructTransaction, vector};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::compiler::simplified_operator::ElementAccess;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::regexp::regexp_bytecode_generator::GetI8;
use crate::src::runtime::runtime::FunctionId;
use crate::src::wasm::value_type::{IndependentHeapType, IndependentValueType, ValueType};
use crate::src::wasm::wasm_module::AddressType;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::NewWithFirstAndFirst;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::Print;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::Test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    UniversalPrinter, UniversalTersePrinter, print_to_string, print_to_string_4,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, FlatTuple, FlatTuple11, FlatTuple3, FlatTuple4, FlatTuple9, FlatTupleConstructTag, SuiteApiResolver,
    TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    GTestLog, GTestLogSeverity, checked_downcast_to_actual_type, is_al_num,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    insert_synthetic_test_case, is_true, make_and_register_test_info,
};
use crate::third_party::libc__::src::src::string::to_string_usize;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    ToParamGenerator, TupleValueTypeParamGenerator, TupleValueTypeParamIterator, get_copy_param_iterator_0,
    get_copy_param_iterator_1, get_mut_param_iterator_0, get_mut_param_iterator_1,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::utils::random_number_generator_unittest::{
    RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest,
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
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::js_operator_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::backend::turboshaft_instruction_selector_unittest::{
    TurboshaftInstructionSelectorAddSub128Test, TurboshaftInstructionSelectorBranchIfOverflowTest,
    TurboshaftInstructionSelectorChangeInt32ToInt64Test, TurboshaftInstructionSelectorChangeUint32ToUint64Test,
    TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, TurboshaftInstructionSelectorMemoryAccessTest,
    TurboshaftInstructionSelectorPhiTestDoublenessTest, TurboshaftInstructionSelectorPhiTestReferencenessTest,
    TurboshaftInstructionSelectorPhiTestSingleInputTest, TurboshaftInstructionSelectorSIMDArchShuffleTest,
    TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest, TurboshaftInstructionSelectorSIMDSwizzleConstantTest,
    TurboshaftInstructionSelectorTestWithParam,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::common_operator_unittest::{
    CommonSharedOperatorTest, CommonSharedOperatorTestInstancesAreGloballySharedTest,
    CommonSharedOperatorTestNumberOfInputsAndOutputsTest, CommonSharedOperatorTestOpcodeIsCorrectTest,
    CommonSharedOperatorTestPropertiesTest, SharedOperator,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::js_operator_unittest::{
    JSSharedOperatorTest, JSSharedOperatorTestInstancesAreGloballySharedTest,
    JSSharedOperatorTestNumberOfInputsAndOutputsTest, JSSharedOperatorTestOpcodeIsCorrectTest,
    JSSharedOperatorTestPropertiesTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::machine_operator_unittest::{
    MachineLoadOperatorTest, MachineLoadOperatorTestInstancesAreGloballySharedTest,
    MachineLoadOperatorTestNumberOfInputsAndOutputsTest, MachineLoadOperatorTestOpcodeIsCorrectTest,
    MachineLoadOperatorTestParameterIsCorrectTest, MachineStoreOperatorTest,
    MachineStoreOperatorTestInstancesAreGloballySharedTest, MachineStoreOperatorTestNumberOfInputsAndOutputsTest,
    MachineStoreOperatorTestOpcodeIsCorrectTest, MachineStoreOperatorTestParameterIsCorrectTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::{
    ParameterType, SlotConstraintTestSlotConstraintTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::simplified_operator_unittest::{
    PureOperator, SimplifiedElementAccessOperatorTest, SimplifiedElementAccessOperatorTestLoadElementTest,
    SimplifiedElementAccessOperatorTestStoreElementTest, SimplifiedPureOperatorTest,
    SimplifiedPureOperatorTestInstancesAreGloballySharedTest, SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest,
    SimplifiedPureOperatorTestOpcodeIsCorrectTest, SimplifiedPureOperatorTestPropertiesTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{
    BoundedLoop, BoundedPartialLoop, LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest,
    LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest,
    LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest, LoopUnrollingAnalyzerSmallLoopTest,
    LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest,
};
#[cfg(feature = "unittests")]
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
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleBoolBool, TupleI32TestCaseData, TupleI32ValueArray, TupleMachineRepresentationMachineRepresentation,
    TupleMachineRepresentationMachineType, TupleMachineRepresentationParamGeneratorMachineRepresentation,
    TupleMachineRepresentationParamGeneratorWriteBarrierKind, TupleMachineRepresentationWriteBarrierKind,
    TupleParameterType, TupleValueTypeSharedFlagSharedFlagTag,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::utility::integer_sequence_11;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::FlatTupleIndependentValueType;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::VALUES_IN_ITERATOR_RANGE_GENERATOR_MACHINE_TYPE_VTABLE;
#[cfg(feature = "unittests")]
use crate::test_::unittests::execution::microtask_queue_unittest::{
    MicrotaskQueueTestBufferGrowthTest, MicrotaskQueueTestConfig, MicrotaskQueueTestDetachGlobalChainTest,
    MicrotaskQueueTestDetachGlobalEnqueueTest, MicrotaskQueueTestDetachGlobalHandlerContextTest,
    MicrotaskQueueTestDetachGlobalInactiveHandlerTest, MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest,
    MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest,
    MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest, MicrotaskQueueTestDetachGlobalRunTest,
    MicrotaskQueueTestEnqueueAndRunTest, MicrotaskQueueTestMicrotasksScopeTest,
    MicrotaskQueueTestPromiseHandlerContextTest, MicrotaskQueueTestSetMicrotasksPolicyTest,
    MicrotaskQueueTestVisitRootTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::flags::flag_definitions_unittest::{
    ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest,
    ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest, FlagAndName,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::bytecode_generator_unittest::{
    BytecodeGeneratorTestCompilationMatchesExpectationTest, BytecodeGeneratorTestExpectationNonEmptyTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::source_positions_unittest::{
    SourcePositionTestSourcePositionsEquivalentTest, TestCaseData,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::sandbox::bytecode_verifier_unittest::{
    BytecodeVerifierForbiddenRuntimeFunctionTest, BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::function_body_decoder_unittest::{
    FunctionBodyDecoderTestAtomicInvalid, FunctionBodyDecoderTestAtomicInvalidArrayTest,
    FunctionBodyDecoderTestAtomicInvalidPacked, FunctionBodyDecoderTestAtomicInvalidPackedArrayTest,
    FunctionBodyDecoderTestAtomicInvalidPackedStructTest, FunctionBodyDecoderTestAtomicInvalidStructTest,
    FunctionBodyDecoderTestAtomicRMWInvalid, FunctionBodyDecoderTestAtomicRMWInvalidArrayTest,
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
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::memory_protection_unittest::ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::trap_handler_native_unittest::{
    TrapHandlerStyle, TrapHandlerTest, TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest,
    TrapHandlerTestTestCrashInWasmWrongCrashTypeTest, TrapHandlerTestTestReleaseHandlerDataTest,
    TrapHandlerTestTestTrapHandlerRecoveryTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_usecounters::{
    CompileType, WasmUseCounterTest, WasmUseCounterTestMemory64AndRefTypesTest, WasmUseCounterTestMemory64Test,
    WasmUseCounterTestMemory64TwiceTest, WasmUseCounterTestRefTestTest, WasmUseCounterTestSimpleModuleTest,
    WasmUseCounterTestStructNewTest,
};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::values_in_vector;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::print_to_string_3;
use rt::{Place as _, Ptr, Text as _};

// Type and function utilities for implementing parameterized tests.

// IWYU pragma: private, include "gtest/gtest.h"
// IWYU pragma: friend gtest/.*
// IWYU pragma: friend gmock/.*

/// Input to a parameterized test name generator, describing a test parameter.
/// Consists of the parameter value and the integer parameter index.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestParamInfo<ParamType> {
    pub param: ParamType,
    pub index: usize,
}

impl<ParamType: Copy> TestParamInfo<ParamType> {
    #[inline]
    pub unsafe fn new(a_param: ParamType, an_index: usize) -> Self { Self { param: a_param, index: an_index } }

    #[inline]
    pub unsafe fn new_2(a_param: Ptr<ParamType>, an_index: usize) -> Self { Self { param: *a_param, index: an_index } }
}

/// Interface for iterating over elements provided by an implementation
/// of ParamGeneratorInterface<T>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParamIteratorInterface<T> {
    pub vptr: Ptr<rt::Table>,
    pub _of: PhantomData<T>,
}

impl<T: Copy> ParamIteratorInterface<T> {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ParamIteratorInterfaceVtable<T>>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParamIteratorInterfaceVtable<T> {
    pub destroy: unsafe fn(*mut ParamIteratorInterface<T>),
    pub delete: unsafe fn(*mut ParamIteratorInterface<T>),
    pub base_generator: unsafe fn(*const ParamIteratorInterface<T>) -> *const ParamGeneratorInterface<T>,
    pub advance: unsafe fn(*mut ParamIteratorInterface<T>),
    pub clone: unsafe fn(*const ParamIteratorInterface<T>) -> *mut ParamIteratorInterface<T>,
    pub current: unsafe fn(*const ParamIteratorInterface<T>) -> *const T,
    pub equals: unsafe fn(*const ParamIteratorInterface<T>, *const ParamIteratorInterface<T>) -> bool,
}

/// Class iterating over elements provided by an implementation of
/// ParamGeneratorInterface<T>. It wraps ParamIteratorInterface<T>
/// and implements the const forward iterator concept.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParamIterator<T> {
    pub impl_: unique_ptr<ParamIteratorInterface<T>, default_delete<ParamIteratorInterface<T>>>,
    pub _of: PhantomData<T>,
}

impl<T: Copy> ParamIterator<T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(&self) { self.impl_.destroy::<(), (), (), ()>(); }

    /// ParamIterator assumes ownership of the impl_ pointer.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_copy<U: Copy>(other: Ptr<Self>) -> Self
    where
        U: Clone_<T>,
    {
        Self {
            impl_: unique_ptr::with_ptr(<U as Clone_<T>>::clone(&(*other.impl_.arrow().cast::<U>()))),
            _of: PhantomData,
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign<U: Copy>(&self, other: Ptr<Self>) -> Ptr<Self>
    where
        U: Clone_<T>,
    {
        if self.p() != other {
            self.impl_.reset::<(), (), (), ()>(<U as Clone_<T>>::clone(&(*other.impl_.arrow().cast::<U>())));
        }
        self.p()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn deref<U: Copy>(&self) -> Ptr<T>
    where
        U: Current<T>,
    {
        self.impl_.arrow().cast::<U>().current()
    }

    /// Prefix version of operator++.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn inc<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(&self) -> Ptr<Self>
    where
        U: Advance<V, W, X, Y, Z>,
    {
        self.impl_.arrow().cast::<U>().advance();
        self.p()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn eq<U: Copy>(&self, other: Ptr<Self>) -> bool
    where
        U: Equals<T>,
    {
        self.impl_.get() == other.impl_.get() || self.impl_.arrow().cast::<U>().equals(other.impl_.deref())
    }

    #[inline]
    pub unsafe fn ne(&self, other: Ptr<Self>) -> bool
    where
        Self: Eq,
    {
        !<Self as Eq>::eq(self, other)
    }

    #[inline]
    pub unsafe fn new(impl_: Ptr<ParamIteratorInterface<T>>) -> Self {
        Self { impl_: unique_ptr::with_ptr(impl_), _of: PhantomData }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> rt::Destroy for ParamIterator<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParamIterator<T>) { ParamIterator::<T>::destroy(&*this) }
}

pub trait Clone_<T>: Sized {
    unsafe fn clone(&self) -> Ptr<ParamIteratorInterface<T>>;
}

#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<bool> as NewWithZone<Ptr<ParamIterator<bool>>, false, (), (), (), false>: new(other: Ptr<ParamIterator<bool>>) -> Self = Self::new_copy::<ValuesInIteratorRangeGeneratorIterator<bool, __bit_iterator<VectorBool, true>>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<TupleMachineRepresentationWriteBarrierKind> as NewWithZone<Ptr<ParamIterator<TupleMachineRepresentationWriteBarrierKind>>, false, (), (), (), false>: new(other: Ptr<ParamIterator<TupleMachineRepresentationWriteBarrierKind>>) -> Self = Self::new_copy::<CartesianProductGeneratorIteratorImplWriteBarrierKind>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<SharedFlag> as NewWithZone<Ptr<ParamIterator<SharedFlag>>, false, (), (), (), false>: new(other: Ptr<ParamIterator<SharedFlag>>) -> Self = Self::new_copy::<ValuesInIteratorRangeGeneratorIterator<SharedFlag>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<MachineRepresentation> as NewWithZone<Ptr<ParamIterator<MachineRepresentation>>, false, (), (), (), false>: new(other: Ptr<ParamIterator<MachineRepresentation>>) -> Self = Self::new_copy::<ValuesInIteratorRangeGeneratorIterator<MachineRepresentation>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<MachineType> as NewWithZone<Ptr<ParamIterator<MachineType>>, false, (), (), (), false>: new(other: Ptr<ParamIterator<MachineType>>) -> Self = Self::new_copy::<ValuesInIteratorRangeGeneratorIterator<MachineType>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<ParameterType> as NewWithZone<Ptr<ParamIterator<ParameterType>>, false, (), (), (), false>: new(other: Ptr<ParamIterator<ParameterType>>) -> Self = Self::new_copy::<ValuesInIteratorRangeGeneratorIterator<ParameterType>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<WriteBarrierKind> as NewWithZone<Ptr<ParamIterator<WriteBarrierKind>>, false, (), (), (), false>: new(other: Ptr<ParamIterator<WriteBarrierKind>>) -> Self = Self::new_copy::<ValuesInIteratorRangeGeneratorIterator<WriteBarrierKind>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<TestCaseData> as NewWithZone<Ptr<ParamIterator<TestCaseData>>, false, (), (), (), false>: new(other: Ptr<ParamIterator<TestCaseData>>) -> Self = Self::new_copy::<ValuesInIteratorRangeGeneratorIterator<TestCaseData>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<ValueType> as NewWithZone<Ptr<ParamIterator<ValueType>>, false, (), (), (), false>: new(other: Ptr<ParamIterator<ValueType>>) -> Self = Self::new_copy::<ValuesInIteratorRangeGeneratorIterator<ValueType>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<i32> as NewWithZone<Ptr<ParamIterator<i32>>, false, (), (), (), false>: new(other: Ptr<ParamIterator<i32>>) -> Self = Self::new_copy_i32);

pub trait Current<T>: Sized {
    unsafe fn current(&self) -> Ptr<T>;
}

pub trait Advance<T, U, V, W, X>: Sized {
    unsafe fn advance(&self);
}

pub trait Equals<T>: Sized {
    unsafe fn equals(&self, other: Ptr<ParamIteratorInterface<T>>) -> bool;
}

#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<bool> as Eq: eq(&self, other: Ptr<ParamIterator<bool>>) -> bool = Self::eq::<ValuesInIteratorRangeGeneratorIterator<bool, __bit_iterator<VectorBool, true>>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<path> as Eq: eq(&self, other: Ptr<ParamIterator<path>>) -> bool = Self::eq::<ValuesInIteratorRangeGeneratorIterator<path>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<TupleBoolBool> as Eq: eq(&self, other: Ptr<ParamIterator<TupleBoolBool>>) -> bool = Self::eq::<CartesianProductGeneratorIteratorImplBoolBool>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<TupleI32TestCaseData> as Eq: eq(&self, other: Ptr<ParamIterator<TupleI32TestCaseData>>) -> bool = Self::eq::<CartesianProductGeneratorIteratorImplTestCaseData>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<TupleMachineRepresentationMachineRepresentation> as Eq: eq(&self, other: Ptr<ParamIterator<TupleMachineRepresentationMachineRepresentation>>) -> bool = Self::eq::<CartesianProductGeneratorIteratorImplMachineRepresentation>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<TupleMachineRepresentationMachineType> as Eq: eq(&self, other: Ptr<ParamIterator<TupleMachineRepresentationMachineType>>) -> bool = Self::eq::<CartesianProductGeneratorIteratorImplMachineType>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<TupleMachineRepresentationWriteBarrierKind> as Eq: eq(&self, other: Ptr<ParamIterator<TupleMachineRepresentationWriteBarrierKind>>) -> bool = Self::eq::<CartesianProductGeneratorIteratorImplWriteBarrierKind>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<TupleParameterType> as Eq: eq(&self, other: Ptr<ParamIterator<TupleParameterType>>) -> bool = Self::eq::<CartesianProductGeneratorIteratorImplI32>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<tuple<ValueType, bool, SharedFlag>> as Eq: eq(&self, other: Ptr<ParamIterator<tuple<ValueType, bool, SharedFlag>>>) -> bool = Self::eq::<CartesianProductGeneratorIteratorImplBoolValueType>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<TupleValueTypeSharedFlagSharedFlagTag> as Eq: eq(&self, other: Ptr<ParamIterator<TupleValueTypeSharedFlagSharedFlagTag>>) -> bool = Self::eq::<CartesianProductGeneratorIteratorImplSharedFlag>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<SharedFlag> as Eq: eq(&self, other: Ptr<ParamIterator<SharedFlag>>) -> bool = Self::eq::<ValuesInIteratorRangeGeneratorIterator<SharedFlag>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<FlagAndName> as Eq: eq(&self, other: Ptr<ParamIterator<FlagAndName>>) -> bool = Self::eq::<ValuesInIteratorRangeGeneratorIterator<FlagAndName>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<MachineRepresentation> as Eq: eq(&self, other: Ptr<ParamIterator<MachineRepresentation>>) -> bool = Self::eq::<ValuesInIteratorRangeGeneratorIterator<MachineRepresentation>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<MachineType> as Eq: eq(&self, other: Ptr<ParamIterator<MachineType>>) -> bool = Self::eq::<ValuesInIteratorRangeGeneratorIterator<MachineType>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<MicrotaskQueueTestConfig> as Eq: eq(&self, other: Ptr<ParamIterator<MicrotaskQueueTestConfig>>) -> bool = Self::eq::<ValuesInIteratorRangeGeneratorIterator<MicrotaskQueueTestConfig>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<FunctionId> as Eq: eq(&self, other: Ptr<ParamIterator<FunctionId>>) -> bool = Self::eq::<ValuesInIteratorRangeGeneratorIterator<FunctionId>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<ParameterType> as Eq: eq(&self, other: Ptr<ParamIterator<ParameterType>>) -> bool = Self::eq::<ValuesInIteratorRangeGeneratorIterator<ParameterType>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<ElementAccess> as Eq: eq(&self, other: Ptr<ParamIterator<ElementAccess>>) -> bool = Self::eq::<ValuesInIteratorRangeGeneratorIterator<ElementAccess>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<WriteBarrierKind> as Eq: eq(&self, other: Ptr<ParamIterator<WriteBarrierKind>>) -> bool = Self::eq::<ValuesInIteratorRangeGeneratorIterator<WriteBarrierKind>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<SharedOperator> as Eq: eq(&self, other: Ptr<ParamIterator<SharedOperator>>) -> bool = Self::eq::<ValuesInIteratorRangeGeneratorIterator<SharedOperator>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<js_operator_unittest::SharedOperator> as Eq: eq(&self, other: Ptr<ParamIterator<js_operator_unittest::SharedOperator>>) -> bool = Self::eq::<ValuesInIteratorRangeGeneratorIterator<js_operator_unittest::SharedOperator>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<PureOperator> as Eq: eq(&self, other: Ptr<ParamIterator<PureOperator>>) -> bool = Self::eq::<ValuesInIteratorRangeGeneratorIterator<PureOperator>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<BinaryOperation> as Eq: eq(&self, other: Ptr<ParamIterator<BinaryOperation>>) -> bool = Self::eq::<ValuesInIteratorRangeGeneratorIterator<BinaryOperation>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<LoadWithToInt64Extension> as Eq: eq(&self, other: Ptr<ParamIterator<LoadWithToInt64Extension>>) -> bool = Self::eq::<ValuesInIteratorRangeGeneratorIterator<LoadWithToInt64Extension>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<MachInst2> as Eq: eq(&self, other: Ptr<ParamIterator<MachInst2>>) -> bool = Self::eq::<ValuesInIteratorRangeGeneratorIterator<MachInst2>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<MemoryAccess> as Eq: eq(&self, other: Ptr<ParamIterator<MemoryAccess>>) -> bool = Self::eq::<ValuesInIteratorRangeGeneratorIterator<MemoryAccess>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<AddOrSub128> as Eq: eq(&self, other: Ptr<ParamIterator<AddOrSub128>>) -> bool = Self::eq::<ValuesInIteratorRangeGeneratorIterator<AddOrSub128>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<ArchShuffle> as Eq: eq(&self, other: Ptr<ParamIterator<ArchShuffle>>) -> bool = Self::eq::<ValuesInIteratorRangeGeneratorIterator<ArchShuffle>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<BoundedLoop> as Eq: eq(&self, other: Ptr<ParamIterator<BoundedLoop>>) -> bool = Self::eq::<ValuesInIteratorRangeGeneratorIterator<BoundedLoop>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<BoundedPartialLoop> as Eq: eq(&self, other: Ptr<ParamIterator<BoundedPartialLoop>>) -> bool = Self::eq::<ValuesInIteratorRangeGeneratorIterator<BoundedPartialLoop>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<OverflowBinopOp> as Eq: eq(&self, other: Ptr<ParamIterator<OverflowBinopOp>>) -> bool = Self::eq::<ValuesInIteratorRangeGeneratorIterator<OverflowBinopOp>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<ShuffleWithZeroInput> as Eq: eq(&self, other: Ptr<ParamIterator<ShuffleWithZeroInput>>) -> bool = Self::eq::<ValuesInIteratorRangeGeneratorIterator<ShuffleWithZeroInput>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<SwizzleConstants> as Eq: eq(&self, other: Ptr<ParamIterator<SwizzleConstants>>) -> bool = Self::eq::<ValuesInIteratorRangeGeneratorIterator<SwizzleConstants>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<TestCaseData> as Eq: eq(&self, other: Ptr<ParamIterator<TestCaseData>>) -> bool = Self::eq::<ValuesInIteratorRangeGeneratorIterator<TestCaseData>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<AddressType> as Eq: eq(&self, other: Ptr<ParamIterator<AddressType>>) -> bool = Self::eq::<ValuesInIteratorRangeGeneratorIterator<AddressType>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<CompileType> as Eq: eq(&self, other: Ptr<ParamIterator<CompileType>>) -> bool = Self::eq::<ValuesInIteratorRangeGeneratorIterator<CompileType>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<TrapHandlerStyle> as Eq: eq(&self, other: Ptr<ParamIterator<TrapHandlerStyle>>) -> bool = Self::eq::<ValuesInIteratorRangeGeneratorIterator<TrapHandlerStyle>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<ValueType> as Eq: eq(&self, other: Ptr<ParamIterator<ValueType>>) -> bool = Self::eq::<ValuesInIteratorRangeGeneratorIterator<ValueType>>);
#[cfg(feature = "unittests")]
rt::forward!(ParamIterator<i32> as Eq: eq(&self, other: Ptr<ParamIterator<i32>>) -> bool = Self::eq_i32);

pub trait Eq: Sized {
    unsafe fn eq(&self, other: Ptr<Self>) -> bool;
}

/// ParamGeneratorInterface<T> is the binary interface to access generators
/// defined in other translation units.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParamGeneratorInterface<T> {
    pub vptr: Ptr<rt::Table>,
    pub _of: PhantomData<T>,
}

impl<T: Copy> ParamGeneratorInterface<T> {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ParamGeneratorInterfaceVtable<T>>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParamGeneratorInterfaceVtable<T> {
    pub destroy: unsafe fn(*mut ParamGeneratorInterface<T>),
    pub delete: unsafe fn(*mut ParamGeneratorInterface<T>),
    pub begin: unsafe fn(*const ParamGeneratorInterface<T>) -> *mut ParamIteratorInterface<T>,
    pub end: unsafe fn(*const ParamGeneratorInterface<T>) -> *mut ParamIteratorInterface<T>,
    pub _of: PhantomData<T>,
}

/// Wraps ParamGeneratorInterface<T> and provides general generator syntax
/// compatible with the STL Container concept.
/// This class implements copy initialization semantics and the contained
/// ParamGeneratorInterface<T> instance is shared among all copies
/// of the original object. This is possible because that instance is immutable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParamGenerator<T> {
    pub impl_: shared_ptr<ParamGeneratorInterface<T>>,
    pub _of: PhantomData<T>,
}

impl<T: Copy> ParamGenerator<T> {
    #[inline]
    pub unsafe fn destroy(&self) { self.impl_.destroy(); }

    #[inline]
    pub unsafe fn new(impl_: Ptr<ParamGeneratorInterface<T>>) -> Self
    where
        unique_ptr<ParamGeneratorInterface<T>, default_delete<ParamGeneratorInterface<T>>>: rt::Destroy,
        __shared_ptr_pointer<
            Ptr<ParamGeneratorInterface<T>>,
            shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<T>, ParamGeneratorInterface<T>>,
            allocator<ParamGeneratorInterface<T>>,
        >: NewWithCardinalityInterface<
                ParamGeneratorInterface<T>,
                shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<T>, ParamGeneratorInterface<T>>,
            >,
    {
        Self {
            impl_: <shared_ptr<ParamGeneratorInterface<T>>>::with_ptr::<
                shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<T>, ParamGeneratorInterface<T>>,
            >(impl_),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { impl_: shared_ptr::new_copy(other.impl_), _of: PhantomData }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn begin<U: Copy, V: Copy>(&self, ret: Ptr<ParamIterator<T>>)
    where
        U: Begin<T, V>,
    {
        *ret.m() = ParamIterator::new(self.impl_.arrow().cast::<U>().begin());
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn end<U: Copy, V: Copy>(&self, ret: Ptr<ParamIterator<T>>)
    where
        U: End<T, V>,
    {
        *ret.m() = ParamIterator::new(self.impl_.arrow().cast::<U>().end());
    }
}

impl<T: Copy> rt::Destroy for ParamGenerator<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParamGenerator<T>) { ParamGenerator::<T>::destroy(&*this) }
}

impl<T: Copy> NewWithZone<Ptr<ParamGenerator<T>>, false, (), (), (), false> for ParamGenerator<T> {
    #[inline(always)]
    unsafe fn new(other: Ptr<ParamGenerator<T>>) -> Self { ParamGenerator::<T>::new_copy(other) }
}

pub trait Begin<T, U>: Sized {
    unsafe fn begin(&self) -> Ptr<ParamIteratorInterface<T>>;
}

pub trait End<T, U>: Sized {
    unsafe fn end(&self) -> Ptr<ParamIteratorInterface<T>>;
}

/// Generates values from a pair of STL-style iterators. Used in the
/// ValuesIn() function. The elements are copied from the source range
/// since the source can be located on the stack, and the generator
/// is likely to persist beyond that stack frame.
/// class ValuesInIteratorRangeGenerator
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValuesInIteratorRangeGenerator<T, U = vector<T, allocator<T>>> {
    pub base: ParamGeneratorInterface<T>,
    pub container: U,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy, U: Copy] ValuesInIteratorRangeGenerator<T, U>, base: ParamGeneratorInterface<T>);

/// class ValuesInIteratorRangeGenerator::Iterator
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValuesInIteratorRangeGeneratorIterator<T, U = __wrap_iter<Ptr<T>>> {
    pub base_: ParamIteratorInterface<T>,
    pub base: Ptr<ParamGeneratorInterface<T>>,
    pub iterator: U,
    /// A cached value of *iterator. We keep it here to allow access by
    /// pointer in the wrapping iterator's operator->().
    /// value needs to be mutable to be accessed in Current().
    /// Use of std::unique_ptr helps manage cached value's lifetime,
    /// which is bound by the lifespan of the iterator itself.
    pub value: unique_ptr<T, default_delete<T>>,
}

rt::derives!([T: Copy, U: Copy] ValuesInIteratorRangeGeneratorIterator<T, U>, base_: ParamIteratorInterface<T>);

impl<T: Copy, U: Copy> ValuesInIteratorRangeGeneratorIterator<T, U> {
    #[inline]
    pub unsafe fn base_generator(&self) -> Ptr<ParamGeneratorInterface<T>> { self.base }

    #[inline]
    pub unsafe fn clone(&self) -> Ptr<ParamIteratorInterface<T>>
    where
        Self: NewCopy,
    {
        rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), <Self as NewCopy>::new_copy(self.p())).cast()
    }
}

impl<T: Copy> ValuesInIteratorRangeGeneratorIterator<T> {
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
    pub unsafe fn current(&self) -> Ptr<T> {
        if self.value.get().is_null() {
            self.value.reset_ptr(rt::new_at(rt::operator_new(size_of::<T>()).cast::<T>(), *self.iterator.deref()));
        }
        self.value.get()
    }

    #[inline]
    pub unsafe fn equals(&self, other: Ptr<ParamIteratorInterface<T>>) -> bool {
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
        eq_wrap_iter(
            self.iterator,
            checked_downcast_to_actual_type::<ValuesInIteratorRangeGeneratorIterator<T>, _>(other).iterator,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValuesInIteratorRangeGeneratorIteratorVtable<T, U = __wrap_iter<Ptr<T>>> {
    pub destroy: unsafe fn(*mut ValuesInIteratorRangeGeneratorIterator<T, U>),
    pub delete: unsafe fn(*mut ValuesInIteratorRangeGeneratorIterator<T, U>),
    pub base_generator:
        unsafe fn(*const ValuesInIteratorRangeGeneratorIterator<T, U>) -> *const ParamGeneratorInterface<T>,
    pub advance: unsafe fn(*mut ValuesInIteratorRangeGeneratorIterator<T, U>),
    pub clone: unsafe fn(*const ValuesInIteratorRangeGeneratorIterator<T, U>) -> *mut ParamIteratorInterface<T>,
    pub current: unsafe fn(*const ValuesInIteratorRangeGeneratorIterator<T, U>) -> *const T,
    pub equals:
        unsafe fn(*const ValuesInIteratorRangeGeneratorIterator<T, U>, *const ParamIteratorInterface<T>) -> bool,
}

impl ValuesInIteratorRangeGenerator<MachineType> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new<ForwardIterator: Copy>(begin: ForwardIterator, end: ForwardIterator) -> Self
    where
        vector<MachineType, allocator<MachineType>>: NewWithFirstAndFirst<ForwardIterator>,
    {
        let mut this = Self {
            base: ParamGeneratorInterface::<MachineType>::new(),
            container: <vector<MachineType, allocator<MachineType>> as NewWithFirstAndFirst<ForwardIterator>>::new(
                begin, end,
            ),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_MACHINE_TYPE_VTABLE));
        this
    }
}

impl<T: Copy> ValuesInIteratorRangeGenerator<T> {
    #[inline]
    pub unsafe fn begin(&self) -> Ptr<ParamIteratorInterface<T>>
    where
        ValuesInIteratorRangeGeneratorIterator<T>: NewWithBase<T>,
    {
        rt::new_at(
            rt::operator_new(size_of::<ValuesInIteratorRangeGeneratorIterator<T>>())
                .cast::<ValuesInIteratorRangeGeneratorIterator<T>>(),
            <ValuesInIteratorRangeGeneratorIterator<T> as NewWithBase<T>>::new(self.p().cast(), self.container.begin()),
        )
        .cast()
    }

    #[inline]
    pub unsafe fn end(&self) -> Ptr<ParamIteratorInterface<T>>
    where
        ValuesInIteratorRangeGeneratorIterator<T>: NewWithBase<T>,
    {
        rt::new_at(
            rt::operator_new(size_of::<ValuesInIteratorRangeGeneratorIterator<T>>())
                .cast::<ValuesInIteratorRangeGeneratorIterator<T>>(),
            <ValuesInIteratorRangeGeneratorIterator<T> as NewWithBase<T>>::new(self.p().cast(), self.container.end()),
        )
        .cast()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValuesInIteratorRangeGeneratorVtable<T, U = vector<T, allocator<T>>> {
    pub destroy: unsafe fn(*mut ValuesInIteratorRangeGenerator<T, U>),
    pub delete: unsafe fn(*mut ValuesInIteratorRangeGenerator<T, U>),
    pub begin: unsafe fn(*const ValuesInIteratorRangeGenerator<T, U>) -> *mut ParamIteratorInterface<T>,
    pub end: unsafe fn(*const ValuesInIteratorRangeGenerator<T, U>) -> *mut ParamIteratorInterface<T>,
    pub _of: PhantomData<T>,
}

#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<i32> as gtest_param_test::New<__wrap_iter<Ptr<i32>>>: new(begin: __wrap_iter<Ptr<i32>>, end: __wrap_iter<Ptr<i32>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<path> as gtest_param_test::New<__wrap_iter<Ptr<path>>>: new(begin: __wrap_iter<Ptr<path>>, end: __wrap_iter<Ptr<path>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<SharedFlag> as gtest_param_test::New<__wrap_iter<Ptr<SharedFlag>>>: new(begin: __wrap_iter<Ptr<SharedFlag>>, end: __wrap_iter<Ptr<SharedFlag>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<FlagAndName> as gtest_param_test::New<__wrap_iter<Ptr<FlagAndName>>>: new(begin: __wrap_iter<Ptr<FlagAndName>>, end: __wrap_iter<Ptr<FlagAndName>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<MachineRepresentation> as gtest_param_test::New<Ptr<MachineRepresentation>>: new(begin: Ptr<MachineRepresentation>, end: Ptr<MachineRepresentation>) -> Self = Self::new);

#[cfg(feature = "unittests")]
impl<ForwardIterator: Copy> gtest_param_test::New<ForwardIterator> for ValuesInIteratorRangeGenerator<MachineType>
where
    vector<MachineType, allocator<MachineType>>: NewWithFirstAndFirst<ForwardIterator>,
{
    #[inline(always)]
    unsafe fn new(begin: ForwardIterator, end: ForwardIterator) -> Self {
        <ValuesInIteratorRangeGenerator<MachineType>>::new::<ForwardIterator>(begin, end)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<MicrotaskQueueTestConfig> as gtest_param_test::New<__wrap_iter<Ptr<MicrotaskQueueTestConfig>>>: new(begin: __wrap_iter<Ptr<MicrotaskQueueTestConfig>>, end: __wrap_iter<Ptr<MicrotaskQueueTestConfig>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<FunctionId> as gtest_param_test::New<__wrap_iter<Ptr<FunctionId>>>: new(begin: __wrap_iter<Ptr<FunctionId>>, end: __wrap_iter<Ptr<FunctionId>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<ParameterType> as gtest_param_test::New<Ptr<ParameterType>>: new(begin: Ptr<ParameterType>, end: Ptr<ParameterType>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<ElementAccess> as gtest_param_test::New<Ptr<ElementAccess>>: new(begin: Ptr<ElementAccess>, end: Ptr<ElementAccess>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<WriteBarrierKind> as gtest_param_test::New<__wrap_iter<Ptr<WriteBarrierKind>>>: new(begin: __wrap_iter<Ptr<WriteBarrierKind>>, end: __wrap_iter<Ptr<WriteBarrierKind>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<SharedOperator> as gtest_param_test::New<Ptr<SharedOperator>>: new(begin: Ptr<SharedOperator>, end: Ptr<SharedOperator>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<js_operator_unittest::SharedOperator> as gtest_param_test::New<Ptr<js_operator_unittest::SharedOperator>>: new(begin: Ptr<js_operator_unittest::SharedOperator>, end: Ptr<js_operator_unittest::SharedOperator>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<PureOperator> as gtest_param_test::New<Ptr<PureOperator>>: new(begin: Ptr<PureOperator>, end: Ptr<PureOperator>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<BinaryOperation> as gtest_param_test::New<Ptr<BinaryOperation>>: new(begin: Ptr<BinaryOperation>, end: Ptr<BinaryOperation>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<LoadWithToInt64Extension> as gtest_param_test::New<Ptr<LoadWithToInt64Extension>>: new(begin: Ptr<LoadWithToInt64Extension>, end: Ptr<LoadWithToInt64Extension>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<MachInst2> as gtest_param_test::New<Ptr<MachInst2>>: new(begin: Ptr<MachInst2>, end: Ptr<MachInst2>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<MemoryAccess> as gtest_param_test::New<Ptr<MemoryAccess>>: new(begin: Ptr<MemoryAccess>, end: Ptr<MemoryAccess>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<AddOrSub128> as gtest_param_test::New<Ptr<AddOrSub128>>: new(begin: Ptr<AddOrSub128>, end: Ptr<AddOrSub128>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<ArchShuffle> as gtest_param_test::New<Ptr<ArchShuffle>>: new(begin: Ptr<ArchShuffle>, end: Ptr<ArchShuffle>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<BoundedLoop> as gtest_param_test::New<Ptr<BoundedLoop>>: new(begin: Ptr<BoundedLoop>, end: Ptr<BoundedLoop>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<BoundedPartialLoop> as gtest_param_test::New<Ptr<BoundedPartialLoop>>: new(begin: Ptr<BoundedPartialLoop>, end: Ptr<BoundedPartialLoop>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<OverflowBinopOp> as gtest_param_test::New<Ptr<OverflowBinopOp>>: new(begin: Ptr<OverflowBinopOp>, end: Ptr<OverflowBinopOp>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<ShuffleWithZeroInput> as gtest_param_test::New<Ptr<ShuffleWithZeroInput>>: new(begin: Ptr<ShuffleWithZeroInput>, end: Ptr<ShuffleWithZeroInput>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<SwizzleConstants> as gtest_param_test::New<Ptr<SwizzleConstants>>: new(begin: Ptr<SwizzleConstants>, end: Ptr<SwizzleConstants>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<TestCaseData> as gtest_param_test::New<Ptr<TestCaseData>>: new(begin: Ptr<TestCaseData>, end: Ptr<TestCaseData>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<AddressType> as gtest_param_test::New<__wrap_iter<Ptr<AddressType>>>: new(begin: __wrap_iter<Ptr<AddressType>>, end: __wrap_iter<Ptr<AddressType>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<CompileType> as gtest_param_test::New<__wrap_iter<Ptr<CompileType>>>: new(begin: __wrap_iter<Ptr<CompileType>>, end: __wrap_iter<Ptr<CompileType>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<TrapHandlerStyle> as gtest_param_test::New<__wrap_iter<Ptr<TrapHandlerStyle>>>: new(begin: __wrap_iter<Ptr<TrapHandlerStyle>>, end: __wrap_iter<Ptr<TrapHandlerStyle>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<ValueType> as gtest_param_test::New<__wrap_iter<Ptr<ValueType>>>: new(begin: __wrap_iter<Ptr<ValueType>>, end: __wrap_iter<Ptr<ValueType>>) -> Self = Self::new);

pub trait NewWithBase<T>: Sized {
    unsafe fn new(base: Ptr<ParamGeneratorInterface<T>>, iterator: __wrap_iter<Ptr<T>>) -> Self;
}

#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<bool, VectorBool> as Begin<bool, ()>: begin(&self) -> Ptr<ParamIteratorInterface<bool>> = Self::begin);

impl<T: Copy> Begin<T, ()> for ValuesInIteratorRangeGenerator<T>
where
    ValuesInIteratorRangeGeneratorIterator<T>: NewWithBase<T>,
{
    #[inline(always)]
    unsafe fn begin(&self) -> Ptr<ParamIteratorInterface<T>> { <ValuesInIteratorRangeGenerator<T>>::begin(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<bool, VectorBool> as End<bool, ()>: end(&self) -> Ptr<ParamIteratorInterface<bool>> = Self::end);

impl<T: Copy> End<T, ()> for ValuesInIteratorRangeGenerator<T>
where
    ValuesInIteratorRangeGeneratorIterator<T>: NewWithBase<T>,
{
    #[inline(always)]
    unsafe fn end(&self) -> Ptr<ParamIteratorInterface<T>> { <ValuesInIteratorRangeGenerator<T>>::end(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<i32> as NewWithBase<i32>: new(base: Ptr<ParamGeneratorInterface<i32>>, iterator: __wrap_iter<Ptr<i32>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<path> as NewWithBase<path>: new(base: Ptr<ParamGeneratorInterface<path>>, iterator: __wrap_iter<Ptr<path>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<SharedFlag> as NewWithBase<SharedFlag>: new(base: Ptr<ParamGeneratorInterface<SharedFlag>>, iterator: __wrap_iter<Ptr<SharedFlag>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<FlagAndName> as NewWithBase<FlagAndName>: new(base: Ptr<ParamGeneratorInterface<FlagAndName>>, iterator: __wrap_iter<Ptr<FlagAndName>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<MachineRepresentation> as NewWithBase<MachineRepresentation>: new(base: Ptr<ParamGeneratorInterface<MachineRepresentation>>, iterator: __wrap_iter<Ptr<MachineRepresentation>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<MachineType> as NewWithBase<MachineType>: new(base: Ptr<ParamGeneratorInterface<MachineType>>, iterator: __wrap_iter<Ptr<MachineType>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<MicrotaskQueueTestConfig> as NewWithBase<MicrotaskQueueTestConfig>: new(base: Ptr<ParamGeneratorInterface<MicrotaskQueueTestConfig>>, iterator: __wrap_iter<Ptr<MicrotaskQueueTestConfig>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<FunctionId> as NewWithBase<FunctionId>: new(base: Ptr<ParamGeneratorInterface<FunctionId>>, iterator: __wrap_iter<Ptr<FunctionId>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<ParameterType> as NewWithBase<ParameterType>: new(base: Ptr<ParamGeneratorInterface<ParameterType>>, iterator: __wrap_iter<Ptr<ParameterType>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<ElementAccess> as NewWithBase<ElementAccess>: new(base: Ptr<ParamGeneratorInterface<ElementAccess>>, iterator: __wrap_iter<Ptr<ElementAccess>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<WriteBarrierKind> as NewWithBase<WriteBarrierKind>: new(base: Ptr<ParamGeneratorInterface<WriteBarrierKind>>, iterator: __wrap_iter<Ptr<WriteBarrierKind>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<SharedOperator> as NewWithBase<SharedOperator>: new(base: Ptr<ParamGeneratorInterface<SharedOperator>>, iterator: __wrap_iter<Ptr<SharedOperator>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<js_operator_unittest::SharedOperator> as NewWithBase<js_operator_unittest::SharedOperator>: new(base: Ptr<ParamGeneratorInterface<js_operator_unittest::SharedOperator>>, iterator: __wrap_iter<Ptr<js_operator_unittest::SharedOperator>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<PureOperator> as NewWithBase<PureOperator>: new(base: Ptr<ParamGeneratorInterface<PureOperator>>, iterator: __wrap_iter<Ptr<PureOperator>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<BinaryOperation> as NewWithBase<BinaryOperation>: new(base: Ptr<ParamGeneratorInterface<BinaryOperation>>, iterator: __wrap_iter<Ptr<BinaryOperation>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<LoadWithToInt64Extension> as NewWithBase<LoadWithToInt64Extension>: new(base: Ptr<ParamGeneratorInterface<LoadWithToInt64Extension>>, iterator: __wrap_iter<Ptr<LoadWithToInt64Extension>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<MachInst2> as NewWithBase<MachInst2>: new(base: Ptr<ParamGeneratorInterface<MachInst2>>, iterator: __wrap_iter<Ptr<MachInst2>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<MemoryAccess> as NewWithBase<MemoryAccess>: new(base: Ptr<ParamGeneratorInterface<MemoryAccess>>, iterator: __wrap_iter<Ptr<MemoryAccess>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<AddOrSub128> as NewWithBase<AddOrSub128>: new(base: Ptr<ParamGeneratorInterface<AddOrSub128>>, iterator: __wrap_iter<Ptr<AddOrSub128>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<ArchShuffle> as NewWithBase<ArchShuffle>: new(base: Ptr<ParamGeneratorInterface<ArchShuffle>>, iterator: __wrap_iter<Ptr<ArchShuffle>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<BoundedLoop> as NewWithBase<BoundedLoop>: new(base: Ptr<ParamGeneratorInterface<BoundedLoop>>, iterator: __wrap_iter<Ptr<BoundedLoop>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<BoundedPartialLoop> as NewWithBase<BoundedPartialLoop>: new(base: Ptr<ParamGeneratorInterface<BoundedPartialLoop>>, iterator: __wrap_iter<Ptr<BoundedPartialLoop>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<OverflowBinopOp> as NewWithBase<OverflowBinopOp>: new(base: Ptr<ParamGeneratorInterface<OverflowBinopOp>>, iterator: __wrap_iter<Ptr<OverflowBinopOp>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<ShuffleWithZeroInput> as NewWithBase<ShuffleWithZeroInput>: new(base: Ptr<ParamGeneratorInterface<ShuffleWithZeroInput>>, iterator: __wrap_iter<Ptr<ShuffleWithZeroInput>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<SwizzleConstants> as NewWithBase<SwizzleConstants>: new(base: Ptr<ParamGeneratorInterface<SwizzleConstants>>, iterator: __wrap_iter<Ptr<SwizzleConstants>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<TestCaseData> as NewWithBase<TestCaseData>: new(base: Ptr<ParamGeneratorInterface<TestCaseData>>, iterator: __wrap_iter<Ptr<TestCaseData>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<AddressType> as NewWithBase<AddressType>: new(base: Ptr<ParamGeneratorInterface<AddressType>>, iterator: __wrap_iter<Ptr<AddressType>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<CompileType> as NewWithBase<CompileType>: new(base: Ptr<ParamGeneratorInterface<CompileType>>, iterator: __wrap_iter<Ptr<CompileType>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<TrapHandlerStyle> as NewWithBase<TrapHandlerStyle>: new(base: Ptr<ParamGeneratorInterface<TrapHandlerStyle>>, iterator: __wrap_iter<Ptr<TrapHandlerStyle>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<ValueType> as NewWithBase<ValueType>: new(base: Ptr<ParamGeneratorInterface<ValueType>>, iterator: __wrap_iter<Ptr<ValueType>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<bool, __bit_iterator<VectorBool, true>> as Advance<(), (), (), (), ()>: advance(&self) = Self::advance);

impl<T: Copy> Advance<(), (), (), (), ()> for ValuesInIteratorRangeGeneratorIterator<T> {
    #[inline(always)]
    unsafe fn advance(&self) { <ValuesInIteratorRangeGeneratorIterator<T>>::advance(self) }
}

pub trait NewCopy: Sized {
    unsafe fn new_copy(other: Ptr<Self>) -> Self;
}

impl<T: Copy, U: Copy> Clone_<T> for ValuesInIteratorRangeGeneratorIterator<T, U>
where
    Self: NewCopy,
{
    #[inline(always)]
    unsafe fn clone(&self) -> Ptr<ParamIteratorInterface<T>> {
        ValuesInIteratorRangeGeneratorIterator::<T, U>::clone(self)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<bool, __bit_iterator<VectorBool, true>> as Current<bool>: current(&self) -> Ptr<bool> = Self::current);

impl<T: Copy> Current<T> for ValuesInIteratorRangeGeneratorIterator<T> {
    #[inline(always)]
    unsafe fn current(&self) -> Ptr<T> { <ValuesInIteratorRangeGeneratorIterator<T>>::current(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<bool, __bit_iterator<VectorBool, true>> as Equals<bool>: equals(&self, other: Ptr<ParamIteratorInterface<bool>>) -> bool = Self::equals);

impl<T: Copy> Equals<T> for ValuesInIteratorRangeGeneratorIterator<T> {
    #[inline(always)]
    unsafe fn equals(&self, other: Ptr<ParamIteratorInterface<T>>) -> bool {
        <ValuesInIteratorRangeGeneratorIterator<T>>::equals(self, other)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<bool, __bit_iterator<VectorBool, true>> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<bool, __bit_iterator<VectorBool, true>>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<i32> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<i32>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<path> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<path>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<SharedFlag> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<SharedFlag>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<FlagAndName> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<FlagAndName>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<MachineRepresentation> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<MachineRepresentation>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<MachineType> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<MachineType>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<MicrotaskQueueTestConfig> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<MicrotaskQueueTestConfig>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<FunctionId> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<FunctionId>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<ParameterType> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<ParameterType>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<ElementAccess> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<ElementAccess>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<WriteBarrierKind> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<WriteBarrierKind>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<SharedOperator> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<SharedOperator>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<js_operator_unittest::SharedOperator> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<js_operator_unittest::SharedOperator>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<PureOperator> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<PureOperator>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<BinaryOperation> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<BinaryOperation>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<LoadWithToInt64Extension> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<LoadWithToInt64Extension>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<MachInst2> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<MachInst2>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<MemoryAccess> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<MemoryAccess>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<AddOrSub128> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<AddOrSub128>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<ArchShuffle> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<ArchShuffle>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<BoundedLoop> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<BoundedLoop>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<BoundedPartialLoop> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<BoundedPartialLoop>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<OverflowBinopOp> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<OverflowBinopOp>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<ShuffleWithZeroInput> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<ShuffleWithZeroInput>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<SwizzleConstants> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<SwizzleConstants>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<TestCaseData> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<TestCaseData>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<AddressType> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<AddressType>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<CompileType> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<CompileType>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<TrapHandlerStyle> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<TrapHandlerStyle>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<ValueType> as NewCopy: new_copy(other: Ptr<ValuesInIteratorRangeGeneratorIterator<ValueType>>) -> Self = Self::new_copy);

/// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
///
/// Default parameterized test name generator, returns a string containing the
/// integer test parameter index.
pub unsafe fn default_param_name_2<ParamType: Copy>(ret: Ptr<string>, info: TestParamInfo<ParamType>) {
    to_string_usize(ret.raw(), info.index);
}

pub unsafe fn default_param_name<ParamType: Copy>(ret: Ptr<string>, info: Ptr<TestParamInfo<ParamType>>) {
    to_string_usize(ret.raw(), info.index);
}

pub unsafe fn test_not_empty<T: Copy>(p1: impl Fn(Ptr<string>, Ptr<TestParamInfo<T>>) + Copy) {}

/// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
///
/// Stores a parameter value and later creates tests parameterized with that
/// value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedTestFactory<TestClass, T> {
    pub base: TestFactoryBase,
    pub parameter: T,
    pub _of: PhantomData<TestClass>,
}

rt::derives!([TestClass: Copy, T: Copy] ParameterizedTestFactory<TestClass, T>, base: TestFactoryBase);

impl<TestClass: Copy, T: Copy> ParameterizedTestFactory<TestClass, T> {
    #[inline]
    pub unsafe fn destroy(&self) { TestFactoryBase::destroy(self); }
}

#[cfg(feature = "unittests")]
pub type ParameterizedTestFactoryFunctionBodyDecoderTestAtomicInvalidArrayTest =
    ParameterizedTestFactory<FunctionBodyDecoderTestAtomicInvalidArrayTest, tuple<ValueType, bool, SharedFlag>>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestFactoryFunctionBodyDecoderTestAtomicInvalidStructTest =
    ParameterizedTestFactory<FunctionBodyDecoderTestAtomicInvalidStructTest, tuple<ValueType, bool, SharedFlag>>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestFactoryFunctionBodyDecoderTestAtomicRMWInvalidArrayTest =
    ParameterizedTestFactory<FunctionBodyDecoderTestAtomicRMWInvalidArrayTest, tuple<ValueType, bool, SharedFlag>>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestFactoryFunctionBodyDecoderTestAtomicRMWInvalidStructTest =
    ParameterizedTestFactory<FunctionBodyDecoderTestAtomicRMWInvalidStructTest, tuple<ValueType, bool, SharedFlag>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedTestFactoryVtable<TestClass, T> {
    pub destroy: unsafe fn(*mut ParameterizedTestFactory<TestClass, T>),
    pub delete: unsafe fn(*mut ParameterizedTestFactory<TestClass, T>),
    pub create_test: unsafe fn(*mut ParameterizedTestFactory<TestClass, T>) -> *mut Test,
    pub _of: PhantomData<TestClass>,
}

#[cfg(feature = "unittests")]
pub type ParameterizedTestFactoryVtableFunctionBodyDecoderTestAtomicInvalidArrayTest =
    ParameterizedTestFactoryVtable<FunctionBodyDecoderTestAtomicInvalidArrayTest, tuple<ValueType, bool, SharedFlag>>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestFactoryVtableFunctionBodyDecoderTestAtomicInvalidStructTest =
    ParameterizedTestFactoryVtable<FunctionBodyDecoderTestAtomicInvalidStructTest, tuple<ValueType, bool, SharedFlag>>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestFactoryVtableFunctionBodyDecoderTestAtomicRMWInvalidArrayTest =
    ParameterizedTestFactoryVtable<
        FunctionBodyDecoderTestAtomicRMWInvalidArrayTest,
        tuple<ValueType, bool, SharedFlag>,
    >;

#[cfg(feature = "unittests")]
pub type ParameterizedTestFactoryVtableFunctionBodyDecoderTestAtomicRMWInvalidStructTest =
    ParameterizedTestFactoryVtable<
        FunctionBodyDecoderTestAtomicRMWInvalidStructTest,
        tuple<ValueType, bool, SharedFlag>,
    >;

#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<RandomNumberGeneratorTestNextBooleanReturnsFalseOrTrueTest, i32> as New<i32>: new(parameter: i32) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<RandomNumberGeneratorTestNextDoubleReturnsValueBetween0And1Test, i32> as New<i32>: new(parameter: i32) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<RandomNumberGeneratorTestNextIntWithMaxValueTest, i32> as New<i32>: new(parameter: i32) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<RandomNumberGeneratorTestNextSample0Test, i32> as New<i32>: new(parameter: i32) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<RandomNumberGeneratorTestNextSample1Test, i32> as New<i32>: new(parameter: i32) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<RandomNumberGeneratorTestNextSampleHalfTest, i32> as New<i32>: new(parameter: i32) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<RandomNumberGeneratorTestNextSampleLessThanHalfTest, i32> as New<i32>: new(parameter: i32) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<RandomNumberGeneratorTestNextSampleMaxTest, i32> as New<i32>: new(parameter: i32) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<RandomNumberGeneratorTestNextSampleMoreThanHalfTest, i32> as New<i32>: new(parameter: i32) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<RandomNumberGeneratorTestNextSampleSlow0Test, i32> as New<i32>: new(parameter: i32) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<RandomNumberGeneratorTestNextSampleSlow1Test, i32> as New<i32>: new(parameter: i32) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<RandomNumberGeneratorTestNextSampleSlowExcludedMax1Test, i32> as New<i32>: new(parameter: i32) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<RandomNumberGeneratorTestNextSampleSlowExcludedMax2Test, i32> as New<i32>: new(parameter: i32) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<RandomNumberGeneratorTestNextSampleSlowExcludedTest, i32> as New<i32>: new(parameter: i32) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<RandomNumberGeneratorTestNextSampleSlowHalfTest, i32> as New<i32>: new(parameter: i32) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<RandomNumberGeneratorTestNextSampleSlowLessThanHalfTest, i32> as New<i32>: new(parameter: i32) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<RandomNumberGeneratorTestNextSampleSlowMaxTest, i32> as New<i32>: new(parameter: i32) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<RandomNumberGeneratorTestNextSampleSlowMoreThanHalfTest, i32> as New<i32>: new(parameter: i32) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest, FunctionId> as New<FunctionId>: new(parameter: FunctionId) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<ExperimentalFlagImplicationTestTestExperimentalNotEnabledTest, FlagAndName> as New<FlagAndName>: new(parameter: FlagAndName) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<ExperimentalFlagImplicationTestTestUnsafeNotEnabledTest, FlagAndName> as New<FlagAndName>: new(parameter: FlagAndName) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MicrotaskQueueTestBufferGrowthTest, MicrotaskQueueTestConfig> as New<MicrotaskQueueTestConfig>: new(parameter: MicrotaskQueueTestConfig) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MicrotaskQueueTestDetachGlobalChainTest, MicrotaskQueueTestConfig> as New<MicrotaskQueueTestConfig>: new(parameter: MicrotaskQueueTestConfig) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MicrotaskQueueTestDetachGlobalEnqueueTest, MicrotaskQueueTestConfig> as New<MicrotaskQueueTestConfig>: new(parameter: MicrotaskQueueTestConfig) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MicrotaskQueueTestDetachGlobalHandlerContextTest, MicrotaskQueueTestConfig> as New<MicrotaskQueueTestConfig>: new(parameter: MicrotaskQueueTestConfig) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MicrotaskQueueTestDetachGlobalInactiveHandlerTest, MicrotaskQueueTestConfig> as New<MicrotaskQueueTestConfig>: new(parameter: MicrotaskQueueTestConfig) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest, MicrotaskQueueTestConfig> as New<MicrotaskQueueTestConfig>: new(parameter: MicrotaskQueueTestConfig) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest, MicrotaskQueueTestConfig> as New<MicrotaskQueueTestConfig>: new(parameter: MicrotaskQueueTestConfig) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest, MicrotaskQueueTestConfig> as New<MicrotaskQueueTestConfig>: new(parameter: MicrotaskQueueTestConfig) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MicrotaskQueueTestDetachGlobalRunTest, MicrotaskQueueTestConfig> as New<MicrotaskQueueTestConfig>: new(parameter: MicrotaskQueueTestConfig) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MicrotaskQueueTestEnqueueAndRunTest, MicrotaskQueueTestConfig> as New<MicrotaskQueueTestConfig>: new(parameter: MicrotaskQueueTestConfig) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MicrotaskQueueTestMicrotasksScopeTest, MicrotaskQueueTestConfig> as New<MicrotaskQueueTestConfig>: new(parameter: MicrotaskQueueTestConfig) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MicrotaskQueueTestPromiseHandlerContextTest, MicrotaskQueueTestConfig> as New<MicrotaskQueueTestConfig>: new(parameter: MicrotaskQueueTestConfig) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MicrotaskQueueTestSetMicrotasksPolicyTest, MicrotaskQueueTestConfig> as New<MicrotaskQueueTestConfig>: new(parameter: MicrotaskQueueTestConfig) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MicrotaskQueueTestVisitRootTest, MicrotaskQueueTestConfig> as New<MicrotaskQueueTestConfig>: new(parameter: MicrotaskQueueTestConfig) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<SlotConstraintTestSlotConstraintTest, TupleParameterType> as New<TupleParameterType>: new(parameter: TupleParameterType) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<CommonSharedOperatorTestInstancesAreGloballySharedTest, SharedOperator> as New<SharedOperator>: new(parameter: SharedOperator) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<CommonSharedOperatorTestNumberOfInputsAndOutputsTest, SharedOperator> as New<SharedOperator>: new(parameter: SharedOperator) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<CommonSharedOperatorTestOpcodeIsCorrectTest, SharedOperator> as New<SharedOperator>: new(parameter: SharedOperator) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<CommonSharedOperatorTestPropertiesTest, SharedOperator> as New<SharedOperator>: new(parameter: SharedOperator) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<JSSharedOperatorTestInstancesAreGloballySharedTest, js_operator_unittest::SharedOperator> as New<js_operator_unittest::SharedOperator>: new(parameter: js_operator_unittest::SharedOperator) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<JSSharedOperatorTestNumberOfInputsAndOutputsTest, js_operator_unittest::SharedOperator> as New<js_operator_unittest::SharedOperator>: new(parameter: js_operator_unittest::SharedOperator) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<JSSharedOperatorTestOpcodeIsCorrectTest, js_operator_unittest::SharedOperator> as New<js_operator_unittest::SharedOperator>: new(parameter: js_operator_unittest::SharedOperator) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<JSSharedOperatorTestPropertiesTest, js_operator_unittest::SharedOperator> as New<js_operator_unittest::SharedOperator>: new(parameter: js_operator_unittest::SharedOperator) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MachineLoadOperatorTestInstancesAreGloballySharedTest, TupleMachineRepresentationMachineType> as New<TupleMachineRepresentationMachineType>: new(parameter: TupleMachineRepresentationMachineType) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MachineLoadOperatorTestNumberOfInputsAndOutputsTest, TupleMachineRepresentationMachineType> as New<TupleMachineRepresentationMachineType>: new(parameter: TupleMachineRepresentationMachineType) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MachineLoadOperatorTestOpcodeIsCorrectTest, TupleMachineRepresentationMachineType> as New<TupleMachineRepresentationMachineType>: new(parameter: TupleMachineRepresentationMachineType) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MachineLoadOperatorTestParameterIsCorrectTest, TupleMachineRepresentationMachineType> as New<TupleMachineRepresentationMachineType>: new(parameter: TupleMachineRepresentationMachineType) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MachineStoreOperatorTestInstancesAreGloballySharedTest, TupleMachineRepresentationMachineRepresentation> as New<TupleMachineRepresentationMachineRepresentation>: new(parameter: TupleMachineRepresentationMachineRepresentation) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MachineStoreOperatorTestNumberOfInputsAndOutputsTest, TupleMachineRepresentationMachineRepresentation> as New<TupleMachineRepresentationMachineRepresentation>: new(parameter: TupleMachineRepresentationMachineRepresentation) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MachineStoreOperatorTestOpcodeIsCorrectTest, TupleMachineRepresentationMachineRepresentation> as New<TupleMachineRepresentationMachineRepresentation>: new(parameter: TupleMachineRepresentationMachineRepresentation) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MachineStoreOperatorTestParameterIsCorrectTest, TupleMachineRepresentationMachineRepresentation> as New<TupleMachineRepresentationMachineRepresentation>: new(parameter: TupleMachineRepresentationMachineRepresentation) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<SimplifiedElementAccessOperatorTestLoadElementTest, ElementAccess> as New<ElementAccess>: new(parameter: ElementAccess) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<SimplifiedElementAccessOperatorTestStoreElementTest, ElementAccess> as New<ElementAccess>: new(parameter: ElementAccess) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<SimplifiedPureOperatorTestInstancesAreGloballySharedTest, PureOperator> as New<PureOperator>: new(parameter: PureOperator) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<SimplifiedPureOperatorTestNumberOfInputsAndOutputsTest, PureOperator> as New<PureOperator>: new(parameter: PureOperator) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<SimplifiedPureOperatorTestOpcodeIsCorrectTest, PureOperator> as New<PureOperator>: new(parameter: PureOperator) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<SimplifiedPureOperatorTestPropertiesTest, PureOperator> as New<PureOperator>: new(parameter: PureOperator) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TurboshaftInstructionSelectorChangeInt32ToInt64TestChangeInt32ToInt64WithLoadTest, LoadWithToInt64Extension> as New<LoadWithToInt64Extension>: new(parameter: LoadWithToInt64Extension) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TurboshaftInstructionSelectorChangeUint32ToUint64TestChangeUint32ToUint64Test, BinaryOperation> as New<BinaryOperation>: new(parameter: BinaryOperation) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TurboshaftInstructionSelectorElidedChangeUint32ToUint64TestParameterTest, MachInst2> as New<MachInst2>: new(parameter: MachInst2) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TurboshaftInstructionSelectorMemoryAccessTestLoadWithParametersTest, MemoryAccess> as New<MemoryAccess>: new(parameter: MemoryAccess) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TurboshaftInstructionSelectorMemoryAccessTestStoreWithParametersTest, MemoryAccess> as New<MemoryAccess>: new(parameter: MemoryAccess) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest, BoundedLoop> as New<BoundedLoop>: new(parameter: BoundedLoop) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest, BoundedLoop> as New<BoundedLoop>: new(parameter: BoundedLoop) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest, BoundedPartialLoop> as New<BoundedPartialLoop>: new(parameter: BoundedPartialLoop) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest, BoundedLoop> as New<BoundedLoop>: new(parameter: BoundedLoop) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128AliasingTest, AddOrSub128> as New<AddOrSub128>: new(parameter: AddOrSub128) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128ImmediateTest, AddOrSub128> as New<AddOrSub128>: new(parameter: AddOrSub128) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128UsesSameLoadForBothHalvesTest, AddOrSub128> as New<AddOrSub128>: new(parameter: AddOrSub128) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithBothMemoryOperandsTest, AddOrSub128> as New<AddOrSub128>: new(parameter: AddOrSub128) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithMemoryOperandHighTest, AddOrSub128> as New<AddOrSub128>: new(parameter: AddOrSub128) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128Test, AddOrSub128> as New<AddOrSub128>: new(parameter: AddOrSub128) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TurboshaftInstructionSelectorBranchIfOverflowTestBranchIfNotZeroWithParametersTest, OverflowBinopOp> as New<OverflowBinopOp>: new(parameter: OverflowBinopOp) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TurboshaftInstructionSelectorBranchIfOverflowTestBranchIfOverflowWithLoopTest, OverflowBinopOp> as New<OverflowBinopOp>: new(parameter: OverflowBinopOp) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TurboshaftInstructionSelectorBranchIfOverflowTestBranchIfZeroWithParametersTest, OverflowBinopOp> as New<OverflowBinopOp>: new(parameter: OverflowBinopOp) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TurboshaftInstructionSelectorPhiTestDoublenessTest, MachineType> as New<MachineType>: new(parameter: MachineType) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TurboshaftInstructionSelectorPhiTestReferencenessTest, MachineType> as New<MachineType>: new(parameter: MachineType) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TurboshaftInstructionSelectorPhiTestSingleInputTest, MachineType> as New<MachineType>: new(parameter: MachineType) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TurboshaftInstructionSelectorSIMDArchShuffleTestSIMDArchShuffleTest, ArchShuffle> as New<ArchShuffle>: new(parameter: ArchShuffle) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTestSIMDShuffleWithZeroInputTestTest, ShuffleWithZeroInput> as New<ShuffleWithZeroInput>: new(parameter: ShuffleWithZeroInput) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TurboshaftInstructionSelectorSIMDSwizzleConstantTestSimdSwizzleConstantTest, SwizzleConstants> as New<SwizzleConstants>: new(parameter: SwizzleConstants) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<BytecodeGeneratorTestCompilationMatchesExpectationTest, path> as NewPath: new(parameter: Ptr<path>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<BytecodeGeneratorTestExpectationNonEmptyTest, path> as NewPath: new(parameter: Ptr<path>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<SourcePositionTestSourcePositionsEquivalentTest, TupleI32TestCaseData> as New<TupleI32TestCaseData>: new(parameter: TupleI32TestCaseData) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestAtomicInvalidPackedArrayTest, TupleValueTypeSharedFlagSharedFlagTag> as New<TupleValueTypeSharedFlagSharedFlagTag>: new(parameter: TupleValueTypeSharedFlagSharedFlagTag) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestAtomicInvalidPackedStructTest, TupleValueTypeSharedFlagSharedFlagTag> as New<TupleValueTypeSharedFlagSharedFlagTag>: new(parameter: TupleValueTypeSharedFlagSharedFlagTag) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactoryFunctionBodyDecoderTestAtomicInvalidArrayTest as New<tuple<ValueType, bool, SharedFlag>>: new(parameter: tuple<ValueType, bool, SharedFlag>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactoryFunctionBodyDecoderTestAtomicInvalidStructTest as New<tuple<ValueType, bool, SharedFlag>>: new(parameter: tuple<ValueType, bool, SharedFlag>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactoryFunctionBodyDecoderTestAtomicRMWInvalidArrayTest as New<tuple<ValueType, bool, SharedFlag>>: new(parameter: tuple<ValueType, bool, SharedFlag>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactoryFunctionBodyDecoderTestAtomicRMWInvalidStructTest as New<tuple<ValueType, bool, SharedFlag>>: new(parameter: tuple<ValueType, bool, SharedFlag>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory32Test, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory64Test, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestOnBothMemoryTypesAddressTypesTest, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestOnBothMemoryTypesCopyDifferentMemTypesTest, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestOnBothMemoryTypesMemoryGrowTest, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestOnBothMemoryTypesMemorySizeTest, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestTable64Table64CallIndirectTest, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestTable64Table64CopyDifferentTypesTest, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestTable64Table64CopyTest, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestTable64Table64FillTest, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestTable64Table64GetTest, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestTable64Table64GrowTest, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestTable64Table64InitTest, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestTable64Table64ReturnCallIndirectTest, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestTable64Table64SetTest, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestTable64Table64SizeTest, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest, TupleBoolBool> as New<TupleBoolBool>: new(parameter: TupleBoolBool) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest, TrapHandlerStyle> as New<TrapHandlerStyle>: new(parameter: TrapHandlerStyle) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TrapHandlerTestTestCrashInWasmWrongCrashTypeTest, TrapHandlerStyle> as New<TrapHandlerStyle>: new(parameter: TrapHandlerStyle) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TrapHandlerTestTestReleaseHandlerDataTest, TrapHandlerStyle> as New<TrapHandlerStyle>: new(parameter: TrapHandlerStyle) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TrapHandlerTestTestTrapHandlerRecoveryTest, TrapHandlerStyle> as New<TrapHandlerStyle>: new(parameter: TrapHandlerStyle) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<WasmUseCounterTestMemory64AndRefTypesTest, CompileType> as New<CompileType>: new(parameter: CompileType) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<WasmUseCounterTestMemory64Test, CompileType> as New<CompileType>: new(parameter: CompileType) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<WasmUseCounterTestMemory64TwiceTest, CompileType> as New<CompileType>: new(parameter: CompileType) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<WasmUseCounterTestRefTestTest, CompileType> as New<CompileType>: new(parameter: CompileType) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<WasmUseCounterTestSimpleModuleTest, CompileType> as New<CompileType>: new(parameter: CompileType) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<WasmUseCounterTestStructNewTest, CompileType> as New<CompileType>: new(parameter: CompileType) -> Self = Self::new);

/// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
///
/// TestMetaFactoryBase is a base class for meta-factories that create
/// test factories for passing into make_and_register_test_info function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestMetaFactoryBase<ParamType> {
    pub vptr: Ptr<rt::Table>,
    pub _of: PhantomData<ParamType>,
}

impl<ParamType: Copy> TestMetaFactoryBase<ParamType> {
    #[inline(always)]
    pub unsafe fn delete<T: Copy>(&self) {
        ((*self.p().cast::<Ptr<TestMetaFactoryBaseVtable<ParamType, T>>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn create_test_factory(&self, parameter: ParamType) -> Ptr<TestFactoryBase> {
        Ptr::new(((*self.p().cast::<Ptr<TestMetaFactoryBaseVtable<ParamType>>>()).create_test_factory)(
            self.p().raw(),
            parameter,
        ))
    }

    #[inline(always)]
    pub unsafe fn create_test_factory_2<T: Copy>(&self, parameter: ParamType) -> Ptr<TestFactoryBase> {
        Ptr::new(((*self.p().cast::<Ptr<TestMetaFactoryBaseVtable<ParamType, T>>>()).create_test_factory)(
            self.p().raw(),
            rt::same_bytes(parameter),
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestMetaFactoryBaseVtable<ParamType, T = ParamType> {
    pub destroy: unsafe fn(*mut TestMetaFactoryBase<ParamType>),
    pub delete: unsafe fn(*mut TestMetaFactoryBase<ParamType>),
    pub create_test_factory: unsafe fn(*mut TestMetaFactoryBase<ParamType>, T) -> *mut TestFactoryBase,
    pub _of: PhantomData<ParamType>,
}

pub type TestMetaFactoryBaseVtable_2 = TestMetaFactoryBaseVtable<tuple<ValueType, bool, SharedFlag>, usize>;

rt::forward!(TestMetaFactoryBase<i32> as CreateTestFactory<i32>: create_test_factory(&self, parameter: i32) -> Ptr<TestFactoryBase> = Self::create_test_factory);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactoryBase<TupleMachineRepresentationMachineRepresentation> as CreateTestFactory<TupleMachineRepresentationMachineRepresentation>: create_test_factory(&self, parameter: TupleMachineRepresentationMachineRepresentation) -> Ptr<TestFactoryBase> = Self::create_test_factory);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactoryBase<TupleMachineRepresentationMachineType> as CreateTestFactory<TupleMachineRepresentationMachineType>: create_test_factory(&self, parameter: TupleMachineRepresentationMachineType) -> Ptr<TestFactoryBase> = Self::create_test_factory);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactoryBase<FlagAndName> as CreateTestFactory<FlagAndName>: create_test_factory(&self, parameter: FlagAndName) -> Ptr<TestFactoryBase> = Self::create_test_factory);
rt::forward!(TestMetaFactoryBase<ElementAccess> as CreateTestFactory<ElementAccess>: create_test_factory(&self, parameter: ElementAccess) -> Ptr<TestFactoryBase> = Self::create_test_factory);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactoryBase<SharedOperator> as CreateTestFactory<SharedOperator>: create_test_factory(&self, parameter: SharedOperator) -> Ptr<TestFactoryBase> = Self::create_test_factory);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactoryBase<js_operator_unittest::SharedOperator> as CreateTestFactory<js_operator_unittest::SharedOperator>: create_test_factory(&self, parameter: js_operator_unittest::SharedOperator) -> Ptr<TestFactoryBase> = Self::create_test_factory);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactoryBase<PureOperator> as CreateTestFactory<PureOperator>: create_test_factory(&self, parameter: PureOperator) -> Ptr<TestFactoryBase> = Self::create_test_factory);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactoryBase<MemoryAccess> as CreateTestFactory<MemoryAccess>: create_test_factory(&self, parameter: MemoryAccess) -> Ptr<TestFactoryBase> = Self::create_test_factory);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactoryBase<BoundedLoop> as CreateTestFactory<BoundedLoop>: create_test_factory(&self, parameter: BoundedLoop) -> Ptr<TestFactoryBase> = Self::create_test_factory);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactoryBase<OverflowBinopOp> as CreateTestFactory<OverflowBinopOp>: create_test_factory(&self, parameter: OverflowBinopOp) -> Ptr<TestFactoryBase> = Self::create_test_factory);
rt::forward!(TestMetaFactoryBase<tuple<ValueType, bool, SharedFlag>> as CreateTestFactory<tuple<ValueType, bool, SharedFlag>>: create_test_factory(&self, parameter: tuple<ValueType, bool, SharedFlag>) -> Ptr<TestFactoryBase> = Self::create_test_factory_2::<usize>);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactoryBase<TupleValueTypeSharedFlagSharedFlagTag> as CreateTestFactory<TupleValueTypeSharedFlagSharedFlagTag>: create_test_factory(&self, parameter: TupleValueTypeSharedFlagSharedFlagTag) -> Ptr<TestFactoryBase> = Self::create_test_factory_2::<usize>);
rt::forward!(TestMetaFactoryBase<MachineType> as CreateTestFactory<MachineType>: create_test_factory(&self, parameter: MachineType) -> Ptr<TestFactoryBase> = Self::create_test_factory_2::<u16>);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactoryBase<MicrotaskQueueTestConfig> as CreateTestFactory<MicrotaskQueueTestConfig>: create_test_factory(&self, parameter: MicrotaskQueueTestConfig) -> Ptr<TestFactoryBase> = Self::create_test_factory_2::<u16>);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactoryBase<AddOrSub128> as CreateTestFactory<AddOrSub128>: create_test_factory(&self, parameter: AddOrSub128) -> Ptr<TestFactoryBase> = Self::create_test_factory_2::<usize>);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactoryBase<AddressType> as CreateTestFactory<AddressType>: create_test_factory(&self, parameter: AddressType) -> Ptr<TestFactoryBase> = Self::create_test_factory_address_type);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactoryBase<CompileType> as CreateTestFactory<CompileType>: create_test_factory(&self, parameter: CompileType) -> Ptr<TestFactoryBase> = Self::create_test_factory_compile_type);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactoryBase<TrapHandlerStyle> as CreateTestFactory<TrapHandlerStyle>: create_test_factory(&self, parameter: TrapHandlerStyle) -> Ptr<TestFactoryBase> = Self::create_test_factory_trap_handler_style);

/// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
///
/// TestMetaFactory creates test factories for passing into
/// make_and_register_test_info function. Since make_and_register_test_info receives
/// ownership of test factory pointer, same factory object cannot be passed
/// into that method twice. But ParameterizedTestSuiteInfo is going to call
/// it for each Test/Parameter value combination. Thus it needs meta factory
/// creator class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestMetaFactory<TestSuite, T> {
    pub base: TestMetaFactoryBase<T>,
    pub _of: PhantomData<(TestSuite, T)>,
}

rt::derives!([TestSuite: Copy, T: Copy] TestMetaFactory<TestSuite, T>, base: TestMetaFactoryBase<T>);

impl<TestSuite: Copy, T: Copy> TestMetaFactory<TestSuite, T> {
    #[inline]
    pub unsafe fn destroy(&self) { TestMetaFactoryBase::<T>::destroy(self); }

    #[inline]
    pub unsafe fn create_test_factory(&self, parameter: T) -> Ptr<TestFactoryBase>
    where
        ParameterizedTestFactory<TestSuite, T>: New<T>,
    {
        rt::new_at(
            rt::operator_new(size_of::<ParameterizedTestFactory<TestSuite, T>>())
                .cast::<ParameterizedTestFactory<TestSuite, T>>(),
            <ParameterizedTestFactory<TestSuite, T> as New<T>>::new(parameter),
        )
        .cast()
    }
}

#[cfg(feature = "unittests")]
pub type TestMetaFactoryFunctionBodyDecoderTestAtomicInvalidArrayTest =
    TestMetaFactory<FunctionBodyDecoderTestAtomicInvalidArrayTest, tuple<ValueType, bool, SharedFlag>>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryFunctionBodyDecoderTestAtomicInvalidStructTest =
    TestMetaFactory<FunctionBodyDecoderTestAtomicInvalidStructTest, tuple<ValueType, bool, SharedFlag>>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryFunctionBodyDecoderTestAtomicRMWInvalidArrayTest =
    TestMetaFactory<FunctionBodyDecoderTestAtomicRMWInvalidArrayTest, tuple<ValueType, bool, SharedFlag>>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryFunctionBodyDecoderTestAtomicRMWInvalidStructTest =
    TestMetaFactory<FunctionBodyDecoderTestAtomicRMWInvalidStructTest, tuple<ValueType, bool, SharedFlag>>;

impl<TestSuite: Copy> TestMetaFactory<TestSuite, path> {
    #[inline]
    pub unsafe fn create_test_factory_path(&self, parameter: Ptr<path>) -> Ptr<TestFactoryBase>
    where
        ParameterizedTestFactory<TestSuite, path>: NewPath,
    {
        rt::new_at(
            rt::operator_new(size_of::<ParameterizedTestFactory<TestSuite, path>>())
                .cast::<ParameterizedTestFactory<TestSuite, path>>(),
            <ParameterizedTestFactory<TestSuite, path> as NewPath>::new(Ptr::to(
                &mut rt::scoped(path::new_copy(parameter)).0,
            )),
        )
        .cast()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestMetaFactoryVtable<TestSuite, T, U = T> {
    pub destroy: unsafe fn(*mut TestMetaFactory<TestSuite, T>),
    pub delete: unsafe fn(*mut TestMetaFactory<TestSuite, T>),
    pub create_test_factory: unsafe fn(*mut TestMetaFactory<TestSuite, T>, U) -> *mut TestFactoryBase,
    pub _of: PhantomData<(TestSuite, T)>,
}

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableFunctionBodyDecoderTestAtomicInvalidArrayTest =
    TestMetaFactoryVtable<FunctionBodyDecoderTestAtomicInvalidArrayTest, tuple<ValueType, bool, SharedFlag>, usize>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableFunctionBodyDecoderTestAtomicInvalidStructTest =
    TestMetaFactoryVtable<FunctionBodyDecoderTestAtomicInvalidStructTest, tuple<ValueType, bool, SharedFlag>, usize>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableFunctionBodyDecoderTestAtomicRMWInvalidArrayTest =
    TestMetaFactoryVtable<FunctionBodyDecoderTestAtomicRMWInvalidArrayTest, tuple<ValueType, bool, SharedFlag>, usize>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableFunctionBodyDecoderTestAtomicRMWInvalidStructTest =
    TestMetaFactoryVtable<FunctionBodyDecoderTestAtomicRMWInvalidStructTest, tuple<ValueType, bool, SharedFlag>, usize>;

pub trait New<T>: Sized {
    unsafe fn new(parameter: T) -> Self;
}

pub trait NewPath: Sized {
    unsafe fn new(parameter: Ptr<path>) -> Self;
}

/// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
///
/// ParameterizedTestSuiteInfoBase is a generic interface
/// to ParameterizedTestSuiteInfo classes. ParameterizedTestSuiteInfoBase
/// accumulates test information provided by TEST_P macro invocations
/// and generators provided by INSTANTIATE_TEST_SUITE_P macro invocations
/// and uses that information to register all resulting test instances
/// in register_tests method. The ParameterizeTestSuiteRegistry class holds
/// a collection of pointers to the ParameterizedTestSuiteInfo objects
/// and calls register_tests() on each of them when asked.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedTestSuiteInfoBase {
    pub vptr: Ptr<rt::Table>,
}

impl ParameterizedTestSuiteInfoBase {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<ParameterizedTestSuiteInfoBaseVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {}

    /// Test suite id to verify identity.
    #[inline(always)]
    pub unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void> {
        Ptr::new(((*self.p().cast::<Ptr<ParameterizedTestSuiteInfoBaseVtable>>()).get_test_suite_type_id)(
            self.p().raw(),
        ))
    }

    /// UnitTest class invokes this method to register tests in this
    /// test suite right before running them in RUN_ALL_TESTS macro.
    /// This method should not be called more than once on any single
    /// instance of a ParameterizedTestSuiteInfoBase derived class.
    #[inline(always)]
    pub unsafe fn register_tests(&self) {
        ((*self.p().cast::<Ptr<ParameterizedTestSuiteInfoBaseVtable>>()).register_tests)(self.p().raw())
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(PARAMETERIZED_TEST_SUITE_INFO_BASE_VTABLE)) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedTestSuiteInfoBaseVtable {
    pub destroy: unsafe fn(*mut ParameterizedTestSuiteInfoBase),
    pub delete: unsafe fn(*mut ParameterizedTestSuiteInfoBase),
    pub get_test_suite_name: unsafe fn(*const ParameterizedTestSuiteInfoBase) -> *const string,
    pub get_test_suite_type_id: unsafe fn(*const ParameterizedTestSuiteInfoBase) -> *const rt::c_void,
    pub register_tests: unsafe fn(*mut ParameterizedTestSuiteInfoBase),
}

pub static PARAMETERIZED_TEST_SUITE_INFO_BASE_VTABLE: rt::Const<(rt::VTable<ParameterizedTestSuiteInfoBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ParameterizedTestSuiteInfoBaseVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_test_suite_name: |p0| rt::pure_virtual(),
            get_test_suite_type_id: |p0| rt::pure_virtual(),
            register_tests: |p0| rt::pure_virtual(),
        },
    },));

/// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
///
/// Report a the name of a test_suit as safe to ignore
/// as the side effect of construction of this type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkAsIgnored {
    pub _empty: u8,
}

/// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
///
/// ParameterizedTestSuiteInfo accumulates tests obtained from TEST_P
/// macro invocations for a particular test suite and generators
/// obtained from INSTANTIATE_TEST_SUITE_P macro invocations for that
/// test suite. It registers tests with all values generated by all
/// generators when asked.
/// class ParameterizedTestSuiteInfo
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedTestSuiteInfo<TestSuite, T> {
    pub base: ParameterizedTestSuiteInfoBase,
    pub test_suite_name: string,
    pub code_location: CodeLocation,
    pub tests: vector<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>,
        allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>>,
    >,
    pub instantiations: vector<InstantiationInfo<TestSuite, T>, allocator<InstantiationInfo<TestSuite, T>>>,
    pub _of: PhantomData<TestSuite>,
}

rt::derives!([TestSuite: Copy, T: Copy] ParameterizedTestSuiteInfo<TestSuite, T>, base: ParameterizedTestSuiteInfoBase);

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoFunctionBodyDecoderTestAtomicInvalid =
    ParameterizedTestSuiteInfo<FunctionBodyDecoderTestAtomicInvalid, tuple<ValueType, bool, SharedFlag>>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoFunctionBodyDecoderTestAtomicRMWInvalid =
    ParameterizedTestSuiteInfo<FunctionBodyDecoderTestAtomicRMWInvalid, tuple<ValueType, bool, SharedFlag>>;

/// LocalTestInfo structure keeps information about a single test registered
/// with TEST_P macro.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedTestSuiteInfoTestInfo<TestSuite, T> {
    pub test_base_name: string,
    pub test_meta_factory: unique_ptr<TestMetaFactoryBase<T>, default_delete<TestMetaFactoryBase<T>>>,
    pub code_location: CodeLocation,
    pub _of: PhantomData<(TestSuite, T)>,
}

impl<TestSuite: Copy, T: Copy> ParameterizedTestSuiteInfoTestInfo<TestSuite, T> {
    #[inline]
    pub unsafe fn new(
        a_test_base_name: Ptr<i8>,
        a_test_meta_factory: Ptr<TestMetaFactoryBase<T>>,
        a_code_location: Ptr<CodeLocation>,
    ) -> Self {
        Self {
            test_base_name: string::with_value(a_test_base_name, rt::zeroed!(allocator<i8>)),
            test_meta_factory: unique_ptr::with_ptr(a_test_meta_factory),
            code_location: CodeLocation::new_move(a_code_location),
            _of: PhantomData,
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy<U: Copy>(&self) {
        self.code_location.destroy();
        self.test_meta_factory.destroy::<U, (), (), U>();
        self.test_base_name.destroy();
    }
}

/// Records data received from INSTANTIATE_TEST_SUITE_P macros:
///  <Instantiation name, Sequence generator creation function,
///     Name generator function, Source file, Source line>
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstantiationInfo<TestSuite, T> {
    pub name: string,
    pub generator: Option<unsafe fn(*mut ParamGenerator<T>)>,
    pub name_func: Option<unsafe fn(*mut string, *const TestParamInfo<T>)>,
    pub file: Ptr<i8>,
    pub line: i32,
    pub _of: PhantomData<TestSuite>,
}

impl<TestSuite: Copy, T: Copy> InstantiationInfo<TestSuite, T> {
    #[inline]
    pub unsafe fn new(
        name_in: Ptr<string>,
        generator_in: Option<unsafe fn(*mut ParamGenerator<T>)>,
        name_func_in: Option<unsafe fn(*mut string, *const TestParamInfo<T>)>,
        file_in: Ptr<i8>,
        line_in: i32,
    ) -> Self {
        Self {
            name: string::new_move(name_in),
            generator: generator_in,
            name_func: name_func_in,
            file: file_in,
            line: line_in,
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            name: string::new_move(other.name.p()),
            generator: other.generator,
            name_func: other.name_func,
            file: other.file,
            line: other.line,
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.name.destroy(); }
}

impl<TestSuite: Copy, T: Copy> ParameterizedTestSuiteInfo<TestSuite, T> {
    /// Test suite base name for display purposes.
    #[inline]
    pub unsafe fn get_test_suite_name(&self) -> Ptr<string> { self.test_suite_name.p() }

    /// TEST_P macro uses add_test_pattern() to record information
    /// about a single test in a LocalTestInfo structure.
    /// test_suite_name is the base name of the test suite (without invocation
    /// prefix). test_base_name is the name of an individual test without
    /// parameter index. For the test SequenceA/FooTest.DoBar/1 FooTest is
    /// test suite base name and DoBar is test base name.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn add_test_pattern(
        &self,
        p1: Ptr<i8>,
        test_base_name: Ptr<i8>,
        meta_factory: Ptr<TestMetaFactoryBase<T>>,
        code_location: Ptr<CodeLocation>,
    ) where
        unique_ptr<
            ParameterizedTestSuiteInfoTestInfo<TestSuite, T>,
            default_delete<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>,
        >: rt::Destroy,
        __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>>: rt::Destroy,
        __shared_ptr_pointer<
            Ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>,
            shared_ptr_shared_ptr_default_delete<
                ParameterizedTestSuiteInfoTestInfo<TestSuite, T>,
                ParameterizedTestSuiteInfoTestInfo<TestSuite, T>,
            >,
            allocator<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>,
        >: NewWithCardinalityInterface<
                ParameterizedTestSuiteInfoTestInfo<TestSuite, T>,
                shared_ptr_shared_ptr_default_delete<
                    ParameterizedTestSuiteInfoTestInfo<TestSuite, T>,
                    ParameterizedTestSuiteInfoTestInfo<TestSuite, T>,
                >,
            >,
    {
        self.tests.emplace_back_with_arg_3::<Ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>, _>(Ptr::to(
            &mut rt::new_at(
                rt::operator_new(size_of::<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>())
                    .cast::<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>(),
                ParameterizedTestSuiteInfoTestInfo::<TestSuite, T>::new(
                    test_base_name,
                    meta_factory,
                    Ptr::to(&mut rt::scoped(CodeLocation::new_move(code_location)).0),
                ),
            ),
        ));
    }

    /// INSTANTIATE_TEST_SUITE_P macro uses AddGenerator() to record information
    /// about a generator.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn add_test_suite_instantiation(
        &self,
        instantiation_name: Ptr<string>,
        mut func: Option<unsafe fn(*mut ParamGenerator<T>)>,
        mut name_func: Option<unsafe fn(*mut string, *const TestParamInfo<T>)>,
        mut file: Ptr<i8>,
        mut line: i32,
    ) -> i32
    where
        __split_buffer<InstantiationInfo<TestSuite, T>>: rt::Destroy,
    {
        self.instantiations.emplace_back_ref_2::<string, Ptr<Option<unsafe fn(*mut ParamGenerator<T>)>>, Ptr<Ptr<i8>>, Ptr<i32>, Ptr<string>, Ptr<Option<unsafe fn(*mut ParamGenerator<T>)>>, Ptr<Option<unsafe fn(*mut string, *const TestParamInfo<T>)>>, Ptr<Ptr<i8>>, Ptr<i32>, Option<unsafe fn(*mut string, *const TestParamInfo<T>)>>(instantiation_name, func.p(), name_func.p(), file.p(), line.p());
        // Return value used only to run this method in namespace scope.
        0
    }

    /// UnitTest class invokes this method to register tests in this test suite
    /// right before running tests in RUN_ALL_TESTS macro.
    /// This method should not be called more than once on any single
    /// instance of a ParameterizedTestSuiteInfoBase derived class.
    /// UnitTest has a guard to prevent from calling this method more than once.
    /// register_tests
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn register_tests_5<U: Copy>(&self)
    where
        ValuesInIteratorRangeGeneratorIterator<T>: NewWithBase<T>,
        ParamIterator<T>: Eq,
        UniversalPrinter: Print<T>,
        Self: GetTestSuiteTypeId_5,
        ParameterizedTestFactory<U, T>: New<T>,
    {
        let mut generated_instantiations = false;
        rt::scoped!(string, test_suite_name = string::new());
        rt::scoped!(string, test_name = string::new());
        for test_info in rt::each(self.tests.begin_mut().__i, self.tests.end_mut().__i) {
            for instantiation in rt::each(self.instantiations.begin_mut().__i, self.instantiations.end_mut().__i) {
                let instantiation_name = instantiation.name.p();
                let mut generator = rt::room::<ParamGenerator<T>>();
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
                rt::object!(ParamIterator<T>, mut begin = generator.begin::<ValuesInIteratorRangeGenerator<T>, ()>());
                rt::object!(ParamIterator<T>, mut end = generator.end::<ValuesInIteratorRangeGenerator<T>, ()>());
                while begin.ne(end.p()) {
                    {
                        let param = begin.deref::<ValuesInIteratorRangeGeneratorIterator<T>>();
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
                                t_2 = print_to_string::<T, UniversalTersePrinter, UniversalPrinter>(param)
                            );
                            let a_2 = t_2.c_str();
                            rt::scoped!(CodeLocation, t_3 = CodeLocation::new_copy(test_info.code_location.p()));
                            make_and_register_test_info(
                                t.p(),
                                a,
                                /* type_param= */ Ptr::null(),
                                a_2,
                                t_3.p(),
                                <Self as GetTestSuiteTypeId_5>::get_test_suite_type_id(self),
                                SuiteApiResolver::<TestSuite>::get_set_up_case_or_suite(file, line),
                                SuiteApiResolver::<TestSuite>::get_tear_down_case_or_suite(file, line),
                                test_info
                                    .test_meta_factory
                                    .arrow()
                                    .cast::<TestMetaFactory<U, T>>()
                                    .create_test_factory(*param),
                            );
                        }
                        i = i.wrapping_add(1);
                    }
                    begin.inc::<ValuesInIteratorRangeGeneratorIterator<T>, (), (), (), (), ()>();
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

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn register_tests(&self)
    where
        ValuesInIteratorRangeGeneratorIterator<T>: NewWithBase<T>,
        ParamIterator<T>: Eq,
        UniversalPrinter: Print<Ptr<T>>,
        Self: GetTestSuiteTypeId,
    {
        let mut generated_instantiations = false;
        rt::scoped!(string, test_suite_name = string::new());
        rt::scoped!(string, test_name = string::new());
        for test_info in rt::each(self.tests.begin_mut().__i, self.tests.end_mut().__i) {
            for instantiation in rt::each(self.instantiations.begin_mut().__i, self.instantiations.end_mut().__i) {
                let instantiation_name = instantiation.name.p();
                let mut generator = rt::room::<ParamGenerator<T>>();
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
                rt::object!(ParamIterator<T>, mut begin = generator.begin::<ValuesInIteratorRangeGenerator<T>, ()>());
                rt::object!(ParamIterator<T>, mut end = generator.end::<ValuesInIteratorRangeGenerator<T>, ()>());
                while begin.ne(end.p()) {
                    {
                        let param = begin.deref::<ValuesInIteratorRangeGeneratorIterator<T>>();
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
                            rt::object!(string, t_2 = print_to_string_3::<Ptr<T>, UniversalPrinter>(param));
                            let a_2 = t_2.c_str();
                            rt::scoped!(CodeLocation, t_3 = CodeLocation::new_copy(test_info.code_location.p()));
                            make_and_register_test_info(
                                t.p(),
                                a,
                                /* type_param= */ Ptr::null(),
                                a_2,
                                t_3.p(),
                                <Self as GetTestSuiteTypeId>::get_test_suite_type_id(self),
                                SuiteApiResolver::<TestSuite>::get_set_up_case_or_suite(file, line),
                                SuiteApiResolver::<TestSuite>::get_tear_down_case_or_suite(file, line),
                                test_info.test_meta_factory.create_test_factory(*param),
                            );
                        }
                        i = i.wrapping_add(1);
                    }
                    begin.inc::<ValuesInIteratorRangeGeneratorIterator<T>, (), (), (), (), ()>();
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

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn register_tests_2<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(&self)
    where
        U: Begin<T, V> + End<T, V>,
        ParamIterator<T>: Eq,
        W: Current<T> + Advance<X, Y, Z, T2, T2_2>,
        UniversalPrinter: Print<Ptr<T>>,
        Self: GetTestSuiteTypeId_2,
        TestMetaFactoryBase<T>: CreateTestFactory<T>,
    {
        let mut generated_instantiations = false;
        rt::scoped!(string, test_suite_name = string::new());
        rt::scoped!(string, test_name = string::new());
        for test_info in rt::each(self.tests.begin_mut().__i, self.tests.end_mut().__i) {
            for instantiation in rt::each(self.instantiations.begin_mut().__i, self.instantiations.end_mut().__i) {
                let instantiation_name = instantiation.name.p();
                let mut generator = rt::room::<ParamGenerator<T>>();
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
                rt::object!(ParamIterator<T>, mut begin = generator.begin::<U, V>());
                rt::object!(ParamIterator<T>, mut end = generator.end::<U, V>());
                while begin.ne(end.p()) {
                    {
                        let param = begin.deref::<W>();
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
                            rt::object!(string, t_2 = print_to_string_3::<Ptr<T>, UniversalPrinter>(param));
                            let a_2 = t_2.c_str();
                            rt::scoped!(CodeLocation, t_3 = CodeLocation::new_copy(test_info.code_location.p()));
                            make_and_register_test_info(
                                t.p(),
                                a,
                                /* type_param= */ Ptr::null(),
                                a_2,
                                t_3.p(),
                                <Self as GetTestSuiteTypeId_2>::get_test_suite_type_id(self),
                                SuiteApiResolver::<TestSuite>::get_set_up_case_or_suite(file, line),
                                SuiteApiResolver::<TestSuite>::get_tear_down_case_or_suite(file, line),
                                <TestMetaFactoryBase<T> as CreateTestFactory<T>>::create_test_factory(
                                    &test_info.test_meta_factory,
                                    *param,
                                ),
                            );
                        }
                        i = i.wrapping_add(1);
                    }
                    begin.inc::<W, X, Y, Z, T2, T2_2>();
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

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn register_tests_3(&self)
    where
        ValuesInIteratorRangeGeneratorIterator<T>: NewWithBase<T>,
        ParamIterator<T>: Eq,
        UniversalPrinter: Print<T>,
        Self: GetTestSuiteTypeId_3,
        TestMetaFactoryBase<T>: CreateTestFactory<T>,
    {
        let mut generated_instantiations = false;
        rt::scoped!(string, test_suite_name = string::new());
        rt::scoped!(string, test_name = string::new());
        for test_info in rt::each(self.tests.begin_mut().__i, self.tests.end_mut().__i) {
            for instantiation in rt::each(self.instantiations.begin_mut().__i, self.instantiations.end_mut().__i) {
                let instantiation_name = instantiation.name.p();
                let mut generator = rt::room::<ParamGenerator<T>>();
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
                rt::object!(ParamIterator<T>, mut begin = generator.begin::<ValuesInIteratorRangeGenerator<T>, ()>());
                rt::object!(ParamIterator<T>, mut end = generator.end::<ValuesInIteratorRangeGenerator<T>, ()>());
                while begin.ne(end.p()) {
                    {
                        let param = begin.deref::<ValuesInIteratorRangeGeneratorIterator<T>>();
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
                                t_2 = print_to_string::<T, UniversalTersePrinter, UniversalPrinter>(param)
                            );
                            let a_2 = t_2.c_str();
                            rt::scoped!(CodeLocation, t_3 = CodeLocation::new_copy(test_info.code_location.p()));
                            make_and_register_test_info(
                                t.p(),
                                a,
                                /* type_param= */ Ptr::null(),
                                a_2,
                                t_3.p(),
                                <Self as GetTestSuiteTypeId_3>::get_test_suite_type_id(self),
                                SuiteApiResolver::<TestSuite>::get_set_up_case_or_suite(file, line),
                                SuiteApiResolver::<TestSuite>::get_tear_down_case_or_suite(file, line),
                                <TestMetaFactoryBase<T> as CreateTestFactory<T>>::create_test_factory(
                                    &test_info.test_meta_factory,
                                    *param,
                                ),
                            );
                        }
                        i = i.wrapping_add(1);
                    }
                    begin.inc::<ValuesInIteratorRangeGeneratorIterator<T>, (), (), (), (), ()>();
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

    #[inline]
    pub unsafe fn is_valid_param_name(name: Ptr<string>) -> bool {
        // Check for empty string
        if name.empty() {
            return false;
        }
        // Check for invalid characters
        for index in 0..name.size() {
            if !is_al_num(*name.index(index)) && *name.index(index) as u8 != b'_' {
                return false;
            }
        }
        true
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorTestWithParam<T>, T> {
    #[inline]
    pub unsafe fn register_tests_4<U: Copy>(&self)
    where
        ValuesInIteratorRangeGeneratorIterator<T>: NewWithBase<T>,
        ParamIterator<T>: Eq,
        Self: GetTestSuiteTypeId_4,
        ParameterizedTestFactory<U, T>: New<T>,
    {
        let mut generated_instantiations = false;
        rt::scoped!(string, test_suite_name = string::new());
        rt::scoped!(string, test_name = string::new());
        for test_info in rt::each(self.tests.begin_mut().__i, self.tests.end_mut().__i) {
            for instantiation in rt::each(self.instantiations.begin_mut().__i, self.instantiations.end_mut().__i) {
                let instantiation_name = instantiation.name.p();
                let mut generator = rt::room::<ParamGenerator<T>>();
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
                rt::object!(ParamIterator<T>, mut begin = generator.begin::<ValuesInIteratorRangeGenerator<T>, ()>());
                rt::object!(ParamIterator<T>, mut end = generator.end::<ValuesInIteratorRangeGenerator<T>, ()>());
                while begin.ne(end.p()) {
                    {
                        let param = begin.deref::<ValuesInIteratorRangeGeneratorIterator<T>>();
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
                            rt::object!(string, t_2 = print_to_string_4::<T>(param));
                            let a_2 = t_2.c_str();
                            rt::scoped!(CodeLocation, t_3 = CodeLocation::new_copy(test_info.code_location.p()));
                            make_and_register_test_info(t.p(), a, /* type_param= */ Ptr::null(), a_2, t_3.p(), <Self as GetTestSuiteTypeId_4>::get_test_suite_type_id(self), SuiteApiResolver::<TurboshaftInstructionSelectorTestWithParam<T>>::get_set_up_case_or_suite(file, line), SuiteApiResolver::<TurboshaftInstructionSelectorTestWithParam<T>>::get_tear_down_case_or_suite(file, line), test_info.test_meta_factory.arrow().cast::<TestMetaFactory<U, T>>().create_test_factory(*param));
                        }
                        i = i.wrapping_add(1);
                    }
                    begin.inc::<ValuesInIteratorRangeGeneratorIterator<T>, (), (), (), (), ()>();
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedTestSuiteInfoVtable<TestSuite, T> {
    pub destroy: unsafe fn(*mut ParameterizedTestSuiteInfo<TestSuite, T>),
    pub delete: unsafe fn(*mut ParameterizedTestSuiteInfo<TestSuite, T>),
    pub get_test_suite_name: unsafe fn(*const ParameterizedTestSuiteInfo<TestSuite, T>) -> *const string,
    pub get_test_suite_type_id: unsafe fn(*const ParameterizedTestSuiteInfo<TestSuite, T>) -> *const rt::c_void,
    pub register_tests: unsafe fn(*mut ParameterizedTestSuiteInfo<TestSuite, T>),
    pub _of: PhantomData<TestSuite>,
}

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoVtableFunctionBodyDecoderTestAtomicInvalid =
    ParameterizedTestSuiteInfoVtable<FunctionBodyDecoderTestAtomicInvalid, tuple<ValueType, bool, SharedFlag>>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoVtableFunctionBodyDecoderTestAtomicRMWInvalid =
    ParameterizedTestSuiteInfoVtable<FunctionBodyDecoderTestAtomicRMWInvalid, tuple<ValueType, bool, SharedFlag>>;

#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId> as GetTestSuiteTypeId_5: get_test_suite_type_id(&self) -> Ptr<rt::c_void> = Self::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<CommonSharedOperatorTest, SharedOperator> as GetTestSuiteTypeId: get_test_suite_type_id(&self) -> Ptr<rt::c_void> = Self::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator> as GetTestSuiteTypeId: get_test_suite_type_id(&self) -> Ptr<rt::c_void> = Self::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType> as GetTestSuiteTypeId_2: get_test_suite_type_id(&self) -> Ptr<rt::c_void> = Self::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<MachineStoreOperatorTest, TupleMachineRepresentationMachineRepresentation> as GetTestSuiteTypeId_2: get_test_suite_type_id(&self) -> Ptr<rt::c_void> = Self::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<SimplifiedElementAccessOperatorTest, ElementAccess> as GetTestSuiteTypeId: get_test_suite_type_id(&self) -> Ptr<rt::c_void> = Self::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<SimplifiedPureOperatorTest, PureOperator> as GetTestSuiteTypeId: get_test_suite_type_id(&self) -> Ptr<rt::c_void> = Self::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop> as GetTestSuiteTypeId: get_test_suite_type_id(&self) -> Ptr<rt::c_void> = Self::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType> as GetTestSuiteTypeId_3: get_test_suite_type_id(&self) -> Ptr<rt::c_void> = Self::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation> as GetTestSuiteTypeId_5: get_test_suite_type_id(&self) -> Ptr<rt::c_void> = Self::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorChangeInt32ToInt64Test, LoadWithToInt64Extension> as GetTestSuiteTypeId_5: get_test_suite_type_id(&self) -> Ptr<rt::c_void> = Self::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2> as GetTestSuiteTypeId_4: get_test_suite_type_id(&self) -> Ptr<rt::c_void> = Self::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess> as GetTestSuiteTypeId_3: get_test_suite_type_id(&self) -> Ptr<rt::c_void> = Self::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128> as GetTestSuiteTypeId_2: get_test_suite_type_id(&self) -> Ptr<rt::c_void> = Self::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle> as GetTestSuiteTypeId_4: get_test_suite_type_id(&self) -> Ptr<rt::c_void> = Self::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp> as GetTestSuiteTypeId: get_test_suite_type_id(&self) -> Ptr<rt::c_void> = Self::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest, ShuffleWithZeroInput> as GetTestSuiteTypeId_4: get_test_suite_type_id(&self) -> Ptr<rt::c_void> = Self::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants> as GetTestSuiteTypeId_4: get_test_suite_type_id(&self) -> Ptr<rt::c_void> = Self::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfoFunctionBodyDecoderTestAtomicInvalid as GetTestSuiteTypeId_2: get_test_suite_type_id(&self) -> Ptr<rt::c_void> = Self::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<FunctionBodyDecoderTestAtomicInvalidPacked, TupleValueTypeSharedFlagSharedFlagTag> as GetTestSuiteTypeId_2: get_test_suite_type_id(&self) -> Ptr<rt::c_void> = Self::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfoFunctionBodyDecoderTestAtomicRMWInvalid as GetTestSuiteTypeId_2: get_test_suite_type_id(&self) -> Ptr<rt::c_void> = Self::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType> as GetTestSuiteTypeId_3: get_test_suite_type_id(&self) -> Ptr<rt::c_void> = Self::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<FunctionBodyDecoderTestTable64, AddressType> as GetTestSuiteTypeId_3: get_test_suite_type_id(&self) -> Ptr<rt::c_void> = Self::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TrapHandlerTest, TrapHandlerStyle> as GetTestSuiteTypeId_3: get_test_suite_type_id(&self) -> Ptr<rt::c_void> = Self::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<WasmUseCounterTest, CompileType> as GetTestSuiteTypeId_3: get_test_suite_type_id(&self) -> Ptr<rt::c_void> = Self::get_test_suite_type_id);

pub trait CreateTestFactory<ParamType>: Sized {
    unsafe fn create_test_factory(&self, parameter: ParamType) -> Ptr<TestFactoryBase>;
}

pub trait GetTestSuiteTypeId_5: Sized {
    unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void>;
}

pub trait GetTestSuiteTypeId: Sized {
    unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void>;
}

pub trait GetTestSuiteTypeId_2: Sized {
    unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void>;
}

pub trait GetTestSuiteTypeId_3: Sized {
    unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void>;
}

pub trait GetTestSuiteTypeId_4: Sized {
    unsafe fn get_test_suite_type_id(&self) -> Ptr<rt::c_void>;
}

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicInvalid =
    ParameterizedTestSuiteInfoTestInfo<FunctionBodyDecoderTestAtomicInvalid, tuple<ValueType, bool, SharedFlag>>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicRMWInvalid =
    ParameterizedTestSuiteInfoTestInfo<FunctionBodyDecoderTestAtomicRMWInvalid, tuple<ValueType, bool, SharedFlag>>;

#[cfg(feature = "unittests")]
pub type InstantiationInfoFunctionBodyDecoderTestAtomicInvalid =
    InstantiationInfo<FunctionBodyDecoderTestAtomicInvalid, tuple<ValueType, bool, SharedFlag>>;

#[cfg(feature = "unittests")]
pub type InstantiationInfoFunctionBodyDecoderTestAtomicRMWInvalid =
    InstantiationInfo<FunctionBodyDecoderTestAtomicRMWInvalid, tuple<ValueType, bool, SharedFlag>>;

impl<TestSuite: Copy, T: Copy> NewWithZone<Ptr<InstantiationInfo<TestSuite, T>>, false, (), (), (), false>
    for InstantiationInfo<TestSuite, T>
{
    #[inline(always)]
    unsafe fn new(other: Ptr<InstantiationInfo<TestSuite, T>>) -> Self {
        InstantiationInfo::<TestSuite, T>::new_move(other)
    }
}

/// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
///
/// ParameterizedTestSuiteRegistry contains a map of
/// ParameterizedTestSuiteInfoBase classes accessed by test suite names. TEST_P
/// and INSTANTIATE_TEST_SUITE_P macros use it to locate their corresponding
/// ParameterizedTestSuiteInfo descriptors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedTestSuiteRegistry {
    pub test_suite_infos: vector<Ptr<ParameterizedTestSuiteInfoBase>, allocator<Ptr<ParameterizedTestSuiteInfoBase>>>,
    pub suite_name_to_info_index: UnorderedMapUsizeString,
}

impl ParameterizedTestSuiteRegistry {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { test_suite_infos: vector::new(), suite_name_to_info_index: UnorderedMapUsizeString::new() }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        for test_suite_info in rt::each(self.test_suite_infos.begin_mut().__i, self.test_suite_infos.end_mut().__i) {
            if !(*test_suite_info).is_null() {
                (*test_suite_info).delete();
            }
        }
        self.suite_name_to_info_index.destroy();
        self.test_suite_infos.destroy();
    }

    #[inline]
    pub unsafe fn register_tests(&self) {
        for test_suite_info in rt::each(self.test_suite_infos.begin_mut().__i, self.test_suite_infos.end_mut().__i) {
            (*test_suite_info).register_tests();
        }
    }
}

/// Keep track of what type-parameterized test suite are defined and
/// where as well as which are intatiated. This allows susequently
/// identifying suits that are defined but never used.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeParameterizedTestSuiteRegistry {
    pub suites: MapTypeParameterizedTestSuiteInfo,
}

impl TypeParameterizedTestSuiteRegistry {
    #[inline]
    pub unsafe fn construct(&self) { self.suites.construct(); }

    #[inline]
    pub unsafe fn destroy(&self) { self.suites.destroy(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeParameterizedTestSuiteInfo {
    pub code_location: CodeLocation,
    pub instantiated: bool,
}

impl TypeParameterizedTestSuiteInfo {
    #[inline]
    pub unsafe fn new(c: Ptr<CodeLocation>) -> Self {
        Self { code_location: CodeLocation::new_move(c), instantiated: false }
    }
}

impl rt::Destroy for TypeParameterizedTestSuiteInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeParameterizedTestSuiteInfo) { TypeParameterizedTestSuiteInfo::destroy(&*this) }
}

impl TypeParameterizedTestSuiteInfo {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { code_location: CodeLocation::new_move(other.code_location.p()), instantiated: other.instantiated }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { code_location: CodeLocation::new_copy(other.code_location.p()), instantiated: other.instantiated }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.code_location.destroy(); }
}

rt::forward!(TypeParameterizedTestSuiteInfo as NewWithZone<Ptr<TypeParameterizedTestSuiteInfo>, false, (), (), (), false>: new(other: Ptr<TypeParameterizedTestSuiteInfo>) -> Self = Self::new_move);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueArray<T> {
    pub v: T,
}

impl<Ts0: Copy> ValueArray<FlatTuple<Ts0>> {
    #[inline]
    pub unsafe fn new(v: Ts0, v_2: Ts0) -> Self {
        Self { v: FlatTuple::new(FlatTupleConstructTag { _empty: 0 }, v, v_2) }
    }

    #[inline]
    pub unsafe fn to_param_generator<T: Copy, U: Copy>(&self, ret: Ptr<ParamGenerator<T>>)
    where
        U: rt::Destroy,
        Self: MakeVector<U, T>,
        Ptr<ParamGenerator<T>>: ValuesIn<U>,
    {
        // NOLINT
        rt::object!(U, t => <Self as MakeVector<U, T>>::make_vector(self, t, rt::zeroed!(integer_sequence_2<usize>)));
        <Ptr<ParamGenerator<T>> as ValuesIn<U>>::values_in(ret, t);
    }

    #[inline]
    pub unsafe fn make_vector(&self, ret: Ptr<vector<Ts0, allocator<Ts0>>>, p1: integer_sequence_2<usize>)
    where
        VectorConstructTransaction<Ts0, allocator<Ts0>, vector<Ts0, allocator<Ts0>>>: rt::Destroy,
    {
        *ret.m() = vector::from_initializer_list(initializer_list::of(&[*self.v.get(), *self.v.get_1()]));
    }
}

impl<Ts0: Copy, Ts5: Copy> ValueArray<FlatTuple9<Ts0, Ts5>> {
    #[inline]
    pub unsafe fn new(v: Ts0, v_2: Ts0, v_3: Ts0, v_4: Ts0, v_5: Ts0, v_6: Ts5, v_7: Ts5, v_8: Ts5, v_9: Ts5) -> Self {
        Self { v: FlatTuple9::new(FlatTupleConstructTag { _empty: 0 }, v, v_2, v_3, v_4, v_5, v_6, v_7, v_8, v_9) }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_param_generator<T: Copy>(&self, ret: Ptr<ParamGenerator<T>>)
    where
        unique_ptr<ParamGeneratorInterface<T>, default_delete<ParamGeneratorInterface<T>>>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        Self: MakeVector_2<T>,
        __shared_ptr_pointer<
            Ptr<ParamGeneratorInterface<T>>,
            shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<T>, ParamGeneratorInterface<T>>,
            allocator<ParamGeneratorInterface<T>>,
        >: NewWithCardinalityInterface<
                ParamGeneratorInterface<T>,
                shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<T>, ParamGeneratorInterface<T>>,
            >,
        ValuesInIteratorRangeGenerator<T>: gtest_param_test::New<__wrap_iter<Ptr<T>>>,
    {
        // NOLINT
        rt::object!(vector<T, allocator<T>>, t => <Self as MakeVector_2<T>>::make_vector(self, t, rt::zeroed!(integer_sequence_9<usize>)));
        values_in_vector(ret, t);
    }
}

impl<Ts0: Copy> ValueArray<FlatTuple3<Ts0>> {
    #[inline]
    pub unsafe fn new(v: Ts0, v_2: Ts0, v_3: Ts0) -> Self {
        Self { v: FlatTuple3::new(FlatTupleConstructTag { _empty: 0 }, v, v_2, v_3) }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_param_generator(&self, ret: Ptr<ParamGenerator<Ts0>>)
    where
        VectorConstructTransaction<Ts0, allocator<Ts0>, vector<Ts0, allocator<Ts0>>>: rt::Destroy,
        unique_ptr<ParamGeneratorInterface<Ts0>, default_delete<ParamGeneratorInterface<Ts0>>>: rt::Destroy,
        vector<Ts0, allocator<Ts0>>: rt::Destroy,
        __shared_ptr_pointer<
            Ptr<ParamGeneratorInterface<Ts0>>,
            shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<Ts0>, ParamGeneratorInterface<Ts0>>,
            allocator<ParamGeneratorInterface<Ts0>>,
        >: NewWithCardinalityInterface<
                ParamGeneratorInterface<Ts0>,
                shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<Ts0>, ParamGeneratorInterface<Ts0>>,
            >,
        ValuesInIteratorRangeGenerator<Ts0>: gtest_param_test::New<__wrap_iter<Ptr<Ts0>>>,
    {
        // NOLINT
        rt::object!(vector<Ts0, allocator<Ts0>>, t = self.make_vector(rt::zeroed!(integer_sequence_3<usize>)));
        values_in_vector(ret, t);
    }

    #[inline]
    pub unsafe fn make_vector(&self, ret: Ptr<vector<Ts0, allocator<Ts0>>>, p1: integer_sequence_3<usize>)
    where
        VectorConstructTransaction<Ts0, allocator<Ts0>, vector<Ts0, allocator<Ts0>>>: rt::Destroy,
    {
        *ret.m() =
            vector::from_initializer_list(initializer_list::of(&[*self.v.get(), *self.v.get_1(), *self.v.get_2()]));
    }
}

impl<Ts0: Copy, Ts5: Copy> ValueArray<FlatTuple11<Ts0, Ts5>> {
    #[inline]
    pub unsafe fn new(
        v: Ts0,
        v_2: Ts0,
        v_3: Ts0,
        v_4: Ts0,
        v_5: Ts0,
        v_6: Ts5,
        v_7: Ts5,
        v_8: Ts5,
        v_9: Ts5,
        v_10: Ts5,
        v_11: Ts5,
    ) -> Self {
        Self {
            v: FlatTuple11::new(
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
            ),
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_param_generator<T: Copy>(&self, ret: Ptr<ParamGenerator<T>>)
    where
        unique_ptr<ParamGeneratorInterface<T>, default_delete<ParamGeneratorInterface<T>>>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        Self: MakeVector_3<T>,
        __shared_ptr_pointer<
            Ptr<ParamGeneratorInterface<T>>,
            shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<T>, ParamGeneratorInterface<T>>,
            allocator<ParamGeneratorInterface<T>>,
        >: NewWithCardinalityInterface<
                ParamGeneratorInterface<T>,
                shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<T>, ParamGeneratorInterface<T>>,
            >,
        ValuesInIteratorRangeGenerator<T>: gtest_param_test::New<__wrap_iter<Ptr<T>>>,
    {
        // NOLINT
        rt::object!(vector<T, allocator<T>>, t => <Self as MakeVector_3<T>>::make_vector(self, t, rt::zeroed!(integer_sequence_11)));
        values_in_vector(ret, t);
    }
}

impl<Ts0: Copy> ValueArray<FlatTuple4<Ts0>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_param_generator(&self, ret: Ptr<ParamGenerator<Ts0>>)
    where
        VectorConstructTransaction<Ts0, allocator<Ts0>, vector<Ts0, allocator<Ts0>>>: rt::Destroy,
        unique_ptr<ParamGeneratorInterface<Ts0>, default_delete<ParamGeneratorInterface<Ts0>>>: rt::Destroy,
        vector<Ts0, allocator<Ts0>>: rt::Destroy,
        __shared_ptr_pointer<
            Ptr<ParamGeneratorInterface<Ts0>>,
            shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<Ts0>, ParamGeneratorInterface<Ts0>>,
            allocator<ParamGeneratorInterface<Ts0>>,
        >: NewWithCardinalityInterface<
                ParamGeneratorInterface<Ts0>,
                shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<Ts0>, ParamGeneratorInterface<Ts0>>,
            >,
        ValuesInIteratorRangeGenerator<Ts0>: gtest_param_test::New<__wrap_iter<Ptr<Ts0>>>,
    {
        // NOLINT
        rt::object!(vector<Ts0, allocator<Ts0>>, t = self.make_vector(rt::zeroed!(integer_sequence_4<usize>)));
        values_in_vector(ret, t);
    }

    #[inline]
    pub unsafe fn make_vector(&self, ret: Ptr<vector<Ts0, allocator<Ts0>>>, p1: integer_sequence_4<usize>)
    where
        VectorConstructTransaction<Ts0, allocator<Ts0>, vector<Ts0, allocator<Ts0>>>: rt::Destroy,
    {
        *ret.m() = vector::from_initializer_list(initializer_list::of(&[
            *self.v.get(),
            *self.v.get_1(),
            *self.v.get_2(),
            *self.v.get_3(),
        ]));
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ValueArray<FlatTuple4<FlagAndName>> as gtest_param_test::NewWithValue<FlagAndName>: new(v: FlagAndName, v_2: FlagAndName, v_3: FlagAndName, v_4: FlagAndName) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ValueArray<FlatTuple4<MicrotaskQueueTestConfig>> as gtest_param_test::NewWithValue<MicrotaskQueueTestConfig>: new(v: MicrotaskQueueTestConfig, v_2: MicrotaskQueueTestConfig, v_3: MicrotaskQueueTestConfig, v_4: MicrotaskQueueTestConfig) -> Self = Self::new);

pub trait ValuesIn<Container>: Sized {
    unsafe fn values_in(ret: Self, container: Ptr<Container>);
}

pub trait MakeVector<T, T_2>: Sized {
    unsafe fn make_vector(&self, ret: Ptr<T>, p1: integer_sequence_2<usize>);
}

pub trait MakeVector_2<T>: Sized {
    unsafe fn make_vector(&self, ret: Ptr<vector<T, allocator<T>>>, p1: integer_sequence_9<usize>);
}

#[cfg(feature = "unittests")]
pub trait MakeVector_3<T>: Sized {
    unsafe fn make_vector(&self, ret: Ptr<vector<T, allocator<T>>>, p1: integer_sequence_11);
}

#[cfg(feature = "unittests")]
impl<T: Copy, Ts0: Copy, U: Copy> ToParamGenerator<T, U> for ValueArray<FlatTuple<Ts0>>
where
    U: rt::Destroy,
    Self: MakeVector<U, T>,
    Ptr<ParamGenerator<T>>: ValuesIn<U>,
{
    #[inline(always)]
    unsafe fn to_param_generator(&self, ret: Ptr<ParamGenerator<T>>) {
        ValueArray::<FlatTuple<Ts0>>::to_param_generator::<T, U>(self, ret)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Ts0: Copy, Ts5: Copy> ToParamGenerator<T, ()> for ValueArray<FlatTuple9<Ts0, Ts5>>
where
    unique_ptr<ParamGeneratorInterface<T>, default_delete<ParamGeneratorInterface<T>>>: rt::Destroy,
    vector<T, allocator<T>>: rt::Destroy,
    Self: MakeVector_2<T>,
    __shared_ptr_pointer<
        Ptr<ParamGeneratorInterface<T>>,
        shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<T>, ParamGeneratorInterface<T>>,
        allocator<ParamGeneratorInterface<T>>,
    >: NewWithCardinalityInterface<
            ParamGeneratorInterface<T>,
            shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<T>, ParamGeneratorInterface<T>>,
        >,
    ValuesInIteratorRangeGenerator<T>: gtest_param_test::New<__wrap_iter<Ptr<T>>>,
{
    #[inline(always)]
    unsafe fn to_param_generator(&self, ret: Ptr<ParamGenerator<T>>) {
        ValueArray::<FlatTuple9<Ts0, Ts5>>::to_param_generator::<T>(self, ret)
    }
}

#[cfg(feature = "unittests")]
impl<Ts0: Copy> ToParamGenerator<Ts0, ()> for ValueArray<FlatTuple3<Ts0>>
where
    VectorConstructTransaction<Ts0, allocator<Ts0>, vector<Ts0, allocator<Ts0>>>: rt::Destroy,
    unique_ptr<ParamGeneratorInterface<Ts0>, default_delete<ParamGeneratorInterface<Ts0>>>: rt::Destroy,
    vector<Ts0, allocator<Ts0>>: rt::Destroy,
    __shared_ptr_pointer<
        Ptr<ParamGeneratorInterface<Ts0>>,
        shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<Ts0>, ParamGeneratorInterface<Ts0>>,
        allocator<ParamGeneratorInterface<Ts0>>,
    >: NewWithCardinalityInterface<
            ParamGeneratorInterface<Ts0>,
            shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<Ts0>, ParamGeneratorInterface<Ts0>>,
        >,
    ValuesInIteratorRangeGenerator<Ts0>: gtest_param_test::New<__wrap_iter<Ptr<Ts0>>>,
{
    #[inline(always)]
    unsafe fn to_param_generator(&self, ret: Ptr<ParamGenerator<Ts0>>) {
        ValueArray::<FlatTuple3<Ts0>>::to_param_generator(self, ret)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Ts0: Copy, Ts5: Copy> ToParamGenerator<T, ()> for ValueArray<FlatTuple11<Ts0, Ts5>>
where
    unique_ptr<ParamGeneratorInterface<T>, default_delete<ParamGeneratorInterface<T>>>: rt::Destroy,
    vector<T, allocator<T>>: rt::Destroy,
    Self: MakeVector_3<T>,
    __shared_ptr_pointer<
        Ptr<ParamGeneratorInterface<T>>,
        shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<T>, ParamGeneratorInterface<T>>,
        allocator<ParamGeneratorInterface<T>>,
    >: NewWithCardinalityInterface<
            ParamGeneratorInterface<T>,
            shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<T>, ParamGeneratorInterface<T>>,
        >,
    ValuesInIteratorRangeGenerator<T>: gtest_param_test::New<__wrap_iter<Ptr<T>>>,
{
    #[inline(always)]
    unsafe fn to_param_generator(&self, ret: Ptr<ParamGenerator<T>>) {
        ValueArray::<FlatTuple11<Ts0, Ts5>>::to_param_generator::<T>(self, ret)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ValueArray<FlatTupleIndependentValueType> as ToParamGenerator<ValueType, ()>: to_param_generator(&self, ret: Ptr<ParamGenerator<ValueType>>) = Self::to_param_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValueArray<FlatTuple<bool>> as MakeVector<VectorBool, bool>: make_vector(&self, ret: Ptr<VectorBool>, p1: integer_sequence_2<usize>) = Self::make_vector_bool);
#[cfg(feature = "unittests")]
rt::forward!(ValueArray<FlatTuple<bool>> as MakeVector<vector<SharedFlag, allocator<SharedFlag>>, SharedFlag>: make_vector(&self, ret: Ptr<vector<SharedFlag, allocator<SharedFlag>>>, p1: integer_sequence_2<usize>) = Self::make_vector_shared_flag);
#[cfg(feature = "unittests")]
rt::forward!(ValueArray<FlatTuple9<i32, i32>> as MakeVector_2<i32>: make_vector(&self, ret: Ptr<vector<i32, allocator<i32>>>, p1: integer_sequence_9<usize>) = Self::make_vector);
#[cfg(feature = "unittests")]
rt::forward!(ValueArray<FlatTuple<SharedFlag>> as MakeVector<vector<SharedFlag, allocator<SharedFlag>>, SharedFlag>: make_vector(&self, ret: Ptr<vector<SharedFlag, allocator<SharedFlag>>>, p1: integer_sequence_2<usize>) = Self::make_vector);
#[cfg(feature = "unittests")]
rt::forward!(ValueArray<FlatTuple<WriteBarrierKind>> as MakeVector<vector<WriteBarrierKind, allocator<WriteBarrierKind>>, WriteBarrierKind>: make_vector(&self, ret: Ptr<vector<WriteBarrierKind, allocator<WriteBarrierKind>>>, p1: integer_sequence_2<usize>) = Self::make_vector);
#[cfg(feature = "unittests")]
rt::forward!(ValueArray<FlatTuple<AddressType>> as MakeVector<vector<AddressType, allocator<AddressType>>, AddressType>: make_vector(&self, ret: Ptr<vector<AddressType, allocator<AddressType>>>, p1: integer_sequence_2<usize>) = Self::make_vector);
#[cfg(feature = "unittests")]
rt::forward!(ValueArray<FlatTuple<TrapHandlerStyle>> as MakeVector<vector<TrapHandlerStyle, allocator<TrapHandlerStyle>>, TrapHandlerStyle>: make_vector(&self, ret: Ptr<vector<TrapHandlerStyle, allocator<TrapHandlerStyle>>>, p1: integer_sequence_2<usize>) = Self::make_vector);
#[cfg(feature = "unittests")]
rt::forward!(ValueArray<FlatTuple11<MachineType, MachineType>> as MakeVector_3<MachineType>: make_vector(&self, ret: Ptr<vector<MachineType, allocator<MachineType>>>, p1: integer_sequence_11) = Self::make_vector);
#[cfg(feature = "unittests")]
rt::forward!(ValueArray<FlatTuple11<IndependentValueType, IndependentHeapType>> as MakeVector_3<ValueType>: make_vector(&self, ret: Ptr<vector<ValueType, allocator<ValueType>>>, p1: integer_sequence_11) = Self::make_vector);
#[cfg(feature = "unittests")]
rt::forward!(ValueArray<FlatTuple9<IndependentValueType, IndependentHeapType>> as MakeVector_2<ValueType>: make_vector(&self, ret: Ptr<vector<ValueType, allocator<ValueType>>>, p1: integer_sequence_9<usize>) = Self::make_vector);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CartesianProductGenerator<T, U> {
    pub base: ParamGeneratorInterface<T>,
    pub generators: U,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy, U: Copy] CartesianProductGenerator<T, U>, base: ParamGeneratorInterface<T>);

#[cfg(feature = "unittests")]
pub type CartesianProductGeneratorBoolBool = CartesianProductGenerator<
    TupleBoolBool,
    TupleParamGeneratorParamGenerator<ParamGenerator<bool>, ParamGenerator<bool>>,
>;

#[cfg(feature = "unittests")]
pub type CartesianProductGeneratorTestCaseData = CartesianProductGenerator<
    TupleI32TestCaseData,
    TupleParamGeneratorParamGenerator<ParamGenerator<i32>, ParamGenerator<TestCaseData>>,
>;

#[cfg(feature = "unittests")]
pub type CartesianProductGeneratorMachineRepresentation = CartesianProductGenerator<
    TupleMachineRepresentationMachineRepresentation,
    TupleParamGeneratorParamGenerator<
        ParamGenerator<MachineRepresentation>,
        ParamGenerator<TupleMachineRepresentationWriteBarrierKind>,
    >,
>;

#[cfg(feature = "unittests")]
pub type CartesianProductGeneratorMachineType = CartesianProductGenerator<
    TupleMachineRepresentationMachineType,
    TupleParamGeneratorParamGenerator<ParamGenerator<MachineRepresentation>, ParamGenerator<MachineType>>,
>;

#[cfg(feature = "unittests")]
pub type CartesianProductGeneratorWriteBarrierKind = CartesianProductGenerator<
    TupleMachineRepresentationWriteBarrierKind,
    TupleParamGeneratorParamGenerator<ParamGenerator<MachineRepresentation>, ParamGenerator<WriteBarrierKind>>,
>;

#[cfg(feature = "unittests")]
pub type CartesianProductGeneratorI32 = CartesianProductGenerator<
    TupleParameterType,
    TupleParamGeneratorParamGenerator<ParamGenerator<ParameterType>, ParamGenerator<i32>>,
>;

#[cfg(feature = "unittests")]
pub type CartesianProductGeneratorBoolValueType =
    CartesianProductGenerator<tuple<ValueType, bool, SharedFlag>, TupleValueTypeParamGenerator>;

#[cfg(feature = "unittests")]
pub type CartesianProductGeneratorSharedFlag = CartesianProductGenerator<
    TupleValueTypeSharedFlagSharedFlagTag,
    TupleParamGeneratorParamGenerator<ParamGenerator<ValueType>, ParamGenerator<SharedFlag>>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CartesianProductGeneratorIteratorImpl<T, U> {
    pub base_: ParamIteratorInterface<T>,
    pub base: Ptr<ParamGeneratorInterface<T>>,
    pub begin: U,
    pub end: U,
    pub current: U,
    pub current_value: shared_ptr<T>,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy, U: Copy] CartesianProductGeneratorIteratorImpl<T, U>, base_: ParamIteratorInterface<T>);

impl<T: Copy, U: Copy> CartesianProductGeneratorIteratorImpl<T, U> {
    #[inline]
    pub unsafe fn base_generator(&self) -> Ptr<ParamGeneratorInterface<T>> { self.base }

    #[inline]
    pub unsafe fn clone(&self) -> Ptr<ParamIteratorInterface<T>>
    where
        Self: NewCopyUsize,
    {
        rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), <Self as NewCopyUsize>::new_copy(self.p()))
            .cast()
    }

    #[inline]
    pub unsafe fn current(&self) -> Ptr<T> { self.current_value.get() }
}

impl<T: Copy, T0: Copy, T1: Copy>
    CartesianProductGeneratorIteratorImpl<T, TupleParamIterator<ParamIterator<T0>, ParamIterator<T1>>>
{
    /// Advance should not be called on beyond-of-range iterators
    /// so no component iterators must be beyond end of range, either.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn advance<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(&self)
    where
        Self: AdvanceIfEnd<1, false, U, V> + ComputeCurrentValue<V>,
        W: Advance<X, Y, Y, (), ()>,
    {
        // Advance the last iterator.
        get_mut_param_iterator_1(self.current.p()).inc::<W, X, Y, Y, (), ()>();
        // if that reaches end, propagate that up.
        <Self as AdvanceIfEnd<1, false, U, V>>::advance_if_end(self);
        <Self as ComputeCurrentValue<V>>::compute_current_value(self);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn equals(&self, other: Ptr<ParamIteratorInterface<T>>) -> bool
    where
        ParamIterator<T0>: Eq,
        ParamIterator<T1>: Eq,
    {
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
        let typed_other = checked_downcast_to_actual_type::<
            CartesianProductGeneratorIteratorImpl<T, TupleParamIterator<ParamIterator<T0>, ParamIterator<T1>>>,
            _,
        >(other);
        // We must report iterators equal if they both point beyond their
        // respective ranges. That can happen in a variety of fashions,
        // so we have to consult at_end().
        if self.at_end() && typed_other.at_end() {
            return true;
        }
        let mut same = true;
        same = same
            && <ParamIterator<T0> as Eq>::eq(
                &(*get_copy_param_iterator_0(self.current.p())),
                get_copy_param_iterator_0(typed_other.current.p()),
            );
        let dummy: [bool; 2] = [same, {
            same = same
                && <ParamIterator<T1> as Eq>::eq(
                    &(*get_copy_param_iterator_1(self.current.p())),
                    get_copy_param_iterator_1(typed_other.current.p()),
                );
            same
        }];
        same
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn advance_if_end<const THIS_I: usize, U: Copy, const N: bool, V: Copy, W: Copy>(&self)
    where
        Ptr<TupleParamIterator<ParamIterator<T0>, ParamIterator<T1>>>: Get<U, THIS_I>,
        ParamIterator<U>: Eq,
        V: Clone_<U>,
        ParamIterator<T0>: Eq,
        ValuesInIteratorRangeGeneratorIterator<T0, W>: NewCopy + Advance<(), (), (), (), ()>,
    {
        if (*<Ptr<TupleParamIterator<ParamIterator<T0>, ParamIterator<T1>>> as Get<U, THIS_I>>::get(self.current.p()))
            .ne(<Ptr<TupleParamIterator<ParamIterator<T0>, ParamIterator<T1>>> as Get<U, THIS_I>>::get(self.end.p()))
        {
            return;
        }
        let last = N;
        if last {
            // We are done. Nothing else to propagate.
            return;
        }
        <Ptr<TupleParamIterator<ParamIterator<T0>, ParamIterator<T1>>> as Get<U, THIS_I>>::get(self.current.p())
            .assign::<V>(<Ptr<TupleParamIterator<ParamIterator<T0>, ParamIterator<T1>>> as Get<U, THIS_I>>::get(
                self.begin.p(),
            ));
        get_mut_param_iterator_0(self.current.p())
            .inc::<ValuesInIteratorRangeGeneratorIterator<T0, W>, (), (), (), (), ()>();
        Self::advance_if_end::<0, T0, true, ValuesInIteratorRangeGeneratorIterator<T0, W>, W>(self);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn compute_current_value<U: Copy, V: Copy>(&self)
    where
        __allocation_guard<allocator<__shared_ptr_emplace<T>>, __shared_ptr_emplace<T>>: rt::Destroy,
        ParamIterator<T0>: Eq,
        ParamIterator<T1>: Eq,
        ValuesInIteratorRangeGeneratorIterator<T0, U>: Current<T0>,
        V: Current<T1>,
        __shared_ptr_emplace<T>: ConstructWithValueWasmWrapperHandle<T, T0, T1, Ptr<T0>, Ptr<T1>>,
    {
        if !self.at_end() {
            self.current_value.assign_move(Ptr::to(
                &mut rt::scoped({
                    let p = (*get_mut_param_iterator_0(self.current.p()))
                        .deref::<ValuesInIteratorRangeGeneratorIterator<T0, U>>();
                    let p_2 = (*get_mut_param_iterator_1(self.current.p())).deref::<V>();
                    make_shared_with_2_args::<T, Ptr<T0>, Ptr<T1>, _, _>(*p, *p_2)
                })
                .0,
            ));
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn at_end(&self) -> bool
    where
        ParamIterator<T0>: Eq,
        ParamIterator<T1>: Eq,
    {
        let mut at_end = false;
        at_end = at_end
            || <ParamIterator<T0> as Eq>::eq(
                &(*get_copy_param_iterator_0(self.current.p())),
                get_copy_param_iterator_0(self.end.p()),
            );
        let dummy: [bool; 2] = [at_end, {
            at_end = at_end
                || <ParamIterator<T1> as Eq>::eq(
                    &(*get_copy_param_iterator_1(self.current.p())),
                    get_copy_param_iterator_1(self.end.p()),
                );
            at_end
        }];
        at_end
    }
}

#[cfg(feature = "unittests")]
impl CartesianProductGeneratorIteratorImplBoolValueType {
    #[inline]
    pub unsafe fn advance_if_end<
        const THIS_I: usize,
        T: Copy,
        const N: bool,
        U: Copy,
        V: Copy,
        const M: usize,
        const K: bool,
        W: Copy,
    >(
        &self,
    ) where
        Ptr<TupleValueTypeParamIterator>: GetI8<ParamIterator<T>, THIS_I, ParamIterator<ValueType>, ParamIterator<bool>, ParamIterator<SharedFlag>>
            + GetI8<ParamIterator<V>, M, ParamIterator<ValueType>, ParamIterator<bool>, ParamIterator<SharedFlag>>,
        ParamIterator<T>: Eq,
        ValuesInIteratorRangeGeneratorIterator<T, U>: NewCopy,
        ParamIterator<V>: Eq,
        ValuesInIteratorRangeGeneratorIterator<V, W>: NewCopy + Advance<(), (), (), (), ()>,
    {
        if (*<Ptr<TupleValueTypeParamIterator> as GetI8<
            ParamIterator<T>,
            THIS_I,
            ParamIterator<ValueType>,
            ParamIterator<bool>,
            ParamIterator<SharedFlag>,
        >>::get(self.current.p()))
        .ne(<Ptr<TupleValueTypeParamIterator> as GetI8<
            ParamIterator<T>,
            THIS_I,
            ParamIterator<ValueType>,
            ParamIterator<bool>,
            ParamIterator<SharedFlag>,
        >>::get(self.end.p()))
        {
            return;
        }
        let last = N;
        if last {
            // We are done. Nothing else to propagate.
            return;
        }
        <Ptr<TupleValueTypeParamIterator> as GetI8<
            ParamIterator<T>,
            THIS_I,
            ParamIterator<ValueType>,
            ParamIterator<bool>,
            ParamIterator<SharedFlag>,
        >>::get(self.current.p())
        .assign::<ValuesInIteratorRangeGeneratorIterator<T, U>>(<Ptr<TupleValueTypeParamIterator> as GetI8<
            ParamIterator<T>,
            THIS_I,
            ParamIterator<ValueType>,
            ParamIterator<bool>,
            ParamIterator<SharedFlag>,
        >>::get(self.begin.p()));
        <Ptr<TupleValueTypeParamIterator> as GetI8<
            ParamIterator<V>,
            M,
            ParamIterator<ValueType>,
            ParamIterator<bool>,
            ParamIterator<SharedFlag>,
        >>::get(self.current.p())
        .inc::<ValuesInIteratorRangeGeneratorIterator<V, W>, (), (), (), (), ()>();
        Self::advance_if_end::<M, V, K, W, ValueType, 0, true, __wrap_iter<Ptr<ValueType>>>(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CartesianProductGeneratorIteratorImplVtable<T, U> {
    pub destroy: unsafe fn(*mut CartesianProductGeneratorIteratorImpl<T, U>),
    pub delete: unsafe fn(*mut CartesianProductGeneratorIteratorImpl<T, U>),
    pub base_generator:
        unsafe fn(*const CartesianProductGeneratorIteratorImpl<T, U>) -> *const ParamGeneratorInterface<T>,
    pub advance: unsafe fn(*mut CartesianProductGeneratorIteratorImpl<T, U>),
    pub clone: unsafe fn(*const CartesianProductGeneratorIteratorImpl<T, U>) -> *mut ParamIteratorInterface<T>,
    pub current: unsafe fn(*const CartesianProductGeneratorIteratorImpl<T, U>) -> *const T,
    pub equals: unsafe fn(*const CartesianProductGeneratorIteratorImpl<T, U>, *const ParamIteratorInterface<T>) -> bool,
}

impl<T: Copy, U: Copy> CartesianProductGenerator<T, U> {
    #[inline]
    pub unsafe fn begin<V: Copy>(&self) -> Ptr<ParamIteratorInterface<T>>
    where
        CartesianProductGeneratorIteratorImpl<T, V>: Construct<T, U>,
    {
        let p = rt::operator_new(size_of::<CartesianProductGeneratorIteratorImpl<T, V>>())
            .cast::<CartesianProductGeneratorIteratorImpl<T, V>>();
        <CartesianProductGeneratorIteratorImpl<T, V> as Construct<T, U>>::construct(
            &p,
            self.p().cast(),
            self.generators.p(),
            false,
        );
        p.cast()
    }

    #[inline]
    pub unsafe fn end<V: Copy>(&self) -> Ptr<ParamIteratorInterface<T>>
    where
        CartesianProductGeneratorIteratorImpl<T, V>: Construct<T, U>,
    {
        let p = rt::operator_new(size_of::<CartesianProductGeneratorIteratorImpl<T, V>>())
            .cast::<CartesianProductGeneratorIteratorImpl<T, V>>();
        <CartesianProductGeneratorIteratorImpl<T, V> as Construct<T, U>>::construct(
            &p,
            self.p().cast(),
            self.generators.p(),
            true,
        );
        p.cast()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CartesianProductGeneratorVtable<T, U> {
    pub destroy: unsafe fn(*mut CartesianProductGenerator<T, U>),
    pub delete: unsafe fn(*mut CartesianProductGenerator<T, U>),
    pub begin: unsafe fn(*const CartesianProductGenerator<T, U>) -> *mut ParamIteratorInterface<T>,
    pub end: unsafe fn(*const CartesianProductGenerator<T, U>) -> *mut ParamIteratorInterface<T>,
    pub _of: PhantomData<T>,
}

#[cfg(feature = "unittests")]
pub type CartesianProductGeneratorVtableBoolBool = CartesianProductGeneratorVtable<
    TupleBoolBool,
    TupleParamGeneratorParamGenerator<ParamGenerator<bool>, ParamGenerator<bool>>,
>;

#[cfg(feature = "unittests")]
pub type CartesianProductGeneratorVtableTestCaseData = CartesianProductGeneratorVtable<
    TupleI32TestCaseData,
    TupleParamGeneratorParamGenerator<ParamGenerator<i32>, ParamGenerator<TestCaseData>>,
>;

#[cfg(feature = "unittests")]
pub type CartesianProductGeneratorVtableMachineRepresentation = CartesianProductGeneratorVtable<
    TupleMachineRepresentationMachineRepresentation,
    TupleParamGeneratorParamGenerator<
        ParamGenerator<MachineRepresentation>,
        ParamGenerator<TupleMachineRepresentationWriteBarrierKind>,
    >,
>;

#[cfg(feature = "unittests")]
pub type CartesianProductGeneratorVtableMachineType = CartesianProductGeneratorVtable<
    TupleMachineRepresentationMachineType,
    TupleParamGeneratorParamGenerator<ParamGenerator<MachineRepresentation>, ParamGenerator<MachineType>>,
>;

#[cfg(feature = "unittests")]
pub type CartesianProductGeneratorVtableWriteBarrierKind = CartesianProductGeneratorVtable<
    TupleMachineRepresentationWriteBarrierKind,
    TupleParamGeneratorParamGenerator<ParamGenerator<MachineRepresentation>, ParamGenerator<WriteBarrierKind>>,
>;

#[cfg(feature = "unittests")]
pub type CartesianProductGeneratorVtableI32 = CartesianProductGeneratorVtable<
    TupleParameterType,
    TupleParamGeneratorParamGenerator<ParamGenerator<ParameterType>, ParamGenerator<i32>>,
>;

#[cfg(feature = "unittests")]
pub type CartesianProductGeneratorVtableBoolValueType =
    CartesianProductGeneratorVtable<tuple<ValueType, bool, SharedFlag>, TupleValueTypeParamGenerator>;

#[cfg(feature = "unittests")]
pub type CartesianProductGeneratorVtableSharedFlag = CartesianProductGeneratorVtable<
    TupleValueTypeSharedFlagSharedFlagTag,
    TupleParamGeneratorParamGenerator<ParamGenerator<ValueType>, ParamGenerator<SharedFlag>>,
>;

#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorBoolBool as NewWithValueBool<bool, bool>: new(g: Ptr<TupleParamGeneratorParamGenerator<ParamGenerator<bool>, ParamGenerator<bool>>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorTestCaseData as NewWithValue<i32, TestCaseData>: new(g: Ptr<TupleParamGeneratorParamGenerator<ParamGenerator<i32>, ParamGenerator<TestCaseData>>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorMachineRepresentation as NewWithValue<MachineRepresentation, TupleMachineRepresentationWriteBarrierKind>: new(g: Ptr<TupleParamGeneratorParamGenerator<ParamGenerator<MachineRepresentation>, ParamGenerator<TupleMachineRepresentationWriteBarrierKind>>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorMachineType as NewWithValueBool<MachineRepresentation, MachineType>: new(g: Ptr<TupleParamGeneratorParamGenerator<ParamGenerator<MachineRepresentation>, ParamGenerator<MachineType>>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorWriteBarrierKind as NewWithValue<MachineRepresentation, WriteBarrierKind>: new(g: Ptr<TupleParamGeneratorParamGenerator<ParamGenerator<MachineRepresentation>, ParamGenerator<WriteBarrierKind>>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorI32 as NewWithValueBool<ParameterType, i32>: new(g: Ptr<TupleParamGeneratorParamGenerator<ParamGenerator<ParameterType>, ParamGenerator<i32>>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorSharedFlag as NewWithValue<ValueType, SharedFlag>: new(g: Ptr<TupleParamGeneratorParamGenerator<ParamGenerator<ValueType>, ParamGenerator<SharedFlag>>>) -> Self = Self::new);

pub trait Construct<T, U>: Sized {
    unsafe fn construct(&self, base: Ptr<ParamGeneratorInterface<T>>, generators: Ptr<U>, is_end: bool);
}

impl<T: Copy, U: Copy, V: Copy> Begin<T, V> for CartesianProductGenerator<T, U>
where
    CartesianProductGeneratorIteratorImpl<T, V>: Construct<T, U>,
{
    #[inline(always)]
    unsafe fn begin(&self) -> Ptr<ParamIteratorInterface<T>> { CartesianProductGenerator::<T, U>::begin::<V>(self) }
}

impl<T: Copy, U: Copy, V: Copy> End<T, V> for CartesianProductGenerator<T, U>
where
    CartesianProductGeneratorIteratorImpl<T, V>: Construct<T, U>,
{
    #[inline(always)]
    unsafe fn end(&self) -> Ptr<ParamIteratorInterface<T>> { CartesianProductGenerator::<T, U>::end::<V>(self) }
}

#[cfg(feature = "unittests")]
pub type CartesianProductGeneratorIteratorImplBoolBool =
    CartesianProductGeneratorIteratorImpl<TupleBoolBool, TupleParamIterator<ParamIterator<bool>, ParamIterator<bool>>>;

#[cfg(feature = "unittests")]
pub type CartesianProductGeneratorIteratorImplTestCaseData = CartesianProductGeneratorIteratorImpl<
    TupleI32TestCaseData,
    TupleParamIterator<ParamIterator<i32>, ParamIterator<TestCaseData>>,
>;

#[cfg(feature = "unittests")]
pub type CartesianProductGeneratorIteratorImplMachineRepresentation = CartesianProductGeneratorIteratorImpl<
    TupleMachineRepresentationMachineRepresentation,
    TupleParamIterator<ParamIterator<MachineRepresentation>, ParamIterator<TupleMachineRepresentationWriteBarrierKind>>,
>;

#[cfg(feature = "unittests")]
pub type CartesianProductGeneratorIteratorImplMachineType = CartesianProductGeneratorIteratorImpl<
    TupleMachineRepresentationMachineType,
    TupleParamIterator<ParamIterator<MachineRepresentation>, ParamIterator<MachineType>>,
>;

#[cfg(feature = "unittests")]
pub type CartesianProductGeneratorIteratorImplWriteBarrierKind = CartesianProductGeneratorIteratorImpl<
    TupleMachineRepresentationWriteBarrierKind,
    TupleParamIterator<ParamIterator<MachineRepresentation>, ParamIterator<WriteBarrierKind>>,
>;

#[cfg(feature = "unittests")]
pub type CartesianProductGeneratorIteratorImplI32 = CartesianProductGeneratorIteratorImpl<
    TupleParameterType,
    TupleParamIterator<ParamIterator<ParameterType>, ParamIterator<i32>>,
>;

#[cfg(feature = "unittests")]
pub type CartesianProductGeneratorIteratorImplBoolValueType =
    CartesianProductGeneratorIteratorImpl<tuple<ValueType, bool, SharedFlag>, TupleValueTypeParamIterator>;

#[cfg(feature = "unittests")]
pub type CartesianProductGeneratorIteratorImplSharedFlag = CartesianProductGeneratorIteratorImpl<
    TupleValueTypeSharedFlagSharedFlagTag,
    TupleParamIterator<ParamIterator<ValueType>, ParamIterator<SharedFlag>>,
>;

#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplBoolBool as NewCopyUsize: new_copy(other: Ptr<CartesianProductGeneratorIteratorImplBoolBool>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplTestCaseData as NewCopyUsize: new_copy(other: Ptr<CartesianProductGeneratorIteratorImplTestCaseData>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplMachineRepresentation as NewCopyUsize: new_copy(other: Ptr<CartesianProductGeneratorIteratorImplMachineRepresentation>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplMachineType as NewCopyUsize: new_copy(other: Ptr<CartesianProductGeneratorIteratorImplMachineType>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplWriteBarrierKind as NewCopyUsize: new_copy(other: Ptr<CartesianProductGeneratorIteratorImplWriteBarrierKind>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplI32 as NewCopyUsize: new_copy(other: Ptr<CartesianProductGeneratorIteratorImplI32>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplBoolValueType as NewCopyUsize: new_copy(other: Ptr<CartesianProductGeneratorIteratorImplBoolValueType>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplSharedFlag as NewCopyUsize: new_copy(other: Ptr<CartesianProductGeneratorIteratorImplSharedFlag>) -> Self = Self::new_copy);

#[cfg(feature = "unittests")]
pub type IteratorImplVtableBoolBool = CartesianProductGeneratorIteratorImplVtable<
    TupleBoolBool,
    TupleParamIterator<ParamIterator<bool>, ParamIterator<bool>>,
>;

#[cfg(feature = "unittests")]
pub type IteratorImplVtableTestCaseData = CartesianProductGeneratorIteratorImplVtable<
    TupleI32TestCaseData,
    TupleParamIterator<ParamIterator<i32>, ParamIterator<TestCaseData>>,
>;

#[cfg(feature = "unittests")]
pub type IteratorImplVtableMachineRepresentation = CartesianProductGeneratorIteratorImplVtable<
    TupleMachineRepresentationMachineRepresentation,
    TupleParamIterator<ParamIterator<MachineRepresentation>, ParamIterator<TupleMachineRepresentationWriteBarrierKind>>,
>;

#[cfg(feature = "unittests")]
pub type IteratorImplVtableMachineType = CartesianProductGeneratorIteratorImplVtable<
    TupleMachineRepresentationMachineType,
    TupleParamIterator<ParamIterator<MachineRepresentation>, ParamIterator<MachineType>>,
>;

#[cfg(feature = "unittests")]
pub type IteratorImplVtableWriteBarrierKind = CartesianProductGeneratorIteratorImplVtable<
    TupleMachineRepresentationWriteBarrierKind,
    TupleParamIterator<ParamIterator<MachineRepresentation>, ParamIterator<WriteBarrierKind>>,
>;

#[cfg(feature = "unittests")]
pub type IteratorImplVtableI32 = CartesianProductGeneratorIteratorImplVtable<
    TupleParameterType,
    TupleParamIterator<ParamIterator<ParameterType>, ParamIterator<i32>>,
>;

#[cfg(feature = "unittests")]
pub type IteratorImplVtableBoolValueType =
    CartesianProductGeneratorIteratorImplVtable<tuple<ValueType, bool, SharedFlag>, TupleValueTypeParamIterator>;

#[cfg(feature = "unittests")]
pub type IteratorImplVtableSharedFlag = CartesianProductGeneratorIteratorImplVtable<
    TupleValueTypeSharedFlagSharedFlagTag,
    TupleParamIterator<ParamIterator<ValueType>, ParamIterator<SharedFlag>>,
>;

#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplBoolBool as Construct<TupleBoolBool, TupleParamGeneratorParamGenerator<ParamGenerator<bool>, ParamGenerator<bool>>>: construct(&self, base: Ptr<ParamGeneratorInterface<TupleBoolBool>>, generators: Ptr<TupleParamGeneratorParamGenerator<ParamGenerator<bool>, ParamGenerator<bool>>>, is_end: bool) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplTestCaseData as Construct<TupleI32TestCaseData, TupleParamGeneratorParamGenerator<ParamGenerator<i32>, ParamGenerator<TestCaseData>>>: construct(&self, base: Ptr<ParamGeneratorInterface<TupleI32TestCaseData>>, generators: Ptr<TupleParamGeneratorParamGenerator<ParamGenerator<i32>, ParamGenerator<TestCaseData>>>, is_end: bool) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplMachineRepresentation as Construct<TupleMachineRepresentationMachineRepresentation, TupleParamGeneratorParamGenerator<ParamGenerator<MachineRepresentation>, ParamGenerator<TupleMachineRepresentationWriteBarrierKind>>>: construct(&self, base: Ptr<ParamGeneratorInterface<TupleMachineRepresentationMachineRepresentation>>, generators: Ptr<TupleParamGeneratorParamGenerator<ParamGenerator<MachineRepresentation>, ParamGenerator<TupleMachineRepresentationWriteBarrierKind>>>, is_end: bool) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplMachineType as Construct<TupleMachineRepresentationMachineType, TupleParamGeneratorParamGenerator<ParamGenerator<MachineRepresentation>, ParamGenerator<MachineType>>>: construct(&self, base: Ptr<ParamGeneratorInterface<TupleMachineRepresentationMachineType>>, generators: Ptr<TupleParamGeneratorParamGenerator<ParamGenerator<MachineRepresentation>, ParamGenerator<MachineType>>>, is_end: bool) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplWriteBarrierKind as Construct<TupleMachineRepresentationWriteBarrierKind, TupleParamGeneratorParamGenerator<ParamGenerator<MachineRepresentation>, ParamGenerator<WriteBarrierKind>>>: construct(&self, base: Ptr<ParamGeneratorInterface<TupleMachineRepresentationWriteBarrierKind>>, generators: Ptr<TupleParamGeneratorParamGenerator<ParamGenerator<MachineRepresentation>, ParamGenerator<WriteBarrierKind>>>, is_end: bool) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplI32 as Construct<TupleParameterType, TupleParamGeneratorParamGenerator<ParamGenerator<ParameterType>, ParamGenerator<i32>>>: construct(&self, base: Ptr<ParamGeneratorInterface<TupleParameterType>>, generators: Ptr<TupleParamGeneratorParamGenerator<ParamGenerator<ParameterType>, ParamGenerator<i32>>>, is_end: bool) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplBoolValueType as Construct<tuple<ValueType, bool, SharedFlag>, TupleValueTypeParamGenerator>: construct(&self, base: Ptr<ParamGeneratorInterface<tuple<ValueType, bool, SharedFlag>>>, generators: Ptr<TupleValueTypeParamGenerator>, is_end: bool) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplSharedFlag as Construct<TupleValueTypeSharedFlagSharedFlagTag, TupleParamGeneratorParamGenerator<ParamGenerator<ValueType>, ParamGenerator<SharedFlag>>>: construct(&self, base: Ptr<ParamGeneratorInterface<TupleValueTypeSharedFlagSharedFlagTag>>, generators: Ptr<TupleParamGeneratorParamGenerator<ParamGenerator<ValueType>, ParamGenerator<SharedFlag>>>, is_end: bool) = Self::construct);

pub trait AdvanceIfEnd<const THIS_I: usize, const N: bool, T, U>: Sized {
    unsafe fn advance_if_end(&self);
}

pub trait ComputeCurrentValue<T>: Sized {
    unsafe fn compute_current_value(&self);
}

#[cfg(feature = "unittests")]
impl<T: Copy, T0: Copy, T1: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> Advance<U, V, W, X, Y>
    for CartesianProductGeneratorIteratorImpl<T, TupleParamIterator<ParamIterator<T0>, ParamIterator<T1>>>
where
    Self: AdvanceIfEnd<1, false, U, V> + ComputeCurrentValue<V>,
    W: Advance<X, Y, Y, (), ()>,
{
    #[inline(always)]
    unsafe fn advance(&self) {
        CartesianProductGeneratorIteratorImpl::<T, TupleParamIterator<ParamIterator<T0>, ParamIterator<T1>>>::advance::<
            U,
            V,
            W,
            X,
            Y,
        >(self)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplBoolValueType as Advance<(), (), (), (), ()>: advance(&self) = Self::advance);

pub trait NewCopyUsize: Sized {
    unsafe fn new_copy(other: Ptr<Self>) -> Self;
}

impl<T: Copy, U: Copy> Clone_<T> for CartesianProductGeneratorIteratorImpl<T, U>
where
    Self: NewCopyUsize,
{
    #[inline(always)]
    unsafe fn clone(&self) -> Ptr<ParamIteratorInterface<T>> {
        CartesianProductGeneratorIteratorImpl::<T, U>::clone(self)
    }
}

impl<T: Copy, U: Copy> Current<T> for CartesianProductGeneratorIteratorImpl<T, U> {
    #[inline(always)]
    unsafe fn current(&self) -> Ptr<T> { CartesianProductGeneratorIteratorImpl::<T, U>::current(self) }
}

#[cfg(feature = "unittests")]
impl<T: Copy, T0: Copy, T1: Copy> Equals<T>
    for CartesianProductGeneratorIteratorImpl<T, TupleParamIterator<ParamIterator<T0>, ParamIterator<T1>>>
where
    ParamIterator<T0>: Eq,
    ParamIterator<T1>: Eq,
{
    #[inline(always)]
    unsafe fn equals(&self, other: Ptr<ParamIteratorInterface<T>>) -> bool {
        CartesianProductGeneratorIteratorImpl::<T, TupleParamIterator<ParamIterator<T0>, ParamIterator<T1>>>::equals(
            self, other,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplBoolValueType as Equals<tuple<ValueType, bool, SharedFlag>>: equals(&self, other: Ptr<ParamIteratorInterface<tuple<ValueType, bool, SharedFlag>>>) -> bool = Self::equals);

pub trait Get<T, const IP: usize>: Sized {
    unsafe fn get(__t: Self) -> Ptr<ParamIterator<T>>;
}

#[cfg(feature = "unittests")]
impl<const N: usize, const M: bool> AdvanceIfEnd<N, M, (), ()> for CartesianProductGeneratorIteratorImplBoolBool
where
    Ptr<TupleParamIterator<ParamIterator<bool>, ParamIterator<bool>>>: Get<bool, N>,
{
    #[inline(always)]
    unsafe fn advance_if_end(&self) {
        CartesianProductGeneratorIteratorImplBoolBool::advance_if_end::<
            N,
            bool,
            M,
            ValuesInIteratorRangeGeneratorIterator<bool, __bit_iterator<VectorBool, true>>,
            __bit_iterator<VectorBool, true>,
        >(self)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize, T: Copy, U: Copy, V: Copy, const M: bool, W: Copy> AdvanceIfEnd<N, M, V, W>
    for CartesianProductGeneratorIteratorImpl<
        T,
        TupleParamIterator<ParamIterator<MachineRepresentation>, ParamIterator<U>>,
    >
where
    Ptr<TupleParamIterator<ParamIterator<MachineRepresentation>, ParamIterator<U>>>: Get<V, N>,
    ParamIterator<V>: Eq,
    W: Clone_<V>,
{
    #[inline(always)]
    unsafe fn advance_if_end(&self) {
        CartesianProductGeneratorIteratorImpl::<
            T,
            TupleParamIterator<ParamIterator<MachineRepresentation>, ParamIterator<U>>,
        >::advance_if_end::<N, V, M, W, __wrap_iter<Ptr<MachineRepresentation>>>(self)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplI32 as AdvanceIfEnd<0, false, (), ()>: advance_if_end(&self) = Self::advance_if_end::<0, ParameterType, true, ValuesInIteratorRangeGeneratorIterator<ParameterType>, __wrap_iter<Ptr<ParameterType>>>);

#[cfg(feature = "unittests")]
impl<const N: usize, T: Copy, const M: bool> AdvanceIfEnd<N, M, T, ()>
    for CartesianProductGeneratorIteratorImplSharedFlag
where
    Ptr<TupleParamIterator<ParamIterator<ValueType>, ParamIterator<SharedFlag>>>: Get<T, N>,
    ParamIterator<T>: Eq,
    ValuesInIteratorRangeGeneratorIterator<T>: NewCopy,
{
    #[inline(always)]
    unsafe fn advance_if_end(&self) {
        CartesianProductGeneratorIteratorImplSharedFlag::advance_if_end::<
            N,
            T,
            M,
            ValuesInIteratorRangeGeneratorIterator<T>,
            __wrap_iter<Ptr<ValueType>>,
        >(self)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplTestCaseData as AdvanceIfEnd<1, false, (), ()>: advance_if_end(&self) = Self::advance_if_end_1);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplBoolBool as ComputeCurrentValue<()>: compute_current_value(&self) = Self::compute_current_value::<__bit_iterator<VectorBool, true>, ValuesInIteratorRangeGeneratorIterator<bool, __bit_iterator<VectorBool, true>>>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> ComputeCurrentValue<V>
    for CartesianProductGeneratorIteratorImpl<
        T,
        TupleParamIterator<ParamIterator<MachineRepresentation>, ParamIterator<U>>,
    >
where
    __allocation_guard<allocator<__shared_ptr_emplace<T>>, __shared_ptr_emplace<T>>: rt::Destroy,
    ParamIterator<U>: Eq,
    V: Current<U>,
    __shared_ptr_emplace<T>:
        ConstructWithValueWasmWrapperHandle<T, MachineRepresentation, U, Ptr<MachineRepresentation>, Ptr<U>>,
{
    #[inline(always)]
    unsafe fn compute_current_value(&self) {
        CartesianProductGeneratorIteratorImpl::<
            T,
            TupleParamIterator<ParamIterator<MachineRepresentation>, ParamIterator<U>>,
        >::compute_current_value::<__wrap_iter<Ptr<MachineRepresentation>>, V>(self)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplSharedFlag as ComputeCurrentValue<()>: compute_current_value(&self) = Self::compute_current_value::<__wrap_iter<Ptr<ValueType>>, ValuesInIteratorRangeGeneratorIterator<SharedFlag>>);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplTestCaseData as ComputeCurrentValue<()>: compute_current_value(&self) = Self::compute_current_value_i32);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CartesianProductHolder<T> {
    pub generators: T,
}

pub type CartesianProductHolderBool =
    CartesianProductHolder<TupleParamGeneratorParamGenerator<ParamGenerator<bool>, ParamGenerator<bool>>>;

impl<T: Copy> CartesianProductHolder<T> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self
    where
        T: NewMove,
    {
        Self { generators: <T as NewMove>::new_move(other.generators.p()) }
    }

    #[inline]
    pub unsafe fn new<U: Copy, V: Copy>(g: U, g_2: V) -> Self
    where
        T: NewWithValueAndValue<U, V>,
    {
        Self { generators: <T as NewWithValueAndValue<U, V>>::new(g, g_2) }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_param_generator<T0: Copy, T1: Copy, U: Copy>(&self, ret: Ptr<ParamGenerator<U>>)
    where
        unique_ptr<ParamGeneratorInterface<U>, default_delete<ParamGeneratorInterface<U>>>: rt::Destroy,
        __shared_ptr_pointer<
            Ptr<ParamGeneratorInterface<U>>,
            shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<U>, ParamGeneratorInterface<U>>,
            allocator<ParamGeneratorInterface<U>>,
        >: NewWithCardinalityInterface<
                ParamGeneratorInterface<U>,
                shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<U>, ParamGeneratorInterface<U>>,
            >,
        CartesianProductGenerator<U, TupleParamGeneratorParamGenerator<ParamGenerator<T0>, ParamGenerator<T1>>>:
            NewWithValue<T0, T1>,
        __tuple_impl<ParamGenerator<T0>, ParamGenerator<T1>>: NewWithFromTuple<T, Ptr<T>>,
    {
        *ret.m() = {
            ParamGenerator::<U>::new(
                rt::new_at(
                    rt::operator_new(size_of::<
                        CartesianProductGenerator<
                            U,
                            TupleParamGeneratorParamGenerator<ParamGenerator<T0>, ParamGenerator<T1>>,
                        >,
                    >())
                    .cast::<CartesianProductGenerator<
                        U,
                        TupleParamGeneratorParamGenerator<ParamGenerator<T0>, ParamGenerator<T1>>,
                    >>(),
                    <CartesianProductGenerator<
                        U,
                        TupleParamGeneratorParamGenerator<ParamGenerator<T0>, ParamGenerator<T1>>,
                    > as NewWithValue<T0, T1>>::new(Ptr::to(
                        &mut rt::scoped(
                            TupleParamGeneratorParamGenerator::<ParamGenerator<T0>, ParamGenerator<T1>>::new::<T>(
                                self.generators.p(),
                            ),
                        )
                        .0,
                    )),
                )
                .cast(),
            )
        };
    }
}

impl<T: Copy, U: Copy> CartesianProductHolder<TupleParamGeneratorParamGenerator<ParamGenerator<T>, ParamGenerator<U>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(&self) { self.generators.destroy(); }
}

pub type CartesianProductHolderMachineRepresentation = CartesianProductHolder<
    TupleParamGeneratorParamGenerator<ParamGenerator<MachineRepresentation>, ParamGenerator<MachineType>>,
>;

#[cfg(feature = "unittests")]
pub type CartesianProductHolderParameterType =
    CartesianProductHolder<TupleParamGeneratorParamGenerator<ParamGenerator<ParameterType>, ParamGenerator<i32>>>;

pub trait NewMove: Sized {
    unsafe fn new_move(other: Ptr<Self>) -> Self;
}

impl<T: Copy> NewWithZone<Ptr<CartesianProductHolder<T>>, false, (), (), (), false> for CartesianProductHolder<T>
where
    T: NewMove,
{
    #[inline(always)]
    unsafe fn new(other: Ptr<CartesianProductHolder<T>>) -> Self { CartesianProductHolder::<T>::new_move(other) }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Destroy_4
    for CartesianProductHolder<TupleParamGeneratorParamGenerator<ParamGenerator<T>, ParamGenerator<U>>>
{
    #[inline(always)]
    unsafe fn destroy(&self) {
        CartesianProductHolder::<TupleParamGeneratorParamGenerator<ParamGenerator<T>, ParamGenerator<U>>>::destroy(self)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CartesianProductHolder<TupleMachineRepresentationParamGeneratorMachineRepresentation> as Destroy_4: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductHolder<TupleMachineRepresentationParamGeneratorWriteBarrierKind> as Destroy_4: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductHolder<TupleI32ValueArray> as Destroy_4: destroy(&self) = Self::destroy);

impl<T: Copy> CartesianProductHolder<tuple<ValueArray<T>, ValueArray<FlatTuple<bool>>, ValueArray<FlatTuple<bool>>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_independent_value_type(
        g: Ptr<ValueArray<T>>,
        g_2: ValueArray<FlatTuple<bool>>,
        g_3: ValueArray<FlatTuple<bool>>,
    ) -> Self {
        Self { generators: tuple::with_3_values_independent_value_type(g, g_2, g_3) }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_param_generator_value_type(&self, ret: Ptr<ParamGenerator<tuple<ValueType, bool, SharedFlag>>>)
    where
        ValueArray<T>: ToParamGenerator<ValueType, ()>,
    {
        *ret.m() = {
            ParamGenerator::<tuple<ValueType, bool, SharedFlag>>::new(
                rt::new_at(
                    rt::operator_new(size_of::<CartesianProductGeneratorBoolValueType>())
                        .cast::<CartesianProductGeneratorBoolValueType>(),
                    CartesianProductGeneratorBoolValueType::new(Ptr::to(
                        &mut rt::scoped(TupleValueTypeParamGenerator::from_independent_value_type(self.generators.p()))
                            .0,
                    )),
                )
                .cast(),
            )
        };
    }
}

impl<T0: Copy, T1: Copy>
    CartesianProductHolder<TupleParamGeneratorParamGenerator<ParamGenerator<T0>, ParamGenerator<T1>>>
{
    #[inline]
    pub unsafe fn to_param_generator_2<T: Copy>(&self, ret: Ptr<ParamGenerator<T>>)
    where
        unique_ptr<ParamGeneratorInterface<T>, default_delete<ParamGeneratorInterface<T>>>: rt::Destroy,
        __shared_ptr_pointer<
            Ptr<ParamGeneratorInterface<T>>,
            shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<T>, ParamGeneratorInterface<T>>,
            allocator<ParamGeneratorInterface<T>>,
        >: NewWithCardinalityInterface<
                ParamGeneratorInterface<T>,
                shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<T>, ParamGeneratorInterface<T>>,
            >,
        CartesianProductGenerator<T, TupleParamGeneratorParamGenerator<ParamGenerator<T0>, ParamGenerator<T1>>>:
            NewWithValueBool<T0, T1>,
    {
        *ret.m() =
            ParamGenerator::<T>::new(
                rt::new_at(
                    rt::operator_new(size_of::<
                        CartesianProductGenerator<
                            T,
                            TupleParamGeneratorParamGenerator<ParamGenerator<T0>, ParamGenerator<T1>>,
                        >,
                    >())
                    .cast::<CartesianProductGenerator<
                        T,
                        TupleParamGeneratorParamGenerator<ParamGenerator<T0>, ParamGenerator<T1>>,
                    >>(),
                    <CartesianProductGenerator<
                        T,
                        TupleParamGeneratorParamGenerator<ParamGenerator<T0>, ParamGenerator<T1>>,
                    > as NewWithValueBool<T0, T1>>::new(self.generators.p()),
                )
                .cast(),
            );
    }
}

pub trait NewWithValueAndValue<T, U>: Sized {
    unsafe fn new(__t: T, __t_2: U) -> Self;
}

pub trait NewWithValueBool<T0, T1>: Sized {
    unsafe fn new(g: Ptr<TupleParamGeneratorParamGenerator<ParamGenerator<T0>, ParamGenerator<T1>>>) -> Self;
}

pub trait NewWithValue<T0, T1>: Sized {
    unsafe fn new(g: Ptr<TupleParamGeneratorParamGenerator<ParamGenerator<T0>, ParamGenerator<T1>>>) -> Self;
}

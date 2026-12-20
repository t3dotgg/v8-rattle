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

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::memory;
use crate::lib::algorithm::UnwrapRange;
use crate::lib::bit_reference::__bit_iterator;
use crate::lib::filesystem::path;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{Distance, __wrap_iter};
use crate::lib::map::MapTypeParameterizedTestSuiteInfo;
use crate::lib::memory::{
    ConstUniquePtr, Construct_6, SharedPtrEmplaceVtable, SharedPtrPointerVtable, __allocation_guard, allocator,
    default_delete, make_shared_0_2, shared_ptr, shared_ptr_shared_ptr_default_delete, unique_ptr,
};
use crate::lib::split_buffer::__split_buffer;
use crate::lib::string::basic_string;
use crate::lib::tuple::{Get, Get_2, get_0_tuple_ref, get_1_tuple_ref, get_t_0_tuple_2, get_t_1_tuple_2, tuple_2, tuple_3};
use crate::lib::unordered_map::UnorderedMapUsizeString;
use crate::lib::utility::{IntegerSequence0, IntegerSequence0_2, integer_sequence_2, pair};
use crate::lib::vector::{VectorConstructTransaction, VectorMachineType, VectorParameterizedTestSuiteInfoBase, vector};
use crate::opaque::SharedFlagTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::compiler::simplified_operator::ElementAccess;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::vector::VectorBoolAllocator;
use crate::src::runtime::runtime::FunctionId;
use crate::src::wasm::value_type::{IndependentHeapType, IndependentValueType, ValueType};
use crate::src::wasm::wasm_module::AddressType;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::Test;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, FlatTuple, FlatTupleBase0, FlatTupleBase1, FlatTupleBase_2, FlatTupleConstructTag, FlatTuple_2,
    FlatTuple_3, FlatTuple_4, FlatTuple_5, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::is_al_num;
use crate::third_party::libc__::src::src::string::to_string_usize;
#[cfg(feature = "unittests")]
use crate::lib::iterator::WrapIterSharedFlag;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    TupleBoolParamGeneratorValueType, TupleBoolParamIteratorValueType, TupleBoolValueType,
    TupleMachineRepresentationTuple, TupleSharedFlagStrongAliasValueType,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::js_operator_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::backend::turboshaft_instruction_selector_unittest::{
    TurboshaftInstructionSelectorPhiTestDoublenessTest, TurboshaftInstructionSelectorPhiTestReferencenessTest,
    TurboshaftInstructionSelectorPhiTestSingleInputTest, TurboshaftInstructionSelectorTestWithParamVtable,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::common_operator_unittest::SharedOperator;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::machine_operator_unittest::{
    MachineLoadOperatorTestInstancesAreGloballySharedTest, MachineLoadOperatorTestNumberOfInputsAndOutputsTest,
    MachineLoadOperatorTestOpcodeIsCorrectTest, MachineLoadOperatorTestParameterIsCorrectTest,
    MachineOperatorTestWithParamVtable,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::{
    ParameterType, SlotConstraintTest, SlotConstraintTestSlotConstraintTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::simplified_operator_unittest::PureOperator;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{
    BoundedLoop, BoundedPartialLoop, LoopUnrollingAnalyzerTestWithParamVtable,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants, TurboshaftInstructionSelectorAddSub128TestWord64AddSub128AliasingTest,
    TurboshaftInstructionSelectorAddSub128TestWord64AddSub128ImmediateTest,
    TurboshaftInstructionSelectorAddSub128TestWord64AddSub128Test,
    TurboshaftInstructionSelectorAddSub128TestWord64AddSub128UsesSameLoadForBothHalvesTest,
    TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithBothMemoryOperandsTest,
    TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithMemoryOperandHighTest,
    TurboshaftInstructionSelectorChangeInt32ToInt64TestChangeInt32ToInt64WithLoadTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{CartesianProductGeneratorBool,
CartesianProductGeneratorIteratorImplBool, VALUES_IN_ITERATOR_RANGE_GENERATOR_MACHINE_TYPE_VTABLE, ValueArrayIndependentValueType};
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
use crate::test_::unittests::flags::flag_definitions_unittest::FlagAndName;
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::bytecode_generator_unittest::{
    BytecodeGeneratorTestCompilationMatchesExpectationTest, BytecodeGeneratorTestExpectationNonEmptyTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::source_positions_unittest::{
    SourcePositionTest, SourcePositionTestSourcePositionsEquivalentTest, TestCaseData,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::sandbox::bytecode_verifier_unittest::BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::function_body_decoder_unittest::{
    FunctionBodyDecoderTestAtomicInvalidArrayTest, FunctionBodyDecoderTestAtomicInvalidPackedArrayTest,
    FunctionBodyDecoderTestAtomicInvalidPackedStructTest, FunctionBodyDecoderTestAtomicInvalidStructTest,
    FunctionBodyDecoderTestAtomicRMWInvalidArrayTest, FunctionBodyDecoderTestAtomicRMWInvalidStructTest,
    FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory32Test,
    FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory64Test,
    FunctionBodyDecoderTestOnBothMemoryTypesAddressTypesTest,
    FunctionBodyDecoderTestOnBothMemoryTypesCopyDifferentMemTypesTest,
    FunctionBodyDecoderTestOnBothMemoryTypesMemoryGrowTest, FunctionBodyDecoderTestOnBothMemoryTypesMemorySizeTest,
    FunctionBodyDecoderTestTable64Table64CallIndirectTest, FunctionBodyDecoderTestTable64Table64CopyDifferentTypesTest,
    FunctionBodyDecoderTestTable64Table64CopyTest, FunctionBodyDecoderTestTable64Table64FillTest,
    FunctionBodyDecoderTestTable64Table64GetTest, FunctionBodyDecoderTestTable64Table64GrowTest,
    FunctionBodyDecoderTestTable64Table64InitTest, FunctionBodyDecoderTestTable64Table64ReturnCallIndirectTest,
    FunctionBodyDecoderTestTable64Table64SetTest, FunctionBodyDecoderTestTable64Table64SizeTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::memory_protection_unittest::{
    ParameterizedMemoryProtectionTestWithSignalHandling,
    ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::trap_handler_native_unittest::{
    TrapHandlerStyle, TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest,
    TrapHandlerTestTestCrashInWasmWrongCrashTypeTest, TrapHandlerTestTestReleaseHandlerDataTest,
    TrapHandlerTestTestTrapHandlerRecoveryTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_usecounters::{
    CompileType, WasmUseCounterTestMemory64AndRefTypesTest, WasmUseCounterTestMemory64Test,
    WasmUseCounterTestMemory64TwiceTest, WasmUseCounterTestRefTestTest, WasmUseCounterTestSimpleModuleTest,
    WasmUseCounterTestStructNewTest,
};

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

pub type TestParamInfoBool = TestParamInfo<tuple_2<bool, bool>>;

#[cfg(feature = "unittests")]
pub type TestParamInfoI32 = TestParamInfo<tuple_2<i32, TestCaseData>>;

pub type TestParamInfoMachineRepresentation = TestParamInfo<tuple_2<MachineRepresentation, MachineType>>;

#[cfg(feature = "unittests")]
pub type TestParamInfoParameterType = TestParamInfo<tuple_2<ParameterType, i32>>;

impl<ParamType: Copy> TestParamInfo<ParamType> {
    #[inline]
    pub unsafe fn new(a_param: ParamType, an_index: usize) -> Self { Self { param: a_param, index: an_index } }

    #[inline]
    pub unsafe fn new_2(a_param: *const ParamType, an_index: usize) -> Self {
        Self { param: *a_param, index: an_index }
    }
}

/// Interface for iterating over elements provided by an implementation
/// of ParamGeneratorInterface<T>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParamIteratorInterfaceVtable<T> {
    pub vptr: *const rt::Table,
    pub _of: std::marker::PhantomData<T>,
}

pub type ParamIteratorInterfaceBool = ParamIteratorInterfaceVtable<tuple_2<bool, bool>>;

#[cfg(feature = "unittests")]
pub type ParamIteratorInterfaceI32 = ParamIteratorInterfaceVtable<tuple_2<i32, TestCaseData>>;

pub type ParamIteratorInterfaceMachineRepresentationMachineType =
    ParamIteratorInterfaceVtable<tuple_2<MachineRepresentation, MachineType>>;

pub type ParamIteratorInterfaceMachineRepresentationWriteBarrierKind =
    ParamIteratorInterfaceVtable<tuple_2<MachineRepresentation, WriteBarrierKind>>;

#[cfg(feature = "unittests")]
pub type ParamIteratorInterfaceParameterType = ParamIteratorInterfaceVtable<tuple_2<ParameterType, i32>>;

pub type ParamIteratorInterfaceSharedFlag = ParamIteratorInterfaceVtable<StrongAlias<SharedFlagTag, bool>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParamIteratorInterfaceVtable_2<T> {
    pub destroy: unsafe fn(*mut ParamIteratorInterfaceVtable<T>),
    pub delete: unsafe fn(*mut ParamIteratorInterfaceVtable<T>),
    pub base_generator: unsafe fn(*const ParamIteratorInterfaceVtable<T>) -> *const ParamGeneratorInterface<T>,
    pub advance: unsafe fn(*mut ParamIteratorInterfaceVtable<T>),
    pub clone: unsafe fn(*const ParamIteratorInterfaceVtable<T>) -> *mut ParamIteratorInterfaceVtable<T>,
    pub current: unsafe fn(*const ParamIteratorInterfaceVtable<T>) -> *const T,
    pub equals: unsafe fn(*const ParamIteratorInterfaceVtable<T>, *const ParamIteratorInterfaceVtable<T>) -> bool,
}

pub type ParamIteratorInterfaceVtableBool = ParamIteratorInterfaceVtable_2<tuple_2<bool, bool>>;

#[cfg(feature = "unittests")]
pub type ParamIteratorInterfaceVtableI32 = ParamIteratorInterfaceVtable_2<tuple_2<i32, TestCaseData>>;

pub type ParamIteratorInterfaceVtableMachineRepresentationMachineType =
    ParamIteratorInterfaceVtable_2<tuple_2<MachineRepresentation, MachineType>>;

pub type ParamIteratorInterfaceVtableMachineRepresentationWriteBarrierKind =
    ParamIteratorInterfaceVtable_2<tuple_2<MachineRepresentation, WriteBarrierKind>>;

#[cfg(feature = "unittests")]
pub type ParamIteratorInterfaceVtableParameterType = ParamIteratorInterfaceVtable_2<tuple_2<ParameterType, i32>>;

pub type ParamIteratorInterfaceVtableSharedFlag = ParamIteratorInterfaceVtable_2<StrongAlias<SharedFlagTag, bool>>;

/// Class iterating over elements provided by an implementation of
/// ParamGeneratorInterface<T>. It wraps ParamIteratorInterface<T>
/// and implements the const forward iterator concept.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParamIterator<T> {
    pub impl_: unique_ptr<ParamIteratorInterfaceVtable<T>, default_delete<ParamIteratorInterfaceVtable<T>>>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> ParamIterator<T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<ParamIteratorInterfaceVtable<T>, default_delete<ParamIteratorInterfaceVtable<T>>>::destroy::<
            (),
            (),
            (),
        >(&raw mut (*this).impl_);
    }

    /// ParamIterator assumes ownership of the impl_ pointer.
    #[inline]
    pub unsafe fn new_copy<U: Copy>(other: *const Self) -> Self
    where
        U: Clone_<T>,
    {
        let object = (*other).impl_.arrow() as *const ParamIteratorInterfaceVtable<T>;
        Self {
            impl_:
                unique_ptr::<ParamIteratorInterfaceVtable<T>, default_delete<ParamIteratorInterfaceVtable<T>>>::with_p(
                    <U as Clone_<T>>::clone(object as *const U),
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign<U: Copy>(this: *mut Self, other: *const Self) -> *mut Self
    where
        U: Clone_<T>,
    {
        if this as *const Self != other {
            let object = (*other).impl_.arrow() as *const ParamIteratorInterfaceVtable<T>;
            unique_ptr::<ParamIteratorInterfaceVtable<T>, default_delete<ParamIteratorInterfaceVtable<T>>>::reset_param_iterator_interface_ptr(&raw mut (*this).impl_, <U as Clone_<T>>::clone(object as *const U));
        }
        this
    }

    #[inline]
    pub unsafe fn deref<U: Copy>(this: *const Self) -> *const T
    where
        U: Current<T>,
    {
        let object = (*this).impl_.arrow() as *const ParamIteratorInterfaceVtable<T>;
        <U as Current<T>>::current(object as *const U)
    }

    /// Prefix version of operator++.
    #[inline]
    pub unsafe fn inc<U: Copy>(this: *mut Self) -> *mut Self
    where
        U: Advance,
    {
        let object = (*this).impl_.arrow();
        <U as Advance>::advance(object as *mut U);
        this
    }

    #[inline]
    pub unsafe fn eq<U: Copy>(this: *const Self, other: *const Self) -> bool
    where
        U: Equals<T>,
    {
        (*this).impl_.get() == (*other).impl_.get() || {
            let object = (*this).impl_.arrow() as *const ParamIteratorInterfaceVtable<T>;
            <U as Equals<T>>::equals(object as *const U, (*other).impl_.deref())
        }
    }

    #[inline]
    pub unsafe fn ne<U: Copy>(this: *const Self, other: *const Self) -> bool
    where
        U: Equals<T>,
    {
        !Self::eq::<U>(this, other)
    }

    #[inline]
    pub unsafe fn new(impl_: *mut ParamIteratorInterfaceVtable<T>) -> Self {
        Self {
            impl_:
                unique_ptr::<ParamIteratorInterfaceVtable<T>, default_delete<ParamIteratorInterfaceVtable<T>>>::with_p(
                    impl_,
                ),
            _of: std::marker::PhantomData,
        }
    }
}

pub type ParamIteratorBool = ParamIterator<tuple_2<bool, bool>>;

#[cfg(feature = "unittests")]
pub type ParamIteratorI32 = ParamIterator<tuple_2<i32, TestCaseData>>;

pub type ParamIteratorMachineRepresentationMachineType = ParamIterator<tuple_2<MachineRepresentation, MachineType>>;

pub type ParamIteratorMachineRepresentationWriteBarrierKind =
    ParamIterator<tuple_2<MachineRepresentation, WriteBarrierKind>>;

#[cfg(feature = "unittests")]
pub type ParamIteratorParameterType = ParamIterator<tuple_2<ParameterType, i32>>;

pub type ParamIteratorSharedFlag = ParamIterator<StrongAlias<SharedFlagTag, bool>>;

#[cfg(feature = "unittests")]
impl<T: Copy> Destroy<(), (), (), 0, 0, 0> for ParamIterator<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ParamIterator::<T>::destroy(this) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> rt::Destroy for ParamIterator<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParamIterator<T>) { ParamIterator::<T>::destroy(this) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*const ParamIterator<bool>, false, (), (), (), false> for ParamIterator<bool> {
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self {
        ParamIterator::<bool>::new_copy::<ValuesInIteratorRangeGeneratorIteratorBool>(other)
    }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*const ParamIteratorMachineRepresentationWriteBarrierKind, false, (), (), (), false>
    for ParamIteratorMachineRepresentationWriteBarrierKind
{
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self {
        ParamIteratorMachineRepresentationWriteBarrierKind::new_copy::<
            CartesianProductGeneratorIteratorImplVtable<MachineRepresentation, WriteBarrierKind>,
        >(other)
    }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*const ParamIteratorSharedFlag, false, (), (), (), false> for ParamIteratorSharedFlag {
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self {
        ParamIteratorSharedFlag::new_copy::<ValuesInIteratorRangeGeneratorIteratorSharedFlag>(other)
    }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*const ParamIterator<MachineRepresentation>, false, (), (), (), false>
    for ParamIterator<MachineRepresentation>
{
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self {
        ParamIterator::<MachineRepresentation>::new_copy::<ValuesInIteratorRangeGeneratorIterator<MachineRepresentation>>(
            other,
        )
    }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*const ParamIterator<MachineType>, false, (), (), (), false> for ParamIterator<MachineType> {
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self {
        ParamIterator::<MachineType>::new_copy::<ValuesInIteratorRangeGeneratorIterator<MachineType>>(other)
    }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*const ParamIterator<ParameterType>, false, (), (), (), false>
    for ParamIterator<ParameterType>
{
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self {
        ParamIterator::<ParameterType>::new_copy::<ValuesInIteratorRangeGeneratorIterator<ParameterType>>(other)
    }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*const ParamIterator<WriteBarrierKind>, false, (), (), (), false>
    for ParamIterator<WriteBarrierKind>
{
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self {
        ParamIterator::<WriteBarrierKind>::new_copy::<ValuesInIteratorRangeGeneratorIterator<WriteBarrierKind>>(other)
    }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*const ParamIterator<TestCaseData>, false, (), (), (), false>
    for ParamIterator<TestCaseData>
{
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self {
        ParamIterator::<TestCaseData>::new_copy::<ValuesInIteratorRangeGeneratorIterator<TestCaseData>>(other)
    }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*const ParamIterator<ValueType>, false, (), (), (), false> for ParamIterator<ValueType> {
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self {
        ParamIterator::<ValueType>::new_copy::<ValuesInIteratorRangeGeneratorIterator<ValueType>>(other)
    }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*const ParamIterator<i32>, false, (), (), (), false> for ParamIterator<i32> {
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self { ParamIterator::<i32>::new_copy_i32(other) }
}

/// ParamGeneratorInterface<T> is the binary interface to access generators
/// defined in other translation units.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParamGeneratorInterface<T> {
    pub vptr: *const rt::Table,
    pub _of: std::marker::PhantomData<T>,
}

pub type ParamGeneratorInterfaceBool = ParamGeneratorInterface<tuple_2<bool, bool>>;

#[cfg(feature = "unittests")]
pub type ParamGeneratorInterfaceI32 = ParamGeneratorInterface<tuple_2<i32, TestCaseData>>;

pub type ParamGeneratorInterfaceMachineRepresentationMachineType =
    ParamGeneratorInterface<tuple_2<MachineRepresentation, MachineType>>;

pub type ParamGeneratorInterfaceMachineRepresentationWriteBarrierKind =
    ParamGeneratorInterface<tuple_2<MachineRepresentation, WriteBarrierKind>>;

#[cfg(feature = "unittests")]
pub type ParamGeneratorInterfaceParameterType = ParamGeneratorInterface<tuple_2<ParameterType, i32>>;

pub type ParamGeneratorInterfaceSharedFlag = ParamGeneratorInterface<StrongAlias<SharedFlagTag, bool>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParamGeneratorInterface_2<T> {
    pub destroy: unsafe fn(*mut ParamGeneratorInterface<T>),
    pub delete: unsafe fn(*mut ParamGeneratorInterface<T>),
    pub begin: unsafe fn(*const ParamGeneratorInterface<T>) -> *mut ParamIteratorInterfaceVtable<T>,
    pub end: unsafe fn(*const ParamGeneratorInterface<T>) -> *mut ParamIteratorInterfaceVtable<T>,
    pub _of: std::marker::PhantomData<T>,
}

pub type ParamGeneratorInterfaceVtableBool = ParamGeneratorInterface_2<tuple_2<bool, bool>>;

#[cfg(feature = "unittests")]
pub type ParamGeneratorInterfaceVtableI32 = ParamGeneratorInterface_2<tuple_2<i32, TestCaseData>>;

pub type ParamGeneratorInterfaceVtableMachineRepresentationMachineType =
    ParamGeneratorInterface_2<tuple_2<MachineRepresentation, MachineType>>;

pub type ParamGeneratorInterfaceVtableMachineRepresentationWriteBarrierKind =
    ParamGeneratorInterface_2<tuple_2<MachineRepresentation, WriteBarrierKind>>;

#[cfg(feature = "unittests")]
pub type ParamGeneratorInterfaceVtableParameterType = ParamGeneratorInterface_2<tuple_2<ParameterType, i32>>;

pub type ParamGeneratorInterfaceVtableSharedFlag = ParamGeneratorInterface_2<StrongAlias<SharedFlagTag, bool>>;

/// Wraps ParamGeneratorInterface<T> and provides general generator syntax
/// compatible with the STL Container concept.
/// This class implements copy initialization semantics and the contained
/// ParamGeneratorInterface<T> instance is shared among all copies
/// of the original object. This is possible because that instance is immutable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParamGenerator<T> {
    pub impl_: shared_ptr<ParamGeneratorInterface<T>, *const ParamGeneratorInterface<T>>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> ParamGenerator<T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        shared_ptr::<ParamGeneratorInterface<T>, *const ParamGeneratorInterface<T>>::destroy(&raw mut (*this).impl_);
    }

    #[inline]
    pub unsafe fn new(impl_: *mut ParamGeneratorInterface<T>) -> Self
    where
        unique_ptr<ParamGeneratorInterface<T>, default_delete<ParamGeneratorInterface<T>>>: rt::Destroy,
        SharedPtrPointerVtable<
            *mut ParamGeneratorInterface<T>,
            shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<T>, ParamGeneratorInterface<T>>,
            allocator<ParamGeneratorInterface<T>>,
        >: memory::New_2<ParamGeneratorInterface<T>>,
    {
        Self {
            impl_: shared_ptr::<ParamGeneratorInterface<T>, *const ParamGeneratorInterface<T>>::with_p_2(impl_),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            impl_: shared_ptr::<ParamGeneratorInterface<T>, *const ParamGeneratorInterface<T>>::new_copy(
                (*other).impl_,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn begin<U: Copy>(ret: *mut ParamIterator<T>, this: *const Self)
    where
        U: Begin<T>,
    {
        let object = (*this).impl_.arrow();
        *ret = ParamIterator::<T>::new(<U as Begin<T>>::begin(object as *const U));
    }

    #[inline]
    pub unsafe fn end<U: Copy>(ret: *mut ParamIterator<T>, this: *const Self)
    where
        U: End<T>,
    {
        let object = (*this).impl_.arrow();
        *ret = ParamIterator::<T>::new(<U as End<T>>::end(object as *const U));
    }
}

pub type ParamGeneratorBool = ParamGenerator<tuple_2<bool, bool>>;

#[cfg(feature = "unittests")]
pub type ParamGeneratorI32 = ParamGenerator<tuple_2<i32, TestCaseData>>;

pub type ParamGeneratorMachineRepresentationMachineType = ParamGenerator<tuple_2<MachineRepresentation, MachineType>>;

pub type ParamGeneratorMachineRepresentationWriteBarrierKind =
    ParamGenerator<tuple_2<MachineRepresentation, WriteBarrierKind>>;

#[cfg(feature = "unittests")]
pub type ParamGeneratorParameterType = ParamGenerator<tuple_2<ParameterType, i32>>;

pub type ParamGeneratorSharedFlag = ParamGenerator<StrongAlias<SharedFlagTag, bool>>;

impl<T: Copy> Destroy<(), (), (), 0, 0, 0> for ParamGenerator<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ParamGenerator::<T>::destroy(this) }
}

impl<T: Copy> rt::Destroy for ParamGenerator<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParamGenerator<T>) { ParamGenerator::<T>::destroy(this) }
}

impl<T: Copy> modules_fuzztest::New<*const ParamGenerator<T>, false, (), (), (), false> for ParamGenerator<T> {
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self { ParamGenerator::<T>::new_copy(other) }
}

/// Generates values from a pair of STL-style iterators. Used in the
/// values_in() function. The elements are copied from the source range
/// since the source can be located on the stack, and the generator
/// is likely to persist beyond that stack frame.
/// class ValuesInIteratorRangeGenerator
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValuesInIteratorRangeGenerator<T, U = vector<T, allocator<T>>> {
    pub base: ParamGeneratorInterface<T>,
    pub container: U,
    pub _of: std::marker::PhantomData<T>,
}

pub type ValuesInIteratorRangeGeneratorSharedFlag = ValuesInIteratorRangeGenerator<StrongAlias<SharedFlagTag, bool>>;

/// class ValuesInIteratorRangeGenerator::Iterator
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValuesInIteratorRangeGeneratorIterator<T, U = __wrap_iter<*const T>> {
    pub base_: ParamIteratorInterfaceVtable<T>,
    pub base: *const ParamGeneratorInterface<T>,
    pub iterator: U,
    /// A cached value of *iterator. We keep it here to allow access by
    /// pointer in the wrapping iterator's operator->().
    /// value needs to be mutable to be accessed in Current().
    /// Use of std::unique_ptr helps manage cached value's lifetime,
    /// which is bound by the lifespan of the iterator itself.
    pub value: ConstUniquePtr<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValuesInIteratorRangeGeneratorIteratorVtable<T, U = __wrap_iter<*const T>> {
    pub destroy: unsafe fn(*mut ValuesInIteratorRangeGeneratorIterator<T, U>),
    pub delete: unsafe fn(*mut ValuesInIteratorRangeGeneratorIterator<T, U>),
    pub base_generator:
        unsafe fn(*const ValuesInIteratorRangeGeneratorIterator<T, U>) -> *const ParamGeneratorInterface<T>,
    pub advance: unsafe fn(*mut ValuesInIteratorRangeGeneratorIterator<T, U>),
    pub clone: unsafe fn(*const ValuesInIteratorRangeGeneratorIterator<T, U>) -> *mut ParamIteratorInterfaceVtable<T>,
    pub current: unsafe fn(*const ValuesInIteratorRangeGeneratorIterator<T, U>) -> *const T,
    pub equals:
        unsafe fn(*const ValuesInIteratorRangeGeneratorIterator<T, U>, *const ParamIteratorInterfaceVtable<T>) -> bool,
}

impl ValuesInIteratorRangeGenerator<MachineType> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct<ForwardIterator: Copy>(this: *mut Self, begin: ForwardIterator, end: ForwardIterator)
    where
        ForwardIterator: Distance + UnwrapRange<pair<*const MachineType, *const MachineType>>,
    {
        *(this as *mut ParamGeneratorInterface<MachineType>) = ParamGeneratorInterface::<MachineType>::new();
        (*this).base.vptr =
            &raw const VALUES_IN_ITERATOR_RANGE_GENERATOR_MACHINE_TYPE_VTABLE.0.0.slots as *const rt::Table;
        VectorMachineType::construct_with_first_first::<ForwardIterator, *const MachineType>(
            &raw mut (*this).container,
            begin,
            end,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValuesInIteratorRangeGenerator_2<T, U = vector<T, allocator<T>>> {
    pub destroy: unsafe fn(*mut ValuesInIteratorRangeGenerator<T, U>),
    pub delete: unsafe fn(*mut ValuesInIteratorRangeGenerator<T, U>),
    pub begin: unsafe fn(*const ValuesInIteratorRangeGenerator<T, U>) -> *mut ParamIteratorInterfaceVtable<T>,
    pub end: unsafe fn(*const ValuesInIteratorRangeGenerator<T, U>) -> *mut ParamIteratorInterfaceVtable<T>,
    pub _of: std::marker::PhantomData<T>,
}

pub type ValuesInIteratorRangeGeneratorVtable = ValuesInIteratorRangeGenerator_2<StrongAlias<SharedFlagTag, bool>>;

pub trait Construct<ForwardIterator>: Sized {
    unsafe fn construct(this: *mut Self, begin: ForwardIterator, end: ForwardIterator);
}

#[cfg(feature = "unittests")]
impl Construct<__bit_iterator<VectorBoolAllocator, true>>
    for ValuesInIteratorRangeGenerator<bool, VectorBoolAllocator>
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        begin: __bit_iterator<VectorBoolAllocator, true>,
        end: __bit_iterator<VectorBoolAllocator, true>,
    ) {
        ValuesInIteratorRangeGenerator::<bool, VectorBoolAllocator>::construct(this, begin, end)
    }
}

#[cfg(feature = "unittests")]
impl Construct<__wrap_iter<*const i32>> for ValuesInIteratorRangeGenerator<i32> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, begin: __wrap_iter<*const i32>, end: __wrap_iter<*const i32>) {
        <ValuesInIteratorRangeGenerator<i32>>::construct(this, begin, end)
    }
}

#[cfg(feature = "unittests")]
impl Construct<__wrap_iter<*const path>> for ValuesInIteratorRangeGenerator<path> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, begin: __wrap_iter<*const path>, end: __wrap_iter<*const path>) {
        <ValuesInIteratorRangeGenerator<path>>::construct(this, begin, end)
    }
}

#[cfg(feature = "unittests")]
impl Construct<WrapIterSharedFlag> for ValuesInIteratorRangeGeneratorSharedFlag {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, begin: WrapIterSharedFlag, end: WrapIterSharedFlag) {
        ValuesInIteratorRangeGeneratorSharedFlag::construct(this, begin, end)
    }
}

#[cfg(feature = "unittests")]
impl Construct<__wrap_iter<*const FlagAndName>> for ValuesInIteratorRangeGenerator<FlagAndName> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, begin: __wrap_iter<*const FlagAndName>, end: __wrap_iter<*const FlagAndName>) {
        <ValuesInIteratorRangeGenerator<FlagAndName>>::construct(this, begin, end)
    }
}

#[cfg(feature = "unittests")]
impl Construct<*const MachineRepresentation> for ValuesInIteratorRangeGenerator<MachineRepresentation> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, begin: *const MachineRepresentation, end: *const MachineRepresentation) {
        <ValuesInIteratorRangeGenerator<MachineRepresentation>>::construct(this, begin, end)
    }
}

#[cfg(feature = "unittests")]
impl<ForwardIterator: Copy> Construct<ForwardIterator> for ValuesInIteratorRangeGenerator<MachineType>
where
    ForwardIterator: Distance + UnwrapRange<pair<*const MachineType, *const MachineType>>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, begin: ForwardIterator, end: ForwardIterator) {
        <ValuesInIteratorRangeGenerator<MachineType>>::construct::<ForwardIterator>(this, begin, end)
    }
}

#[cfg(feature = "unittests")]
impl Construct<__wrap_iter<*const MicrotaskQueueTestConfig>>
    for ValuesInIteratorRangeGenerator<MicrotaskQueueTestConfig>
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        begin: __wrap_iter<*const MicrotaskQueueTestConfig>,
        end: __wrap_iter<*const MicrotaskQueueTestConfig>,
    ) {
        <ValuesInIteratorRangeGenerator<MicrotaskQueueTestConfig>>::construct(this, begin, end)
    }
}

#[cfg(feature = "unittests")]
impl Construct<__wrap_iter<*const FunctionId>> for ValuesInIteratorRangeGenerator<FunctionId> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, begin: __wrap_iter<*const FunctionId>, end: __wrap_iter<*const FunctionId>) {
        <ValuesInIteratorRangeGenerator<FunctionId>>::construct(this, begin, end)
    }
}

#[cfg(feature = "unittests")]
impl Construct<*const ParameterType> for ValuesInIteratorRangeGenerator<ParameterType> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, begin: *const ParameterType, end: *const ParameterType) {
        <ValuesInIteratorRangeGenerator<ParameterType>>::construct(this, begin, end)
    }
}

#[cfg(feature = "unittests")]
impl Construct<*const ElementAccess> for ValuesInIteratorRangeGenerator<ElementAccess> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, begin: *const ElementAccess, end: *const ElementAccess) {
        <ValuesInIteratorRangeGenerator<ElementAccess>>::construct(this, begin, end)
    }
}

#[cfg(feature = "unittests")]
impl Construct<__wrap_iter<*const WriteBarrierKind>> for ValuesInIteratorRangeGenerator<WriteBarrierKind> {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        begin: __wrap_iter<*const WriteBarrierKind>,
        end: __wrap_iter<*const WriteBarrierKind>,
    ) {
        <ValuesInIteratorRangeGenerator<WriteBarrierKind>>::construct(this, begin, end)
    }
}

#[cfg(feature = "unittests")]
impl Construct<*const SharedOperator> for ValuesInIteratorRangeGenerator<SharedOperator> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, begin: *const SharedOperator, end: *const SharedOperator) {
        <ValuesInIteratorRangeGenerator<SharedOperator>>::construct(this, begin, end)
    }
}

#[cfg(feature = "unittests")]
impl Construct<*const js_operator_unittest::SharedOperator>
    for ValuesInIteratorRangeGenerator<js_operator_unittest::SharedOperator>
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        begin: *const js_operator_unittest::SharedOperator,
        end: *const js_operator_unittest::SharedOperator,
    ) {
        <ValuesInIteratorRangeGenerator<js_operator_unittest::SharedOperator>>::construct(this, begin, end)
    }
}

#[cfg(feature = "unittests")]
impl Construct<*const PureOperator> for ValuesInIteratorRangeGenerator<PureOperator> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, begin: *const PureOperator, end: *const PureOperator) {
        <ValuesInIteratorRangeGenerator<PureOperator>>::construct(this, begin, end)
    }
}

#[cfg(feature = "unittests")]
impl Construct<*const BinaryOperation> for ValuesInIteratorRangeGenerator<BinaryOperation> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, begin: *const BinaryOperation, end: *const BinaryOperation) {
        <ValuesInIteratorRangeGenerator<BinaryOperation>>::construct(this, begin, end)
    }
}

#[cfg(feature = "unittests")]
impl Construct<*const LoadWithToInt64Extension> for ValuesInIteratorRangeGenerator<LoadWithToInt64Extension> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, begin: *const LoadWithToInt64Extension, end: *const LoadWithToInt64Extension) {
        <ValuesInIteratorRangeGenerator<LoadWithToInt64Extension>>::construct(this, begin, end)
    }
}

#[cfg(feature = "unittests")]
impl Construct<*const MachInst> for ValuesInIteratorRangeGenerator<MachInst> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, begin: *const MachInst, end: *const MachInst) {
        <ValuesInIteratorRangeGenerator<MachInst>>::construct(this, begin, end)
    }
}

#[cfg(feature = "unittests")]
impl Construct<*const MemoryAccess> for ValuesInIteratorRangeGenerator<MemoryAccess> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, begin: *const MemoryAccess, end: *const MemoryAccess) {
        <ValuesInIteratorRangeGenerator<MemoryAccess>>::construct(this, begin, end)
    }
}

#[cfg(feature = "unittests")]
impl Construct<*const AddOrSub128> for ValuesInIteratorRangeGenerator<AddOrSub128> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, begin: *const AddOrSub128, end: *const AddOrSub128) {
        <ValuesInIteratorRangeGenerator<AddOrSub128>>::construct(this, begin, end)
    }
}

#[cfg(feature = "unittests")]
impl Construct<*const ArchShuffle> for ValuesInIteratorRangeGenerator<ArchShuffle> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, begin: *const ArchShuffle, end: *const ArchShuffle) {
        <ValuesInIteratorRangeGenerator<ArchShuffle>>::construct(this, begin, end)
    }
}

#[cfg(feature = "unittests")]
impl Construct<*const BoundedLoop> for ValuesInIteratorRangeGenerator<BoundedLoop> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, begin: *const BoundedLoop, end: *const BoundedLoop) {
        <ValuesInIteratorRangeGenerator<BoundedLoop>>::construct(this, begin, end)
    }
}

#[cfg(feature = "unittests")]
impl Construct<*const BoundedPartialLoop> for ValuesInIteratorRangeGenerator<BoundedPartialLoop> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, begin: *const BoundedPartialLoop, end: *const BoundedPartialLoop) {
        <ValuesInIteratorRangeGenerator<BoundedPartialLoop>>::construct(this, begin, end)
    }
}

#[cfg(feature = "unittests")]
impl Construct<*const OverflowBinopOp> for ValuesInIteratorRangeGenerator<OverflowBinopOp> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, begin: *const OverflowBinopOp, end: *const OverflowBinopOp) {
        <ValuesInIteratorRangeGenerator<OverflowBinopOp>>::construct(this, begin, end)
    }
}

#[cfg(feature = "unittests")]
impl Construct<*const ShuffleWithZeroInput> for ValuesInIteratorRangeGenerator<ShuffleWithZeroInput> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, begin: *const ShuffleWithZeroInput, end: *const ShuffleWithZeroInput) {
        <ValuesInIteratorRangeGenerator<ShuffleWithZeroInput>>::construct(this, begin, end)
    }
}

#[cfg(feature = "unittests")]
impl Construct<*const SwizzleConstants> for ValuesInIteratorRangeGenerator<SwizzleConstants> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, begin: *const SwizzleConstants, end: *const SwizzleConstants) {
        <ValuesInIteratorRangeGenerator<SwizzleConstants>>::construct(this, begin, end)
    }
}

#[cfg(feature = "unittests")]
impl Construct<*const TestCaseData> for ValuesInIteratorRangeGenerator<TestCaseData> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, begin: *const TestCaseData, end: *const TestCaseData) {
        <ValuesInIteratorRangeGenerator<TestCaseData>>::construct(this, begin, end)
    }
}

#[cfg(feature = "unittests")]
impl Construct<__wrap_iter<*const AddressType>> for ValuesInIteratorRangeGenerator<AddressType> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, begin: __wrap_iter<*const AddressType>, end: __wrap_iter<*const AddressType>) {
        <ValuesInIteratorRangeGenerator<AddressType>>::construct(this, begin, end)
    }
}

#[cfg(feature = "unittests")]
impl Construct<__wrap_iter<*const CompileType>> for ValuesInIteratorRangeGenerator<CompileType> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, begin: __wrap_iter<*const CompileType>, end: __wrap_iter<*const CompileType>) {
        <ValuesInIteratorRangeGenerator<CompileType>>::construct(this, begin, end)
    }
}

#[cfg(feature = "unittests")]
impl Construct<__wrap_iter<*const TrapHandlerStyle>> for ValuesInIteratorRangeGenerator<TrapHandlerStyle> {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        begin: __wrap_iter<*const TrapHandlerStyle>,
        end: __wrap_iter<*const TrapHandlerStyle>,
    ) {
        <ValuesInIteratorRangeGenerator<TrapHandlerStyle>>::construct(this, begin, end)
    }
}

#[cfg(feature = "unittests")]
impl Construct<__wrap_iter<*const ValueType>> for ValuesInIteratorRangeGenerator<ValueType> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, begin: __wrap_iter<*const ValueType>, end: __wrap_iter<*const ValueType>) {
        <ValuesInIteratorRangeGenerator<ValueType>>::construct(this, begin, end)
    }
}

pub trait Begin<T>: Sized {
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<T>;
}

#[cfg(feature = "unittests")]
impl Begin<bool> for ValuesInIteratorRangeGenerator<bool, VectorBoolAllocator> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<bool> {
        ValuesInIteratorRangeGenerator::<bool, VectorBoolAllocator>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<path> for ValuesInIteratorRangeGenerator<path> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<path> {
        <ValuesInIteratorRangeGenerator<path>>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<StrongAlias<SharedFlagTag, bool>> for ValuesInIteratorRangeGeneratorSharedFlag {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceSharedFlag {
        ValuesInIteratorRangeGeneratorSharedFlag::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<FlagAndName> for ValuesInIteratorRangeGenerator<FlagAndName> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<FlagAndName> {
        <ValuesInIteratorRangeGenerator<FlagAndName>>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<MachineRepresentation> for ValuesInIteratorRangeGenerator<MachineRepresentation> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<MachineRepresentation> {
        <ValuesInIteratorRangeGenerator<MachineRepresentation>>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<MachineType> for ValuesInIteratorRangeGenerator<MachineType> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<MachineType> {
        <ValuesInIteratorRangeGenerator<MachineType>>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<MicrotaskQueueTestConfig> for ValuesInIteratorRangeGenerator<MicrotaskQueueTestConfig> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<MicrotaskQueueTestConfig> {
        <ValuesInIteratorRangeGenerator<MicrotaskQueueTestConfig>>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<FunctionId> for ValuesInIteratorRangeGenerator<FunctionId> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<FunctionId> {
        <ValuesInIteratorRangeGenerator<FunctionId>>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<ParameterType> for ValuesInIteratorRangeGenerator<ParameterType> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<ParameterType> {
        <ValuesInIteratorRangeGenerator<ParameterType>>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<ElementAccess> for ValuesInIteratorRangeGenerator<ElementAccess> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<ElementAccess> {
        <ValuesInIteratorRangeGenerator<ElementAccess>>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<WriteBarrierKind> for ValuesInIteratorRangeGenerator<WriteBarrierKind> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<WriteBarrierKind> {
        <ValuesInIteratorRangeGenerator<WriteBarrierKind>>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<SharedOperator> for ValuesInIteratorRangeGenerator<SharedOperator> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<SharedOperator> {
        <ValuesInIteratorRangeGenerator<SharedOperator>>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<js_operator_unittest::SharedOperator>
    for ValuesInIteratorRangeGenerator<js_operator_unittest::SharedOperator>
{
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<js_operator_unittest::SharedOperator> {
        <ValuesInIteratorRangeGenerator<js_operator_unittest::SharedOperator>>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<PureOperator> for ValuesInIteratorRangeGenerator<PureOperator> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<PureOperator> {
        <ValuesInIteratorRangeGenerator<PureOperator>>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<BinaryOperation> for ValuesInIteratorRangeGenerator<BinaryOperation> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<BinaryOperation> {
        <ValuesInIteratorRangeGenerator<BinaryOperation>>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<LoadWithToInt64Extension> for ValuesInIteratorRangeGenerator<LoadWithToInt64Extension> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<LoadWithToInt64Extension> {
        <ValuesInIteratorRangeGenerator<LoadWithToInt64Extension>>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<MachInst> for ValuesInIteratorRangeGenerator<MachInst> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<MachInst> {
        <ValuesInIteratorRangeGenerator<MachInst>>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<MemoryAccess> for ValuesInIteratorRangeGenerator<MemoryAccess> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<MemoryAccess> {
        <ValuesInIteratorRangeGenerator<MemoryAccess>>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<AddOrSub128> for ValuesInIteratorRangeGenerator<AddOrSub128> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<AddOrSub128> {
        <ValuesInIteratorRangeGenerator<AddOrSub128>>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<ArchShuffle> for ValuesInIteratorRangeGenerator<ArchShuffle> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<ArchShuffle> {
        <ValuesInIteratorRangeGenerator<ArchShuffle>>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<BoundedLoop> for ValuesInIteratorRangeGenerator<BoundedLoop> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<BoundedLoop> {
        <ValuesInIteratorRangeGenerator<BoundedLoop>>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<BoundedPartialLoop> for ValuesInIteratorRangeGenerator<BoundedPartialLoop> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<BoundedPartialLoop> {
        <ValuesInIteratorRangeGenerator<BoundedPartialLoop>>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<OverflowBinopOp> for ValuesInIteratorRangeGenerator<OverflowBinopOp> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<OverflowBinopOp> {
        <ValuesInIteratorRangeGenerator<OverflowBinopOp>>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<ShuffleWithZeroInput> for ValuesInIteratorRangeGenerator<ShuffleWithZeroInput> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<ShuffleWithZeroInput> {
        <ValuesInIteratorRangeGenerator<ShuffleWithZeroInput>>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<SwizzleConstants> for ValuesInIteratorRangeGenerator<SwizzleConstants> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<SwizzleConstants> {
        <ValuesInIteratorRangeGenerator<SwizzleConstants>>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<TestCaseData> for ValuesInIteratorRangeGenerator<TestCaseData> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<TestCaseData> {
        <ValuesInIteratorRangeGenerator<TestCaseData>>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<AddressType> for ValuesInIteratorRangeGenerator<AddressType> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<AddressType> {
        <ValuesInIteratorRangeGenerator<AddressType>>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<CompileType> for ValuesInIteratorRangeGenerator<CompileType> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<CompileType> {
        <ValuesInIteratorRangeGenerator<CompileType>>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<TrapHandlerStyle> for ValuesInIteratorRangeGenerator<TrapHandlerStyle> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<TrapHandlerStyle> {
        <ValuesInIteratorRangeGenerator<TrapHandlerStyle>>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<ValueType> for ValuesInIteratorRangeGenerator<ValueType> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<ValueType> {
        <ValuesInIteratorRangeGenerator<ValueType>>::begin(this)
    }
}

pub trait End<T>: Sized {
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<T>;
}

#[cfg(feature = "unittests")]
impl End<bool> for ValuesInIteratorRangeGenerator<bool, VectorBoolAllocator> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<bool> {
        ValuesInIteratorRangeGenerator::<bool, VectorBoolAllocator>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<path> for ValuesInIteratorRangeGenerator<path> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<path> {
        <ValuesInIteratorRangeGenerator<path>>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<StrongAlias<SharedFlagTag, bool>> for ValuesInIteratorRangeGeneratorSharedFlag {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceSharedFlag {
        ValuesInIteratorRangeGeneratorSharedFlag::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<FlagAndName> for ValuesInIteratorRangeGenerator<FlagAndName> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<FlagAndName> {
        <ValuesInIteratorRangeGenerator<FlagAndName>>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<MachineRepresentation> for ValuesInIteratorRangeGenerator<MachineRepresentation> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<MachineRepresentation> {
        <ValuesInIteratorRangeGenerator<MachineRepresentation>>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<MachineType> for ValuesInIteratorRangeGenerator<MachineType> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<MachineType> {
        <ValuesInIteratorRangeGenerator<MachineType>>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<MicrotaskQueueTestConfig> for ValuesInIteratorRangeGenerator<MicrotaskQueueTestConfig> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<MicrotaskQueueTestConfig> {
        <ValuesInIteratorRangeGenerator<MicrotaskQueueTestConfig>>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<FunctionId> for ValuesInIteratorRangeGenerator<FunctionId> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<FunctionId> {
        <ValuesInIteratorRangeGenerator<FunctionId>>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<ParameterType> for ValuesInIteratorRangeGenerator<ParameterType> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<ParameterType> {
        <ValuesInIteratorRangeGenerator<ParameterType>>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<ElementAccess> for ValuesInIteratorRangeGenerator<ElementAccess> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<ElementAccess> {
        <ValuesInIteratorRangeGenerator<ElementAccess>>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<WriteBarrierKind> for ValuesInIteratorRangeGenerator<WriteBarrierKind> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<WriteBarrierKind> {
        <ValuesInIteratorRangeGenerator<WriteBarrierKind>>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<SharedOperator> for ValuesInIteratorRangeGenerator<SharedOperator> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<SharedOperator> {
        <ValuesInIteratorRangeGenerator<SharedOperator>>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<js_operator_unittest::SharedOperator>
    for ValuesInIteratorRangeGenerator<js_operator_unittest::SharedOperator>
{
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<js_operator_unittest::SharedOperator> {
        <ValuesInIteratorRangeGenerator<js_operator_unittest::SharedOperator>>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<PureOperator> for ValuesInIteratorRangeGenerator<PureOperator> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<PureOperator> {
        <ValuesInIteratorRangeGenerator<PureOperator>>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<BinaryOperation> for ValuesInIteratorRangeGenerator<BinaryOperation> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<BinaryOperation> {
        <ValuesInIteratorRangeGenerator<BinaryOperation>>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<LoadWithToInt64Extension> for ValuesInIteratorRangeGenerator<LoadWithToInt64Extension> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<LoadWithToInt64Extension> {
        <ValuesInIteratorRangeGenerator<LoadWithToInt64Extension>>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<MachInst> for ValuesInIteratorRangeGenerator<MachInst> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<MachInst> {
        <ValuesInIteratorRangeGenerator<MachInst>>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<MemoryAccess> for ValuesInIteratorRangeGenerator<MemoryAccess> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<MemoryAccess> {
        <ValuesInIteratorRangeGenerator<MemoryAccess>>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<AddOrSub128> for ValuesInIteratorRangeGenerator<AddOrSub128> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<AddOrSub128> {
        <ValuesInIteratorRangeGenerator<AddOrSub128>>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<ArchShuffle> for ValuesInIteratorRangeGenerator<ArchShuffle> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<ArchShuffle> {
        <ValuesInIteratorRangeGenerator<ArchShuffle>>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<BoundedLoop> for ValuesInIteratorRangeGenerator<BoundedLoop> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<BoundedLoop> {
        <ValuesInIteratorRangeGenerator<BoundedLoop>>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<BoundedPartialLoop> for ValuesInIteratorRangeGenerator<BoundedPartialLoop> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<BoundedPartialLoop> {
        <ValuesInIteratorRangeGenerator<BoundedPartialLoop>>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<OverflowBinopOp> for ValuesInIteratorRangeGenerator<OverflowBinopOp> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<OverflowBinopOp> {
        <ValuesInIteratorRangeGenerator<OverflowBinopOp>>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<ShuffleWithZeroInput> for ValuesInIteratorRangeGenerator<ShuffleWithZeroInput> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<ShuffleWithZeroInput> {
        <ValuesInIteratorRangeGenerator<ShuffleWithZeroInput>>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<SwizzleConstants> for ValuesInIteratorRangeGenerator<SwizzleConstants> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<SwizzleConstants> {
        <ValuesInIteratorRangeGenerator<SwizzleConstants>>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<TestCaseData> for ValuesInIteratorRangeGenerator<TestCaseData> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<TestCaseData> {
        <ValuesInIteratorRangeGenerator<TestCaseData>>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<AddressType> for ValuesInIteratorRangeGenerator<AddressType> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<AddressType> {
        <ValuesInIteratorRangeGenerator<AddressType>>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<CompileType> for ValuesInIteratorRangeGenerator<CompileType> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<CompileType> {
        <ValuesInIteratorRangeGenerator<CompileType>>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<TrapHandlerStyle> for ValuesInIteratorRangeGenerator<TrapHandlerStyle> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<TrapHandlerStyle> {
        <ValuesInIteratorRangeGenerator<TrapHandlerStyle>>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<ValueType> for ValuesInIteratorRangeGenerator<ValueType> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<ValueType> {
        <ValuesInIteratorRangeGenerator<ValueType>>::end(this)
    }
}

pub type ValuesInIteratorRangeGeneratorIteratorBool =
    ValuesInIteratorRangeGeneratorIterator<bool, __bit_iterator<VectorBoolAllocator, true>>;

pub type ValuesInIteratorRangeGeneratorIteratorSharedFlag =
    ValuesInIteratorRangeGeneratorIterator<StrongAlias<SharedFlagTag, bool>>;

pub type ValuesInIteratorRangeGeneratorIteratorVtableBool =
    ValuesInIteratorRangeGeneratorIteratorVtable<bool, __bit_iterator<VectorBoolAllocator, true>>;

pub type ValuesInIteratorRangeGeneratorIteratorVtableSharedFlag =
    ValuesInIteratorRangeGeneratorIteratorVtable<StrongAlias<SharedFlagTag, bool>>;

pub trait Advance: Sized {
    unsafe fn advance(this: *mut Self);
}

#[cfg(feature = "unittests")]
impl Advance for ValuesInIteratorRangeGeneratorIteratorBool {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { ValuesInIteratorRangeGeneratorIteratorBool::advance(this) }
}

#[cfg(feature = "unittests")]
impl Advance for ValuesInIteratorRangeGeneratorIterator<path> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { <ValuesInIteratorRangeGeneratorIterator<path>>::advance(this) }
}

#[cfg(feature = "unittests")]
impl Advance for ValuesInIteratorRangeGeneratorIteratorSharedFlag {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { ValuesInIteratorRangeGeneratorIteratorSharedFlag::advance(this) }
}

#[cfg(feature = "unittests")]
impl Advance for ValuesInIteratorRangeGeneratorIterator<FlagAndName> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { <ValuesInIteratorRangeGeneratorIterator<FlagAndName>>::advance(this) }
}

#[cfg(feature = "unittests")]
impl Advance for ValuesInIteratorRangeGeneratorIterator<MachineRepresentation> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) {
        <ValuesInIteratorRangeGeneratorIterator<MachineRepresentation>>::advance(this)
    }
}

#[cfg(feature = "unittests")]
impl Advance for ValuesInIteratorRangeGeneratorIterator<MachineType> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { <ValuesInIteratorRangeGeneratorIterator<MachineType>>::advance(this) }
}

#[cfg(feature = "unittests")]
impl Advance for ValuesInIteratorRangeGeneratorIterator<MicrotaskQueueTestConfig> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) {
        <ValuesInIteratorRangeGeneratorIterator<MicrotaskQueueTestConfig>>::advance(this)
    }
}

#[cfg(feature = "unittests")]
impl Advance for ValuesInIteratorRangeGeneratorIterator<FunctionId> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { <ValuesInIteratorRangeGeneratorIterator<FunctionId>>::advance(this) }
}

#[cfg(feature = "unittests")]
impl Advance for ValuesInIteratorRangeGeneratorIterator<ParameterType> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { <ValuesInIteratorRangeGeneratorIterator<ParameterType>>::advance(this) }
}

#[cfg(feature = "unittests")]
impl Advance for ValuesInIteratorRangeGeneratorIterator<ElementAccess> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { <ValuesInIteratorRangeGeneratorIterator<ElementAccess>>::advance(this) }
}

#[cfg(feature = "unittests")]
impl Advance for ValuesInIteratorRangeGeneratorIterator<WriteBarrierKind> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { <ValuesInIteratorRangeGeneratorIterator<WriteBarrierKind>>::advance(this) }
}

#[cfg(feature = "unittests")]
impl Advance for ValuesInIteratorRangeGeneratorIterator<SharedOperator> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { <ValuesInIteratorRangeGeneratorIterator<SharedOperator>>::advance(this) }
}

#[cfg(feature = "unittests")]
impl Advance for ValuesInIteratorRangeGeneratorIterator<js_operator_unittest::SharedOperator> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) {
        <ValuesInIteratorRangeGeneratorIterator<js_operator_unittest::SharedOperator>>::advance(this)
    }
}

#[cfg(feature = "unittests")]
impl Advance for ValuesInIteratorRangeGeneratorIterator<PureOperator> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { <ValuesInIteratorRangeGeneratorIterator<PureOperator>>::advance(this) }
}

#[cfg(feature = "unittests")]
impl Advance for ValuesInIteratorRangeGeneratorIterator<BinaryOperation> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { <ValuesInIteratorRangeGeneratorIterator<BinaryOperation>>::advance(this) }
}

#[cfg(feature = "unittests")]
impl Advance for ValuesInIteratorRangeGeneratorIterator<LoadWithToInt64Extension> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) {
        <ValuesInIteratorRangeGeneratorIterator<LoadWithToInt64Extension>>::advance(this)
    }
}

#[cfg(feature = "unittests")]
impl Advance for ValuesInIteratorRangeGeneratorIterator<MachInst> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { <ValuesInIteratorRangeGeneratorIterator<MachInst>>::advance(this) }
}

#[cfg(feature = "unittests")]
impl Advance for ValuesInIteratorRangeGeneratorIterator<MemoryAccess> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { <ValuesInIteratorRangeGeneratorIterator<MemoryAccess>>::advance(this) }
}

#[cfg(feature = "unittests")]
impl Advance for ValuesInIteratorRangeGeneratorIterator<AddOrSub128> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { <ValuesInIteratorRangeGeneratorIterator<AddOrSub128>>::advance(this) }
}

#[cfg(feature = "unittests")]
impl Advance for ValuesInIteratorRangeGeneratorIterator<ArchShuffle> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { <ValuesInIteratorRangeGeneratorIterator<ArchShuffle>>::advance(this) }
}

#[cfg(feature = "unittests")]
impl Advance for ValuesInIteratorRangeGeneratorIterator<BoundedLoop> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { <ValuesInIteratorRangeGeneratorIterator<BoundedLoop>>::advance(this) }
}

#[cfg(feature = "unittests")]
impl Advance for ValuesInIteratorRangeGeneratorIterator<BoundedPartialLoop> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { <ValuesInIteratorRangeGeneratorIterator<BoundedPartialLoop>>::advance(this) }
}

#[cfg(feature = "unittests")]
impl Advance for ValuesInIteratorRangeGeneratorIterator<OverflowBinopOp> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { <ValuesInIteratorRangeGeneratorIterator<OverflowBinopOp>>::advance(this) }
}

#[cfg(feature = "unittests")]
impl Advance for ValuesInIteratorRangeGeneratorIterator<ShuffleWithZeroInput> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { <ValuesInIteratorRangeGeneratorIterator<ShuffleWithZeroInput>>::advance(this) }
}

#[cfg(feature = "unittests")]
impl Advance for ValuesInIteratorRangeGeneratorIterator<SwizzleConstants> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { <ValuesInIteratorRangeGeneratorIterator<SwizzleConstants>>::advance(this) }
}

#[cfg(feature = "unittests")]
impl Advance for ValuesInIteratorRangeGeneratorIterator<TestCaseData> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { <ValuesInIteratorRangeGeneratorIterator<TestCaseData>>::advance(this) }
}

#[cfg(feature = "unittests")]
impl Advance for ValuesInIteratorRangeGeneratorIterator<AddressType> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { <ValuesInIteratorRangeGeneratorIterator<AddressType>>::advance(this) }
}

#[cfg(feature = "unittests")]
impl Advance for ValuesInIteratorRangeGeneratorIterator<CompileType> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { <ValuesInIteratorRangeGeneratorIterator<CompileType>>::advance(this) }
}

#[cfg(feature = "unittests")]
impl Advance for ValuesInIteratorRangeGeneratorIterator<TrapHandlerStyle> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { <ValuesInIteratorRangeGeneratorIterator<TrapHandlerStyle>>::advance(this) }
}

#[cfg(feature = "unittests")]
impl Advance for ValuesInIteratorRangeGeneratorIterator<ValueType> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { <ValuesInIteratorRangeGeneratorIterator<ValueType>>::advance(this) }
}

pub trait Clone_<T>: Sized {
    unsafe fn clone(this: *const Self) -> *mut ParamIteratorInterfaceVtable<T>;
}

#[cfg(feature = "unittests")]
impl Clone_<bool> for ValuesInIteratorRangeGeneratorIteratorBool {
    #[inline(always)]
    unsafe fn clone(this: *const Self) -> *mut ParamIteratorInterfaceVtable<bool> {
        ValuesInIteratorRangeGeneratorIteratorBool::clone(this)
    }
}

#[cfg(feature = "unittests")]
impl Clone_<StrongAlias<SharedFlagTag, bool>> for ValuesInIteratorRangeGeneratorIteratorSharedFlag {
    #[inline(always)]
    unsafe fn clone(this: *const Self) -> *mut ParamIteratorInterfaceSharedFlag {
        ValuesInIteratorRangeGeneratorIteratorSharedFlag::clone(this)
    }
}

#[cfg(feature = "unittests")]
impl Clone_<MachineRepresentation> for ValuesInIteratorRangeGeneratorIterator<MachineRepresentation> {
    #[inline(always)]
    unsafe fn clone(this: *const Self) -> *mut ParamIteratorInterfaceVtable<MachineRepresentation> {
        <ValuesInIteratorRangeGeneratorIterator<MachineRepresentation>>::clone(this)
    }
}

#[cfg(feature = "unittests")]
impl Clone_<MachineType> for ValuesInIteratorRangeGeneratorIterator<MachineType> {
    #[inline(always)]
    unsafe fn clone(this: *const Self) -> *mut ParamIteratorInterfaceVtable<MachineType> {
        <ValuesInIteratorRangeGeneratorIterator<MachineType>>::clone(this)
    }
}

#[cfg(feature = "unittests")]
impl Clone_<ParameterType> for ValuesInIteratorRangeGeneratorIterator<ParameterType> {
    #[inline(always)]
    unsafe fn clone(this: *const Self) -> *mut ParamIteratorInterfaceVtable<ParameterType> {
        <ValuesInIteratorRangeGeneratorIterator<ParameterType>>::clone(this)
    }
}

#[cfg(feature = "unittests")]
impl Clone_<WriteBarrierKind> for ValuesInIteratorRangeGeneratorIterator<WriteBarrierKind> {
    #[inline(always)]
    unsafe fn clone(this: *const Self) -> *mut ParamIteratorInterfaceVtable<WriteBarrierKind> {
        <ValuesInIteratorRangeGeneratorIterator<WriteBarrierKind>>::clone(this)
    }
}

#[cfg(feature = "unittests")]
impl Clone_<TestCaseData> for ValuesInIteratorRangeGeneratorIterator<TestCaseData> {
    #[inline(always)]
    unsafe fn clone(this: *const Self) -> *mut ParamIteratorInterfaceVtable<TestCaseData> {
        <ValuesInIteratorRangeGeneratorIterator<TestCaseData>>::clone(this)
    }
}

#[cfg(feature = "unittests")]
impl Clone_<ValueType> for ValuesInIteratorRangeGeneratorIterator<ValueType> {
    #[inline(always)]
    unsafe fn clone(this: *const Self) -> *mut ParamIteratorInterfaceVtable<ValueType> {
        <ValuesInIteratorRangeGeneratorIterator<ValueType>>::clone(this)
    }
}

pub trait Current<T>: Sized {
    unsafe fn current(this: *const Self) -> *const T;
}

#[cfg(feature = "unittests")]
impl Current<bool> for ValuesInIteratorRangeGeneratorIteratorBool {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const bool { ValuesInIteratorRangeGeneratorIteratorBool::current(this) }
}

#[cfg(feature = "unittests")]
impl Current<path> for ValuesInIteratorRangeGeneratorIterator<path> {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const path {
        <ValuesInIteratorRangeGeneratorIterator<path>>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<StrongAlias<SharedFlagTag, bool>> for ValuesInIteratorRangeGeneratorIteratorSharedFlag {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const StrongAlias<SharedFlagTag, bool> {
        ValuesInIteratorRangeGeneratorIteratorSharedFlag::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<FlagAndName> for ValuesInIteratorRangeGeneratorIterator<FlagAndName> {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const FlagAndName {
        <ValuesInIteratorRangeGeneratorIterator<FlagAndName>>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<MachineRepresentation> for ValuesInIteratorRangeGeneratorIterator<MachineRepresentation> {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const MachineRepresentation {
        <ValuesInIteratorRangeGeneratorIterator<MachineRepresentation>>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<MachineType> for ValuesInIteratorRangeGeneratorIterator<MachineType> {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const MachineType {
        <ValuesInIteratorRangeGeneratorIterator<MachineType>>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<MicrotaskQueueTestConfig> for ValuesInIteratorRangeGeneratorIterator<MicrotaskQueueTestConfig> {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const MicrotaskQueueTestConfig {
        <ValuesInIteratorRangeGeneratorIterator<MicrotaskQueueTestConfig>>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<FunctionId> for ValuesInIteratorRangeGeneratorIterator<FunctionId> {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const FunctionId {
        <ValuesInIteratorRangeGeneratorIterator<FunctionId>>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<ParameterType> for ValuesInIteratorRangeGeneratorIterator<ParameterType> {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const ParameterType {
        <ValuesInIteratorRangeGeneratorIterator<ParameterType>>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<ElementAccess> for ValuesInIteratorRangeGeneratorIterator<ElementAccess> {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const ElementAccess {
        <ValuesInIteratorRangeGeneratorIterator<ElementAccess>>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<WriteBarrierKind> for ValuesInIteratorRangeGeneratorIterator<WriteBarrierKind> {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const WriteBarrierKind {
        <ValuesInIteratorRangeGeneratorIterator<WriteBarrierKind>>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<SharedOperator> for ValuesInIteratorRangeGeneratorIterator<SharedOperator> {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const SharedOperator {
        <ValuesInIteratorRangeGeneratorIterator<SharedOperator>>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<js_operator_unittest::SharedOperator>
    for ValuesInIteratorRangeGeneratorIterator<js_operator_unittest::SharedOperator>
{
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const js_operator_unittest::SharedOperator {
        <ValuesInIteratorRangeGeneratorIterator<js_operator_unittest::SharedOperator>>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<PureOperator> for ValuesInIteratorRangeGeneratorIterator<PureOperator> {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const PureOperator {
        <ValuesInIteratorRangeGeneratorIterator<PureOperator>>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<BinaryOperation> for ValuesInIteratorRangeGeneratorIterator<BinaryOperation> {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const BinaryOperation {
        <ValuesInIteratorRangeGeneratorIterator<BinaryOperation>>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<LoadWithToInt64Extension> for ValuesInIteratorRangeGeneratorIterator<LoadWithToInt64Extension> {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const LoadWithToInt64Extension {
        <ValuesInIteratorRangeGeneratorIterator<LoadWithToInt64Extension>>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<MachInst> for ValuesInIteratorRangeGeneratorIterator<MachInst> {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const MachInst {
        <ValuesInIteratorRangeGeneratorIterator<MachInst>>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<MemoryAccess> for ValuesInIteratorRangeGeneratorIterator<MemoryAccess> {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const MemoryAccess {
        <ValuesInIteratorRangeGeneratorIterator<MemoryAccess>>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<AddOrSub128> for ValuesInIteratorRangeGeneratorIterator<AddOrSub128> {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const AddOrSub128 {
        <ValuesInIteratorRangeGeneratorIterator<AddOrSub128>>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<ArchShuffle> for ValuesInIteratorRangeGeneratorIterator<ArchShuffle> {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const ArchShuffle {
        <ValuesInIteratorRangeGeneratorIterator<ArchShuffle>>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<BoundedLoop> for ValuesInIteratorRangeGeneratorIterator<BoundedLoop> {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const BoundedLoop {
        <ValuesInIteratorRangeGeneratorIterator<BoundedLoop>>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<BoundedPartialLoop> for ValuesInIteratorRangeGeneratorIterator<BoundedPartialLoop> {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const BoundedPartialLoop {
        <ValuesInIteratorRangeGeneratorIterator<BoundedPartialLoop>>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<OverflowBinopOp> for ValuesInIteratorRangeGeneratorIterator<OverflowBinopOp> {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const OverflowBinopOp {
        <ValuesInIteratorRangeGeneratorIterator<OverflowBinopOp>>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<ShuffleWithZeroInput> for ValuesInIteratorRangeGeneratorIterator<ShuffleWithZeroInput> {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const ShuffleWithZeroInput {
        <ValuesInIteratorRangeGeneratorIterator<ShuffleWithZeroInput>>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<SwizzleConstants> for ValuesInIteratorRangeGeneratorIterator<SwizzleConstants> {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const SwizzleConstants {
        <ValuesInIteratorRangeGeneratorIterator<SwizzleConstants>>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<TestCaseData> for ValuesInIteratorRangeGeneratorIterator<TestCaseData> {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const TestCaseData {
        <ValuesInIteratorRangeGeneratorIterator<TestCaseData>>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<AddressType> for ValuesInIteratorRangeGeneratorIterator<AddressType> {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const AddressType {
        <ValuesInIteratorRangeGeneratorIterator<AddressType>>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<CompileType> for ValuesInIteratorRangeGeneratorIterator<CompileType> {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const CompileType {
        <ValuesInIteratorRangeGeneratorIterator<CompileType>>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<TrapHandlerStyle> for ValuesInIteratorRangeGeneratorIterator<TrapHandlerStyle> {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const TrapHandlerStyle {
        <ValuesInIteratorRangeGeneratorIterator<TrapHandlerStyle>>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<ValueType> for ValuesInIteratorRangeGeneratorIterator<ValueType> {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const ValueType {
        <ValuesInIteratorRangeGeneratorIterator<ValueType>>::current(this)
    }
}

pub trait Equals<T>: Sized {
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceVtable<T>) -> bool;
}

#[cfg(feature = "unittests")]
impl Equals<bool> for ValuesInIteratorRangeGeneratorIteratorBool {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceVtable<bool>) -> bool {
        ValuesInIteratorRangeGeneratorIteratorBool::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<path> for ValuesInIteratorRangeGeneratorIterator<path> {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceVtable<path>) -> bool {
        <ValuesInIteratorRangeGeneratorIterator<path>>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<StrongAlias<SharedFlagTag, bool>> for ValuesInIteratorRangeGeneratorIteratorSharedFlag {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceSharedFlag) -> bool {
        ValuesInIteratorRangeGeneratorIteratorSharedFlag::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<FlagAndName> for ValuesInIteratorRangeGeneratorIterator<FlagAndName> {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceVtable<FlagAndName>) -> bool {
        <ValuesInIteratorRangeGeneratorIterator<FlagAndName>>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<MachineRepresentation> for ValuesInIteratorRangeGeneratorIterator<MachineRepresentation> {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceVtable<MachineRepresentation>) -> bool {
        <ValuesInIteratorRangeGeneratorIterator<MachineRepresentation>>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<MachineType> for ValuesInIteratorRangeGeneratorIterator<MachineType> {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceVtable<MachineType>) -> bool {
        <ValuesInIteratorRangeGeneratorIterator<MachineType>>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<MicrotaskQueueTestConfig> for ValuesInIteratorRangeGeneratorIterator<MicrotaskQueueTestConfig> {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceVtable<MicrotaskQueueTestConfig>) -> bool {
        <ValuesInIteratorRangeGeneratorIterator<MicrotaskQueueTestConfig>>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<FunctionId> for ValuesInIteratorRangeGeneratorIterator<FunctionId> {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceVtable<FunctionId>) -> bool {
        <ValuesInIteratorRangeGeneratorIterator<FunctionId>>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<ParameterType> for ValuesInIteratorRangeGeneratorIterator<ParameterType> {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceVtable<ParameterType>) -> bool {
        <ValuesInIteratorRangeGeneratorIterator<ParameterType>>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<ElementAccess> for ValuesInIteratorRangeGeneratorIterator<ElementAccess> {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceVtable<ElementAccess>) -> bool {
        <ValuesInIteratorRangeGeneratorIterator<ElementAccess>>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<WriteBarrierKind> for ValuesInIteratorRangeGeneratorIterator<WriteBarrierKind> {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceVtable<WriteBarrierKind>) -> bool {
        <ValuesInIteratorRangeGeneratorIterator<WriteBarrierKind>>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<SharedOperator> for ValuesInIteratorRangeGeneratorIterator<SharedOperator> {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceVtable<SharedOperator>) -> bool {
        <ValuesInIteratorRangeGeneratorIterator<SharedOperator>>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<js_operator_unittest::SharedOperator>
    for ValuesInIteratorRangeGeneratorIterator<js_operator_unittest::SharedOperator>
{
    #[inline(always)]
    unsafe fn equals(
        this: *const Self,
        other: *const ParamIteratorInterfaceVtable<js_operator_unittest::SharedOperator>,
    ) -> bool {
        <ValuesInIteratorRangeGeneratorIterator<js_operator_unittest::SharedOperator>>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<PureOperator> for ValuesInIteratorRangeGeneratorIterator<PureOperator> {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceVtable<PureOperator>) -> bool {
        <ValuesInIteratorRangeGeneratorIterator<PureOperator>>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<BinaryOperation> for ValuesInIteratorRangeGeneratorIterator<BinaryOperation> {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceVtable<BinaryOperation>) -> bool {
        <ValuesInIteratorRangeGeneratorIterator<BinaryOperation>>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<LoadWithToInt64Extension> for ValuesInIteratorRangeGeneratorIterator<LoadWithToInt64Extension> {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceVtable<LoadWithToInt64Extension>) -> bool {
        <ValuesInIteratorRangeGeneratorIterator<LoadWithToInt64Extension>>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<MachInst> for ValuesInIteratorRangeGeneratorIterator<MachInst> {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceVtable<MachInst>) -> bool {
        <ValuesInIteratorRangeGeneratorIterator<MachInst>>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<MemoryAccess> for ValuesInIteratorRangeGeneratorIterator<MemoryAccess> {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceVtable<MemoryAccess>) -> bool {
        <ValuesInIteratorRangeGeneratorIterator<MemoryAccess>>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<AddOrSub128> for ValuesInIteratorRangeGeneratorIterator<AddOrSub128> {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceVtable<AddOrSub128>) -> bool {
        <ValuesInIteratorRangeGeneratorIterator<AddOrSub128>>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<ArchShuffle> for ValuesInIteratorRangeGeneratorIterator<ArchShuffle> {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceVtable<ArchShuffle>) -> bool {
        <ValuesInIteratorRangeGeneratorIterator<ArchShuffle>>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<BoundedLoop> for ValuesInIteratorRangeGeneratorIterator<BoundedLoop> {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceVtable<BoundedLoop>) -> bool {
        <ValuesInIteratorRangeGeneratorIterator<BoundedLoop>>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<BoundedPartialLoop> for ValuesInIteratorRangeGeneratorIterator<BoundedPartialLoop> {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceVtable<BoundedPartialLoop>) -> bool {
        <ValuesInIteratorRangeGeneratorIterator<BoundedPartialLoop>>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<OverflowBinopOp> for ValuesInIteratorRangeGeneratorIterator<OverflowBinopOp> {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceVtable<OverflowBinopOp>) -> bool {
        <ValuesInIteratorRangeGeneratorIterator<OverflowBinopOp>>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<ShuffleWithZeroInput> for ValuesInIteratorRangeGeneratorIterator<ShuffleWithZeroInput> {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceVtable<ShuffleWithZeroInput>) -> bool {
        <ValuesInIteratorRangeGeneratorIterator<ShuffleWithZeroInput>>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<SwizzleConstants> for ValuesInIteratorRangeGeneratorIterator<SwizzleConstants> {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceVtable<SwizzleConstants>) -> bool {
        <ValuesInIteratorRangeGeneratorIterator<SwizzleConstants>>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<TestCaseData> for ValuesInIteratorRangeGeneratorIterator<TestCaseData> {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceVtable<TestCaseData>) -> bool {
        <ValuesInIteratorRangeGeneratorIterator<TestCaseData>>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<AddressType> for ValuesInIteratorRangeGeneratorIterator<AddressType> {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceVtable<AddressType>) -> bool {
        <ValuesInIteratorRangeGeneratorIterator<AddressType>>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<CompileType> for ValuesInIteratorRangeGeneratorIterator<CompileType> {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceVtable<CompileType>) -> bool {
        <ValuesInIteratorRangeGeneratorIterator<CompileType>>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<TrapHandlerStyle> for ValuesInIteratorRangeGeneratorIterator<TrapHandlerStyle> {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceVtable<TrapHandlerStyle>) -> bool {
        <ValuesInIteratorRangeGeneratorIterator<TrapHandlerStyle>>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<ValueType> for ValuesInIteratorRangeGeneratorIterator<ValueType> {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceVtable<ValueType>) -> bool {
        <ValuesInIteratorRangeGeneratorIterator<ValueType>>::equals(this, other)
    }
}

/// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
///
/// Default parameterized test name generator, returns a string containing the
/// integer test parameter index.
pub unsafe fn default_param_name_2<ParamType: Copy>(ret: *mut basic_string<i8>, info: TestParamInfo<ParamType>) {
    to_string_usize(ret, info.index);
}

pub unsafe fn default_param_name<ParamType: Copy>(ret: *mut basic_string<i8>, info: *const TestParamInfo<ParamType>) {
    to_string_usize(ret, (*info).index);
}

pub unsafe fn test_not_empty<T: Copy>(p1: *const T) {}

/// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
///
/// Stores a parameter value and later creates tests parameterized with that
/// value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedTestFactory_2<TestClass, T> {
    pub base: TestFactoryBase,
    pub parameter: T,
    pub _of: std::marker::PhantomData<TestClass>,
}

#[cfg(feature = "unittests")]
pub type ParameterizedTestFactorySlotConstraintTestSlotConstraintTest =
    ParameterizedTestFactory_2<SlotConstraintTestSlotConstraintTest, tuple_2<ParameterType, i32>>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestFactoryMachineLoadOperatorTestInstancesAreGloballySharedTest = ParameterizedTestFactory_2<
    MachineLoadOperatorTestInstancesAreGloballySharedTest,
    tuple_2<MachineRepresentation, MachineType>,
>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestFactoryMachineLoadOperatorTestNumberOfInputsAndOutputsTest = ParameterizedTestFactory_2<
    MachineLoadOperatorTestNumberOfInputsAndOutputsTest,
    tuple_2<MachineRepresentation, MachineType>,
>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestFactoryMachineLoadOperatorTestOpcodeIsCorrectTest =
    ParameterizedTestFactory_2<MachineLoadOperatorTestOpcodeIsCorrectTest, tuple_2<MachineRepresentation, MachineType>>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestFactoryMachineLoadOperatorTestParameterIsCorrectTest = ParameterizedTestFactory_2<
    MachineLoadOperatorTestParameterIsCorrectTest,
    tuple_2<MachineRepresentation, MachineType>,
>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestFactorySourcePositionTestSourcePositionsEquivalentTest =
    ParameterizedTestFactory_2<SourcePositionTestSourcePositionsEquivalentTest, tuple_2<i32, TestCaseData>>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestFactoryParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest =
    ParameterizedTestFactory_2<
        ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest,
        tuple_2<bool, bool>,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedTestFactory<TestClass, T> {
    pub destroy: unsafe fn(*mut ParameterizedTestFactory_2<TestClass, T>),
    pub delete: unsafe fn(*mut ParameterizedTestFactory_2<TestClass, T>),
    pub create_test: unsafe fn(*mut ParameterizedTestFactory_2<TestClass, T>) -> *mut Test,
    pub _of: std::marker::PhantomData<TestClass>,
}

#[cfg(feature = "unittests")]
pub type ParameterizedTestFactoryVtableSlotConstraintTestSlotConstraintTest =
    ParameterizedTestFactory<SlotConstraintTestSlotConstraintTest, tuple_2<ParameterType, i32>>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestFactoryVtableMachineLoadOperatorTestInstancesAreGloballySharedTest = ParameterizedTestFactory<
    MachineLoadOperatorTestInstancesAreGloballySharedTest,
    tuple_2<MachineRepresentation, MachineType>,
>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestFactoryVtableMachineLoadOperatorTestNumberOfInputsAndOutputsTest = ParameterizedTestFactory<
    MachineLoadOperatorTestNumberOfInputsAndOutputsTest,
    tuple_2<MachineRepresentation, MachineType>,
>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestFactoryVtableMachineLoadOperatorTestOpcodeIsCorrectTest =
    ParameterizedTestFactory<MachineLoadOperatorTestOpcodeIsCorrectTest, tuple_2<MachineRepresentation, MachineType>>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestFactoryVtableMachineLoadOperatorTestParameterIsCorrectTest = ParameterizedTestFactory<
    MachineLoadOperatorTestParameterIsCorrectTest,
    tuple_2<MachineRepresentation, MachineType>,
>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestFactoryVtableSourcePositionTestSourcePositionsEquivalentTest =
    ParameterizedTestFactory<SourcePositionTestSourcePositionsEquivalentTest, tuple_2<i32, TestCaseData>>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestFactoryVtableParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest =
    ParameterizedTestFactory<
        ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest,
        tuple_2<bool, bool>,
    >;

pub trait New<T>: Sized {
    unsafe fn new(parameter: T) -> Self;
}

#[cfg(feature = "unittests")]
impl New<FunctionId> for ParameterizedTestFactory_2<BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest, FunctionId> {
    #[inline(always)]
    unsafe fn new(parameter: FunctionId) -> Self {
        ParameterizedTestFactory_2::<BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest, FunctionId>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<MicrotaskQueueTestConfig>
    for ParameterizedTestFactory_2<MicrotaskQueueTestBufferGrowthTest, MicrotaskQueueTestConfig>
{
    #[inline(always)]
    unsafe fn new(parameter: MicrotaskQueueTestConfig) -> Self {
        ParameterizedTestFactory_2::<MicrotaskQueueTestBufferGrowthTest, MicrotaskQueueTestConfig>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<MicrotaskQueueTestConfig>
    for ParameterizedTestFactory_2<MicrotaskQueueTestDetachGlobalChainTest, MicrotaskQueueTestConfig>
{
    #[inline(always)]
    unsafe fn new(parameter: MicrotaskQueueTestConfig) -> Self {
        ParameterizedTestFactory_2::<MicrotaskQueueTestDetachGlobalChainTest, MicrotaskQueueTestConfig>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<MicrotaskQueueTestConfig>
    for ParameterizedTestFactory_2<MicrotaskQueueTestDetachGlobalEnqueueTest, MicrotaskQueueTestConfig>
{
    #[inline(always)]
    unsafe fn new(parameter: MicrotaskQueueTestConfig) -> Self {
        ParameterizedTestFactory_2::<MicrotaskQueueTestDetachGlobalEnqueueTest, MicrotaskQueueTestConfig>::new(
            parameter,
        )
    }
}

#[cfg(feature = "unittests")]
impl New<MicrotaskQueueTestConfig>
    for ParameterizedTestFactory_2<MicrotaskQueueTestDetachGlobalHandlerContextTest, MicrotaskQueueTestConfig>
{
    #[inline(always)]
    unsafe fn new(parameter: MicrotaskQueueTestConfig) -> Self {
        ParameterizedTestFactory_2::<MicrotaskQueueTestDetachGlobalHandlerContextTest, MicrotaskQueueTestConfig>::new(
            parameter,
        )
    }
}

#[cfg(feature = "unittests")]
impl New<MicrotaskQueueTestConfig>
    for ParameterizedTestFactory_2<MicrotaskQueueTestDetachGlobalInactiveHandlerTest, MicrotaskQueueTestConfig>
{
    #[inline(always)]
    unsafe fn new(parameter: MicrotaskQueueTestConfig) -> Self {
        ParameterizedTestFactory_2::<MicrotaskQueueTestDetachGlobalInactiveHandlerTest, MicrotaskQueueTestConfig>::new(
            parameter,
        )
    }
}

#[cfg(feature = "unittests")]
impl New<MicrotaskQueueTestConfig>
    for ParameterizedTestFactory_2<
        MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest,
        MicrotaskQueueTestConfig,
    >
{
    #[inline(always)]
    unsafe fn new(parameter: MicrotaskQueueTestConfig) -> Self {
        ParameterizedTestFactory_2::<
            MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest,
            MicrotaskQueueTestConfig,
        >::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<MicrotaskQueueTestConfig>
    for ParameterizedTestFactory_2<
        MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest,
        MicrotaskQueueTestConfig,
    >
{
    #[inline(always)]
    unsafe fn new(parameter: MicrotaskQueueTestConfig) -> Self {
        ParameterizedTestFactory_2::<
            MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest,
            MicrotaskQueueTestConfig,
        >::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<MicrotaskQueueTestConfig>
    for ParameterizedTestFactory_2<
        MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest,
        MicrotaskQueueTestConfig,
    >
{
    #[inline(always)]
    unsafe fn new(parameter: MicrotaskQueueTestConfig) -> Self {
        ParameterizedTestFactory_2::<
            MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest,
            MicrotaskQueueTestConfig,
        >::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<MicrotaskQueueTestConfig>
    for ParameterizedTestFactory_2<MicrotaskQueueTestDetachGlobalRunTest, MicrotaskQueueTestConfig>
{
    #[inline(always)]
    unsafe fn new(parameter: MicrotaskQueueTestConfig) -> Self {
        ParameterizedTestFactory_2::<MicrotaskQueueTestDetachGlobalRunTest, MicrotaskQueueTestConfig>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<MicrotaskQueueTestConfig>
    for ParameterizedTestFactory_2<MicrotaskQueueTestEnqueueAndRunTest, MicrotaskQueueTestConfig>
{
    #[inline(always)]
    unsafe fn new(parameter: MicrotaskQueueTestConfig) -> Self {
        ParameterizedTestFactory_2::<MicrotaskQueueTestEnqueueAndRunTest, MicrotaskQueueTestConfig>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<MicrotaskQueueTestConfig>
    for ParameterizedTestFactory_2<MicrotaskQueueTestMicrotasksScopeTest, MicrotaskQueueTestConfig>
{
    #[inline(always)]
    unsafe fn new(parameter: MicrotaskQueueTestConfig) -> Self {
        ParameterizedTestFactory_2::<MicrotaskQueueTestMicrotasksScopeTest, MicrotaskQueueTestConfig>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<MicrotaskQueueTestConfig>
    for ParameterizedTestFactory_2<MicrotaskQueueTestPromiseHandlerContextTest, MicrotaskQueueTestConfig>
{
    #[inline(always)]
    unsafe fn new(parameter: MicrotaskQueueTestConfig) -> Self {
        ParameterizedTestFactory_2::<MicrotaskQueueTestPromiseHandlerContextTest, MicrotaskQueueTestConfig>::new(
            parameter,
        )
    }
}

#[cfg(feature = "unittests")]
impl New<MicrotaskQueueTestConfig>
    for ParameterizedTestFactory_2<MicrotaskQueueTestSetMicrotasksPolicyTest, MicrotaskQueueTestConfig>
{
    #[inline(always)]
    unsafe fn new(parameter: MicrotaskQueueTestConfig) -> Self {
        ParameterizedTestFactory_2::<MicrotaskQueueTestSetMicrotasksPolicyTest, MicrotaskQueueTestConfig>::new(
            parameter,
        )
    }
}

#[cfg(feature = "unittests")]
impl New<MicrotaskQueueTestConfig>
    for ParameterizedTestFactory_2<MicrotaskQueueTestVisitRootTest, MicrotaskQueueTestConfig>
{
    #[inline(always)]
    unsafe fn new(parameter: MicrotaskQueueTestConfig) -> Self {
        ParameterizedTestFactory_2::<MicrotaskQueueTestVisitRootTest, MicrotaskQueueTestConfig>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<tuple_2<ParameterType, i32>> for ParameterizedTestFactorySlotConstraintTestSlotConstraintTest {
    #[inline(always)]
    unsafe fn new(parameter: tuple_2<ParameterType, i32>) -> Self {
        ParameterizedTestFactorySlotConstraintTestSlotConstraintTest::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<LoadWithToInt64Extension>
    for ParameterizedTestFactory_2<
        TurboshaftInstructionSelectorChangeInt32ToInt64TestChangeInt32ToInt64WithLoadTest,
        LoadWithToInt64Extension,
    >
{
    #[inline(always)]
    unsafe fn new(parameter: LoadWithToInt64Extension) -> Self {
        ParameterizedTestFactory_2::<
            TurboshaftInstructionSelectorChangeInt32ToInt64TestChangeInt32ToInt64WithLoadTest,
            LoadWithToInt64Extension,
        >::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<AddOrSub128>
    for ParameterizedTestFactory_2<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128AliasingTest, AddOrSub128>
{
    #[inline(always)]
    unsafe fn new(parameter: AddOrSub128) -> Self {
        ParameterizedTestFactory_2::<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128AliasingTest, AddOrSub128>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<AddOrSub128>
    for ParameterizedTestFactory_2<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128ImmediateTest, AddOrSub128>
{
    #[inline(always)]
    unsafe fn new(parameter: AddOrSub128) -> Self {
        ParameterizedTestFactory_2::<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128ImmediateTest, AddOrSub128>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<AddOrSub128>
    for ParameterizedTestFactory_2<
        TurboshaftInstructionSelectorAddSub128TestWord64AddSub128UsesSameLoadForBothHalvesTest,
        AddOrSub128,
    >
{
    #[inline(always)]
    unsafe fn new(parameter: AddOrSub128) -> Self {
        ParameterizedTestFactory_2::<
            TurboshaftInstructionSelectorAddSub128TestWord64AddSub128UsesSameLoadForBothHalvesTest,
            AddOrSub128,
        >::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<AddOrSub128>
    for ParameterizedTestFactory_2<
        TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithBothMemoryOperandsTest,
        AddOrSub128,
    >
{
    #[inline(always)]
    unsafe fn new(parameter: AddOrSub128) -> Self {
        ParameterizedTestFactory_2::<
            TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithBothMemoryOperandsTest,
            AddOrSub128,
        >::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<AddOrSub128>
    for ParameterizedTestFactory_2<
        TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithMemoryOperandHighTest,
        AddOrSub128,
    >
{
    #[inline(always)]
    unsafe fn new(parameter: AddOrSub128) -> Self {
        ParameterizedTestFactory_2::<
            TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithMemoryOperandHighTest,
            AddOrSub128,
        >::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<AddOrSub128>
    for ParameterizedTestFactory_2<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128Test, AddOrSub128>
{
    #[inline(always)]
    unsafe fn new(parameter: AddOrSub128) -> Self {
        ParameterizedTestFactory_2::<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128Test, AddOrSub128>::new(
            parameter,
        )
    }
}

#[cfg(feature = "unittests")]
impl New<MachineType> for ParameterizedTestFactory_2<TurboshaftInstructionSelectorPhiTestDoublenessTest, MachineType> {
    #[inline(always)]
    unsafe fn new(parameter: MachineType) -> Self {
        ParameterizedTestFactory_2::<TurboshaftInstructionSelectorPhiTestDoublenessTest, MachineType>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<MachineType>
    for ParameterizedTestFactory_2<TurboshaftInstructionSelectorPhiTestReferencenessTest, MachineType>
{
    #[inline(always)]
    unsafe fn new(parameter: MachineType) -> Self {
        ParameterizedTestFactory_2::<TurboshaftInstructionSelectorPhiTestReferencenessTest, MachineType>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<MachineType> for ParameterizedTestFactory_2<TurboshaftInstructionSelectorPhiTestSingleInputTest, MachineType> {
    #[inline(always)]
    unsafe fn new(parameter: MachineType) -> Self {
        ParameterizedTestFactory_2::<TurboshaftInstructionSelectorPhiTestSingleInputTest, MachineType>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<TupleSharedFlagStrongAliasValueType>
    for ParameterizedTestFactory_2<
        FunctionBodyDecoderTestAtomicInvalidPackedArrayTest,
        TupleSharedFlagStrongAliasValueType,
    >
{
    #[inline(always)]
    unsafe fn new(parameter: TupleSharedFlagStrongAliasValueType) -> Self {
        ParameterizedTestFactory_2::<
            FunctionBodyDecoderTestAtomicInvalidPackedArrayTest,
            TupleSharedFlagStrongAliasValueType,
        >::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<TupleSharedFlagStrongAliasValueType>
    for ParameterizedTestFactory_2<
        FunctionBodyDecoderTestAtomicInvalidPackedStructTest,
        TupleSharedFlagStrongAliasValueType,
    >
{
    #[inline(always)]
    unsafe fn new(parameter: TupleSharedFlagStrongAliasValueType) -> Self {
        ParameterizedTestFactory_2::<
            FunctionBodyDecoderTestAtomicInvalidPackedStructTest,
            TupleSharedFlagStrongAliasValueType,
        >::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<TupleBoolValueType>
    for ParameterizedTestFactory_2<FunctionBodyDecoderTestAtomicInvalidArrayTest, TupleBoolValueType>
{
    #[inline(always)]
    unsafe fn new(parameter: TupleBoolValueType) -> Self {
        ParameterizedTestFactory_2::<FunctionBodyDecoderTestAtomicInvalidArrayTest, TupleBoolValueType>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<TupleBoolValueType>
    for ParameterizedTestFactory_2<FunctionBodyDecoderTestAtomicInvalidStructTest, TupleBoolValueType>
{
    #[inline(always)]
    unsafe fn new(parameter: TupleBoolValueType) -> Self {
        ParameterizedTestFactory_2::<FunctionBodyDecoderTestAtomicInvalidStructTest, TupleBoolValueType>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<TupleBoolValueType>
    for ParameterizedTestFactory_2<FunctionBodyDecoderTestAtomicRMWInvalidArrayTest, TupleBoolValueType>
{
    #[inline(always)]
    unsafe fn new(parameter: TupleBoolValueType) -> Self {
        ParameterizedTestFactory_2::<FunctionBodyDecoderTestAtomicRMWInvalidArrayTest, TupleBoolValueType>::new(
            parameter,
        )
    }
}

#[cfg(feature = "unittests")]
impl New<TupleBoolValueType>
    for ParameterizedTestFactory_2<FunctionBodyDecoderTestAtomicRMWInvalidStructTest, TupleBoolValueType>
{
    #[inline(always)]
    unsafe fn new(parameter: TupleBoolValueType) -> Self {
        ParameterizedTestFactory_2::<FunctionBodyDecoderTestAtomicRMWInvalidStructTest, TupleBoolValueType>::new(
            parameter,
        )
    }
}

#[cfg(feature = "unittests")]
impl New<AddressType>
    for ParameterizedTestFactory_2<FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory32Test, AddressType>
{
    #[inline(always)]
    unsafe fn new(parameter: AddressType) -> Self {
        ParameterizedTestFactory_2::<FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory32Test, AddressType>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<AddressType>
    for ParameterizedTestFactory_2<FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory64Test, AddressType>
{
    #[inline(always)]
    unsafe fn new(parameter: AddressType) -> Self {
        ParameterizedTestFactory_2::<FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory64Test, AddressType>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<AddressType>
    for ParameterizedTestFactory_2<FunctionBodyDecoderTestOnBothMemoryTypesAddressTypesTest, AddressType>
{
    #[inline(always)]
    unsafe fn new(parameter: AddressType) -> Self {
        ParameterizedTestFactory_2::<FunctionBodyDecoderTestOnBothMemoryTypesAddressTypesTest, AddressType>::new(
            parameter,
        )
    }
}

#[cfg(feature = "unittests")]
impl New<AddressType>
    for ParameterizedTestFactory_2<FunctionBodyDecoderTestOnBothMemoryTypesCopyDifferentMemTypesTest, AddressType>
{
    #[inline(always)]
    unsafe fn new(parameter: AddressType) -> Self {
        ParameterizedTestFactory_2::<FunctionBodyDecoderTestOnBothMemoryTypesCopyDifferentMemTypesTest, AddressType>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<AddressType>
    for ParameterizedTestFactory_2<FunctionBodyDecoderTestOnBothMemoryTypesMemoryGrowTest, AddressType>
{
    #[inline(always)]
    unsafe fn new(parameter: AddressType) -> Self {
        ParameterizedTestFactory_2::<FunctionBodyDecoderTestOnBothMemoryTypesMemoryGrowTest, AddressType>::new(
            parameter,
        )
    }
}

#[cfg(feature = "unittests")]
impl New<AddressType>
    for ParameterizedTestFactory_2<FunctionBodyDecoderTestOnBothMemoryTypesMemorySizeTest, AddressType>
{
    #[inline(always)]
    unsafe fn new(parameter: AddressType) -> Self {
        ParameterizedTestFactory_2::<FunctionBodyDecoderTestOnBothMemoryTypesMemorySizeTest, AddressType>::new(
            parameter,
        )
    }
}

#[cfg(feature = "unittests")]
impl New<AddressType>
    for ParameterizedTestFactory_2<FunctionBodyDecoderTestTable64Table64CallIndirectTest, AddressType>
{
    #[inline(always)]
    unsafe fn new(parameter: AddressType) -> Self {
        ParameterizedTestFactory_2::<FunctionBodyDecoderTestTable64Table64CallIndirectTest, AddressType>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<AddressType>
    for ParameterizedTestFactory_2<FunctionBodyDecoderTestTable64Table64CopyDifferentTypesTest, AddressType>
{
    #[inline(always)]
    unsafe fn new(parameter: AddressType) -> Self {
        ParameterizedTestFactory_2::<FunctionBodyDecoderTestTable64Table64CopyDifferentTypesTest, AddressType>::new(
            parameter,
        )
    }
}

#[cfg(feature = "unittests")]
impl New<AddressType> for ParameterizedTestFactory_2<FunctionBodyDecoderTestTable64Table64CopyTest, AddressType> {
    #[inline(always)]
    unsafe fn new(parameter: AddressType) -> Self {
        ParameterizedTestFactory_2::<FunctionBodyDecoderTestTable64Table64CopyTest, AddressType>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<AddressType> for ParameterizedTestFactory_2<FunctionBodyDecoderTestTable64Table64FillTest, AddressType> {
    #[inline(always)]
    unsafe fn new(parameter: AddressType) -> Self {
        ParameterizedTestFactory_2::<FunctionBodyDecoderTestTable64Table64FillTest, AddressType>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<AddressType> for ParameterizedTestFactory_2<FunctionBodyDecoderTestTable64Table64GetTest, AddressType> {
    #[inline(always)]
    unsafe fn new(parameter: AddressType) -> Self {
        ParameterizedTestFactory_2::<FunctionBodyDecoderTestTable64Table64GetTest, AddressType>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<AddressType> for ParameterizedTestFactory_2<FunctionBodyDecoderTestTable64Table64GrowTest, AddressType> {
    #[inline(always)]
    unsafe fn new(parameter: AddressType) -> Self {
        ParameterizedTestFactory_2::<FunctionBodyDecoderTestTable64Table64GrowTest, AddressType>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<AddressType> for ParameterizedTestFactory_2<FunctionBodyDecoderTestTable64Table64InitTest, AddressType> {
    #[inline(always)]
    unsafe fn new(parameter: AddressType) -> Self {
        ParameterizedTestFactory_2::<FunctionBodyDecoderTestTable64Table64InitTest, AddressType>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<AddressType>
    for ParameterizedTestFactory_2<FunctionBodyDecoderTestTable64Table64ReturnCallIndirectTest, AddressType>
{
    #[inline(always)]
    unsafe fn new(parameter: AddressType) -> Self {
        ParameterizedTestFactory_2::<FunctionBodyDecoderTestTable64Table64ReturnCallIndirectTest, AddressType>::new(
            parameter,
        )
    }
}

#[cfg(feature = "unittests")]
impl New<AddressType> for ParameterizedTestFactory_2<FunctionBodyDecoderTestTable64Table64SetTest, AddressType> {
    #[inline(always)]
    unsafe fn new(parameter: AddressType) -> Self {
        ParameterizedTestFactory_2::<FunctionBodyDecoderTestTable64Table64SetTest, AddressType>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<AddressType> for ParameterizedTestFactory_2<FunctionBodyDecoderTestTable64Table64SizeTest, AddressType> {
    #[inline(always)]
    unsafe fn new(parameter: AddressType) -> Self {
        ParameterizedTestFactory_2::<FunctionBodyDecoderTestTable64Table64SizeTest, AddressType>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<tuple_2<bool, bool>>
    for ParameterizedTestFactoryParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest
{
    #[inline(always)]
    unsafe fn new(parameter: tuple_2<bool, bool>) -> Self {
        ParameterizedTestFactoryParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<TrapHandlerStyle>
    for ParameterizedTestFactory_2<TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest, TrapHandlerStyle>
{
    #[inline(always)]
    unsafe fn new(parameter: TrapHandlerStyle) -> Self {
        ParameterizedTestFactory_2::<TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest, TrapHandlerStyle>::new(
            parameter,
        )
    }
}

#[cfg(feature = "unittests")]
impl New<TrapHandlerStyle>
    for ParameterizedTestFactory_2<TrapHandlerTestTestCrashInWasmWrongCrashTypeTest, TrapHandlerStyle>
{
    #[inline(always)]
    unsafe fn new(parameter: TrapHandlerStyle) -> Self {
        ParameterizedTestFactory_2::<TrapHandlerTestTestCrashInWasmWrongCrashTypeTest, TrapHandlerStyle>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<TrapHandlerStyle> for ParameterizedTestFactory_2<TrapHandlerTestTestReleaseHandlerDataTest, TrapHandlerStyle> {
    #[inline(always)]
    unsafe fn new(parameter: TrapHandlerStyle) -> Self {
        ParameterizedTestFactory_2::<TrapHandlerTestTestReleaseHandlerDataTest, TrapHandlerStyle>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<TrapHandlerStyle>
    for ParameterizedTestFactory_2<TrapHandlerTestTestTrapHandlerRecoveryTest, TrapHandlerStyle>
{
    #[inline(always)]
    unsafe fn new(parameter: TrapHandlerStyle) -> Self {
        ParameterizedTestFactory_2::<TrapHandlerTestTestTrapHandlerRecoveryTest, TrapHandlerStyle>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<CompileType> for ParameterizedTestFactory_2<WasmUseCounterTestMemory64AndRefTypesTest, CompileType> {
    #[inline(always)]
    unsafe fn new(parameter: CompileType) -> Self {
        ParameterizedTestFactory_2::<WasmUseCounterTestMemory64AndRefTypesTest, CompileType>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<CompileType> for ParameterizedTestFactory_2<WasmUseCounterTestMemory64Test, CompileType> {
    #[inline(always)]
    unsafe fn new(parameter: CompileType) -> Self {
        ParameterizedTestFactory_2::<WasmUseCounterTestMemory64Test, CompileType>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<CompileType> for ParameterizedTestFactory_2<WasmUseCounterTestMemory64TwiceTest, CompileType> {
    #[inline(always)]
    unsafe fn new(parameter: CompileType) -> Self {
        ParameterizedTestFactory_2::<WasmUseCounterTestMemory64TwiceTest, CompileType>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<CompileType> for ParameterizedTestFactory_2<WasmUseCounterTestRefTestTest, CompileType> {
    #[inline(always)]
    unsafe fn new(parameter: CompileType) -> Self {
        ParameterizedTestFactory_2::<WasmUseCounterTestRefTestTest, CompileType>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<CompileType> for ParameterizedTestFactory_2<WasmUseCounterTestSimpleModuleTest, CompileType> {
    #[inline(always)]
    unsafe fn new(parameter: CompileType) -> Self {
        ParameterizedTestFactory_2::<WasmUseCounterTestSimpleModuleTest, CompileType>::new(parameter)
    }
}

#[cfg(feature = "unittests")]
impl New<CompileType> for ParameterizedTestFactory_2<WasmUseCounterTestStructNewTest, CompileType> {
    #[inline(always)]
    unsafe fn new(parameter: CompileType) -> Self {
        ParameterizedTestFactory_2::<WasmUseCounterTestStructNewTest, CompileType>::new(parameter)
    }
}

/// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
///
/// TestMetaFactoryBase is a base class for meta-factories that create
/// test factories for passing into make_and_register_test_info function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestMetaFactoryBase<ParamType> {
    pub vptr: *const rt::Table,
    pub _of: std::marker::PhantomData<ParamType>,
}

pub type TestMetaFactoryBaseBool = TestMetaFactoryBase<tuple_2<bool, bool>>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryBaseI32 = TestMetaFactoryBase<tuple_2<i32, TestCaseData>>;

pub type TestMetaFactoryBaseMachineRepresentation = TestMetaFactoryBase<tuple_2<MachineRepresentation, MachineType>>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryBaseParameterType = TestMetaFactoryBase<tuple_2<ParameterType, i32>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestMetaFactoryBase_2<ParamType, T = ParamType> {
    pub destroy: unsafe fn(*mut TestMetaFactoryBase<ParamType>),
    pub delete: unsafe fn(*mut TestMetaFactoryBase<ParamType>),
    pub create_test_factory: unsafe fn(*mut TestMetaFactoryBase<ParamType>, T) -> *mut TestFactoryBase,
    pub _of: std::marker::PhantomData<ParamType>,
}

pub type TestMetaFactoryBaseVtableBool = TestMetaFactoryBase_2<tuple_2<bool, bool>, u16>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryBaseVtableI32 = TestMetaFactoryBase_2<tuple_2<i32, TestCaseData>>;

pub type TestMetaFactoryBaseVtableMachineRepresentation =
    TestMetaFactoryBase_2<tuple_2<MachineRepresentation, MachineType>>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryBaseVtableParameterType = TestMetaFactoryBase_2<tuple_2<ParameterType, i32>, usize>;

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
pub struct TestMetaFactoryVtable<TestSuite, T> {
    pub base: TestMetaFactoryBase<T>,
    pub _of: std::marker::PhantomData<(TestSuite, T)>,
}

#[cfg(feature = "unittests")]
pub type TestMetaFactorySlotConstraintTestSlotConstraintTest =
    TestMetaFactoryVtable<SlotConstraintTestSlotConstraintTest, tuple_2<ParameterType, i32>>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryMachineLoadOperatorTestInstancesAreGloballySharedTest = TestMetaFactoryVtable<
    MachineLoadOperatorTestInstancesAreGloballySharedTest,
    tuple_2<MachineRepresentation, MachineType>,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryMachineLoadOperatorTestNumberOfInputsAndOutputsTest = TestMetaFactoryVtable<
    MachineLoadOperatorTestNumberOfInputsAndOutputsTest,
    tuple_2<MachineRepresentation, MachineType>,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryMachineLoadOperatorTestOpcodeIsCorrectTest =
    TestMetaFactoryVtable<MachineLoadOperatorTestOpcodeIsCorrectTest, tuple_2<MachineRepresentation, MachineType>>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryMachineLoadOperatorTestParameterIsCorrectTest =
    TestMetaFactoryVtable<MachineLoadOperatorTestParameterIsCorrectTest, tuple_2<MachineRepresentation, MachineType>>;

#[cfg(feature = "unittests")]
pub type TestMetaFactorySourcePositionTestSourcePositionsEquivalentTest =
    TestMetaFactoryVtable<SourcePositionTestSourcePositionsEquivalentTest, tuple_2<i32, TestCaseData>>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest =
    TestMetaFactoryVtable<
        ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest,
        tuple_2<bool, bool>,
    >;

impl<TestSuite: Copy, T: Copy> TestMetaFactoryVtable<TestSuite, T> {
    #[inline]
    pub unsafe fn create_test_factory(this: *mut Self, parameter: T) -> *mut TestFactoryBase
    where
        ParameterizedTestFactory_2<TestSuite, T>: New<T>,
    {
        rt::new_at(
            rt::operator_new(size_of::<ParameterizedTestFactory_2<TestSuite, T>>())
                as *mut ParameterizedTestFactory_2<TestSuite, T>,
            <ParameterizedTestFactory_2<TestSuite, T> as New<T>>::new(parameter),
        ) as *mut TestFactoryBase
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestMetaFactoryVtable_2<TestSuite, T, U = T> {
    pub destroy: unsafe fn(*mut TestMetaFactoryVtable<TestSuite, T>),
    pub delete: unsafe fn(*mut TestMetaFactoryVtable<TestSuite, T>),
    pub create_test_factory: unsafe fn(*mut TestMetaFactoryVtable<TestSuite, T>, U) -> *mut TestFactoryBase,
    pub _of: std::marker::PhantomData<(TestSuite, T)>,
}

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableBytecodeVerifierForbiddenRuntimeFunctionTestBasicTest =
    TestMetaFactoryVtable_2<BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest, FunctionId, i32>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableMicrotaskQueueTestBufferGrowthTest =
    TestMetaFactoryVtable_2<MicrotaskQueueTestBufferGrowthTest, MicrotaskQueueTestConfig, u16>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableMicrotaskQueueTestDetachGlobalChainTest =
    TestMetaFactoryVtable_2<MicrotaskQueueTestDetachGlobalChainTest, MicrotaskQueueTestConfig, u16>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableMicrotaskQueueTestDetachGlobalEnqueueTest =
    TestMetaFactoryVtable_2<MicrotaskQueueTestDetachGlobalEnqueueTest, MicrotaskQueueTestConfig, u16>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableMicrotaskQueueTestDetachGlobalHandlerContextTest =
    TestMetaFactoryVtable_2<MicrotaskQueueTestDetachGlobalHandlerContextTest, MicrotaskQueueTestConfig, u16>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableMicrotaskQueueTestDetachGlobalInactiveHandlerTest =
    TestMetaFactoryVtable_2<MicrotaskQueueTestDetachGlobalInactiveHandlerTest, MicrotaskQueueTestConfig, u16>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableMicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest = TestMetaFactoryVtable_2<
    MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest,
    MicrotaskQueueTestConfig,
    u16,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableMicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest = TestMetaFactoryVtable_2<
    MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest,
    MicrotaskQueueTestConfig,
    u16,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableMicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest =
    TestMetaFactoryVtable_2<MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest, MicrotaskQueueTestConfig, u16>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableMicrotaskQueueTestDetachGlobalRunTest =
    TestMetaFactoryVtable_2<MicrotaskQueueTestDetachGlobalRunTest, MicrotaskQueueTestConfig, u16>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableMicrotaskQueueTestEnqueueAndRunTest =
    TestMetaFactoryVtable_2<MicrotaskQueueTestEnqueueAndRunTest, MicrotaskQueueTestConfig, u16>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableMicrotaskQueueTestMicrotasksScopeTest =
    TestMetaFactoryVtable_2<MicrotaskQueueTestMicrotasksScopeTest, MicrotaskQueueTestConfig, u16>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableMicrotaskQueueTestPromiseHandlerContextTest =
    TestMetaFactoryVtable_2<MicrotaskQueueTestPromiseHandlerContextTest, MicrotaskQueueTestConfig, u16>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableMicrotaskQueueTestSetMicrotasksPolicyTest =
    TestMetaFactoryVtable_2<MicrotaskQueueTestSetMicrotasksPolicyTest, MicrotaskQueueTestConfig, u16>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableMicrotaskQueueTestVisitRootTest =
    TestMetaFactoryVtable_2<MicrotaskQueueTestVisitRootTest, MicrotaskQueueTestConfig, u16>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableSlotConstraintTestSlotConstraintTest =
    TestMetaFactoryVtable_2<SlotConstraintTestSlotConstraintTest, tuple_2<ParameterType, i32>, usize>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableMachineLoadOperatorTestInstancesAreGloballySharedTest = TestMetaFactoryVtable_2<
    MachineLoadOperatorTestInstancesAreGloballySharedTest,
    tuple_2<MachineRepresentation, MachineType>,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableMachineLoadOperatorTestNumberOfInputsAndOutputsTest = TestMetaFactoryVtable_2<
    MachineLoadOperatorTestNumberOfInputsAndOutputsTest,
    tuple_2<MachineRepresentation, MachineType>,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableMachineLoadOperatorTestOpcodeIsCorrectTest =
    TestMetaFactoryVtable_2<MachineLoadOperatorTestOpcodeIsCorrectTest, tuple_2<MachineRepresentation, MachineType>>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableMachineLoadOperatorTestParameterIsCorrectTest =
    TestMetaFactoryVtable_2<MachineLoadOperatorTestParameterIsCorrectTest, tuple_2<MachineRepresentation, MachineType>>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableTurboshaftInstructionSelectorChangeInt32ToInt64TestChangeInt32ToInt64WithLoadTest =
    TestMetaFactoryVtable_2<
        TurboshaftInstructionSelectorChangeInt32ToInt64TestChangeInt32ToInt64WithLoadTest,
        LoadWithToInt64Extension,
        usize,
    >;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableTurboshaftInstructionSelectorAddSub128TestWord64AddSub128AliasingTest =
    TestMetaFactoryVtable_2<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128AliasingTest, AddOrSub128, usize>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableTurboshaftInstructionSelectorAddSub128TestWord64AddSub128ImmediateTest =
    TestMetaFactoryVtable_2<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128ImmediateTest, AddOrSub128, usize>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableTurboshaftInstructionSelectorAddSub128TestWord64AddSub128UsesSameLoadForBothHalvesTest =
    TestMetaFactoryVtable_2<
        TurboshaftInstructionSelectorAddSub128TestWord64AddSub128UsesSameLoadForBothHalvesTest,
        AddOrSub128,
        usize,
    >;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableTurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithBothMemoryOperandsTest =
    TestMetaFactoryVtable_2<
        TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithBothMemoryOperandsTest,
        AddOrSub128,
        usize,
    >;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableTurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithMemoryOperandHighTest =
    TestMetaFactoryVtable_2<
        TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithMemoryOperandHighTest,
        AddOrSub128,
        usize,
    >;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableTurboshaftInstructionSelectorAddSub128TestWord64AddSub128Test =
    TestMetaFactoryVtable_2<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128Test, AddOrSub128, usize>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableTurboshaftInstructionSelectorPhiTestDoublenessTest =
    TestMetaFactoryVtable_2<TurboshaftInstructionSelectorPhiTestDoublenessTest, MachineType, u16>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableTurboshaftInstructionSelectorPhiTestReferencenessTest =
    TestMetaFactoryVtable_2<TurboshaftInstructionSelectorPhiTestReferencenessTest, MachineType, u16>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableTurboshaftInstructionSelectorPhiTestSingleInputTest =
    TestMetaFactoryVtable_2<TurboshaftInstructionSelectorPhiTestSingleInputTest, MachineType, u16>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableBytecodeGeneratorTestCompilationMatchesExpectationTest =
    TestMetaFactoryVtable_2<BytecodeGeneratorTestCompilationMatchesExpectationTest, path, *mut path>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableBytecodeGeneratorTestExpectationNonEmptyTest =
    TestMetaFactoryVtable_2<BytecodeGeneratorTestExpectationNonEmptyTest, path, *mut path>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableSourcePositionTestSourcePositionsEquivalentTest =
    TestMetaFactoryVtable_2<SourcePositionTestSourcePositionsEquivalentTest, tuple_2<i32, TestCaseData>>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableFunctionBodyDecoderTestAtomicInvalidPackedArrayTest = TestMetaFactoryVtable_2<
    FunctionBodyDecoderTestAtomicInvalidPackedArrayTest,
    TupleSharedFlagStrongAliasValueType,
    usize,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableFunctionBodyDecoderTestAtomicInvalidPackedStructTest = TestMetaFactoryVtable_2<
    FunctionBodyDecoderTestAtomicInvalidPackedStructTest,
    TupleSharedFlagStrongAliasValueType,
    usize,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableFunctionBodyDecoderTestAtomicInvalidArrayTest =
    TestMetaFactoryVtable_2<FunctionBodyDecoderTestAtomicInvalidArrayTest, TupleBoolValueType, usize>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableFunctionBodyDecoderTestAtomicInvalidStructTest =
    TestMetaFactoryVtable_2<FunctionBodyDecoderTestAtomicInvalidStructTest, TupleBoolValueType, usize>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableFunctionBodyDecoderTestAtomicRMWInvalidArrayTest =
    TestMetaFactoryVtable_2<FunctionBodyDecoderTestAtomicRMWInvalidArrayTest, TupleBoolValueType, usize>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableFunctionBodyDecoderTestAtomicRMWInvalidStructTest =
    TestMetaFactoryVtable_2<FunctionBodyDecoderTestAtomicRMWInvalidStructTest, TupleBoolValueType, usize>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableFunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory32Test =
    TestMetaFactoryVtable_2<FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory32Test, AddressType, u8>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableFunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory64Test =
    TestMetaFactoryVtable_2<FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory64Test, AddressType, u8>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableFunctionBodyDecoderTestOnBothMemoryTypesAddressTypesTest =
    TestMetaFactoryVtable_2<FunctionBodyDecoderTestOnBothMemoryTypesAddressTypesTest, AddressType, u8>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableFunctionBodyDecoderTestOnBothMemoryTypesCopyDifferentMemTypesTest =
    TestMetaFactoryVtable_2<FunctionBodyDecoderTestOnBothMemoryTypesCopyDifferentMemTypesTest, AddressType, u8>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableFunctionBodyDecoderTestOnBothMemoryTypesMemoryGrowTest =
    TestMetaFactoryVtable_2<FunctionBodyDecoderTestOnBothMemoryTypesMemoryGrowTest, AddressType, u8>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableFunctionBodyDecoderTestOnBothMemoryTypesMemorySizeTest =
    TestMetaFactoryVtable_2<FunctionBodyDecoderTestOnBothMemoryTypesMemorySizeTest, AddressType, u8>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableFunctionBodyDecoderTestTable64Table64CallIndirectTest =
    TestMetaFactoryVtable_2<FunctionBodyDecoderTestTable64Table64CallIndirectTest, AddressType, u8>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableFunctionBodyDecoderTestTable64Table64CopyDifferentTypesTest =
    TestMetaFactoryVtable_2<FunctionBodyDecoderTestTable64Table64CopyDifferentTypesTest, AddressType, u8>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableFunctionBodyDecoderTestTable64Table64CopyTest =
    TestMetaFactoryVtable_2<FunctionBodyDecoderTestTable64Table64CopyTest, AddressType, u8>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableFunctionBodyDecoderTestTable64Table64FillTest =
    TestMetaFactoryVtable_2<FunctionBodyDecoderTestTable64Table64FillTest, AddressType, u8>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableFunctionBodyDecoderTestTable64Table64GetTest =
    TestMetaFactoryVtable_2<FunctionBodyDecoderTestTable64Table64GetTest, AddressType, u8>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableFunctionBodyDecoderTestTable64Table64GrowTest =
    TestMetaFactoryVtable_2<FunctionBodyDecoderTestTable64Table64GrowTest, AddressType, u8>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableFunctionBodyDecoderTestTable64Table64InitTest =
    TestMetaFactoryVtable_2<FunctionBodyDecoderTestTable64Table64InitTest, AddressType, u8>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableFunctionBodyDecoderTestTable64Table64ReturnCallIndirectTest =
    TestMetaFactoryVtable_2<FunctionBodyDecoderTestTable64Table64ReturnCallIndirectTest, AddressType, u8>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableFunctionBodyDecoderTestTable64Table64SetTest =
    TestMetaFactoryVtable_2<FunctionBodyDecoderTestTable64Table64SetTest, AddressType, u8>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableFunctionBodyDecoderTestTable64Table64SizeTest =
    TestMetaFactoryVtable_2<FunctionBodyDecoderTestTable64Table64SizeTest, AddressType, u8>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest =
    TestMetaFactoryVtable_2<
        ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest,
        tuple_2<bool, bool>,
        u16,
    >;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableTrapHandlerTestTestCrashInWasmNoProtectedInstructionTest =
    TestMetaFactoryVtable_2<TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest, TrapHandlerStyle, i32>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableTrapHandlerTestTestCrashInWasmWrongCrashTypeTest =
    TestMetaFactoryVtable_2<TrapHandlerTestTestCrashInWasmWrongCrashTypeTest, TrapHandlerStyle, i32>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableTrapHandlerTestTestReleaseHandlerDataTest =
    TestMetaFactoryVtable_2<TrapHandlerTestTestReleaseHandlerDataTest, TrapHandlerStyle, i32>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableTrapHandlerTestTestTrapHandlerRecoveryTest =
    TestMetaFactoryVtable_2<TrapHandlerTestTestTrapHandlerRecoveryTest, TrapHandlerStyle, i32>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableWasmUseCounterTestMemory64AndRefTypesTest =
    TestMetaFactoryVtable_2<WasmUseCounterTestMemory64AndRefTypesTest, CompileType, u32>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableWasmUseCounterTestMemory64Test =
    TestMetaFactoryVtable_2<WasmUseCounterTestMemory64Test, CompileType, u32>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableWasmUseCounterTestMemory64TwiceTest =
    TestMetaFactoryVtable_2<WasmUseCounterTestMemory64TwiceTest, CompileType, u32>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableWasmUseCounterTestRefTestTest =
    TestMetaFactoryVtable_2<WasmUseCounterTestRefTestTest, CompileType, u32>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableWasmUseCounterTestSimpleModuleTest =
    TestMetaFactoryVtable_2<WasmUseCounterTestSimpleModuleTest, CompileType, u32>;

#[cfg(feature = "unittests")]
pub type TestMetaFactoryVtableWasmUseCounterTestStructNewTest =
    TestMetaFactoryVtable_2<WasmUseCounterTestStructNewTest, CompileType, u32>;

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
    pub vptr: *const rt::Table,
}

impl ParameterizedTestSuiteInfoBase {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const PARAMETERIZED_TEST_SUITE_INFO_BASE_VTABLE.0.0.slots as *const rt::Table }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedTestSuiteInfoBaseVtable {
    pub destroy: unsafe fn(*mut ParameterizedTestSuiteInfoBase),
    pub delete: unsafe fn(*mut ParameterizedTestSuiteInfoBase),
    pub get_test_suite_name: unsafe fn(*const ParameterizedTestSuiteInfoBase) -> *const basic_string<i8>,
    pub get_test_suite_type_id: unsafe fn(*const ParameterizedTestSuiteInfoBase) -> *const rt::c_void,
    pub register_tests: unsafe fn(*mut ParameterizedTestSuiteInfoBase),
}

pub static PARAMETERIZED_TEST_SUITE_INFO_BASE_VTABLE: rt::Const<(rt::VTable<ParameterizedTestSuiteInfoBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ParameterizedTestSuiteInfoBaseVtable {
            destroy: ParameterizedTestSuiteInfoBase::destroy,
            delete: |p0| unsafe {
                ParameterizedTestSuiteInfoBase::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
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
pub struct ParameterizedTestSuiteInfoVtable<TestSuite, T> {
    pub base: ParameterizedTestSuiteInfoBase,
    pub test_suite_name: basic_string<i8>,
    pub code_location: CodeLocation,
    pub tests: vector<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>,
        allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>>,
    >,
    pub instantiations: vector<
        ParameterizedTestSuiteInfoInstantiationInfo<TestSuite, T>,
        allocator<ParameterizedTestSuiteInfoInstantiationInfo<TestSuite, T>>,
    >,
    pub _of: std::marker::PhantomData<TestSuite>,
}

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoSlotConstraintTest =
    ParameterizedTestSuiteInfoVtable<SlotConstraintTest, tuple_2<ParameterType, i32>>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoMachineLoadOperatorTest = ParameterizedTestSuiteInfoVtable<
    MachineOperatorTestWithParamVtable<MachineType>,
    tuple_2<MachineRepresentation, MachineType>,
>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoLoopUnrollingAnalyzerSmallLoopTest =
    ParameterizedTestSuiteInfoVtable<LoopUnrollingAnalyzerTestWithParamVtable<BoundedLoop>, BoundedLoop>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoLoopUnrollingAnalyzerPartialUnrollTest =
    ParameterizedTestSuiteInfoVtable<LoopUnrollingAnalyzerTestWithParamVtable<BoundedPartialLoop>, BoundedPartialLoop>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoMachineType =
    ParameterizedTestSuiteInfoVtable<TurboshaftInstructionSelectorTestWithParamVtable<MachineType>, MachineType>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoTurboshaftInstructionSelectorChangeUint32ToUint64Test =
    ParameterizedTestSuiteInfoVtable<
        TurboshaftInstructionSelectorTestWithParamVtable<BinaryOperation>,
        BinaryOperation,
    >;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoTurboshaftInstructionSelectorChangeInt32ToInt64Test =
    ParameterizedTestSuiteInfoVtable<
        TurboshaftInstructionSelectorTestWithParamVtable<LoadWithToInt64Extension>,
        LoadWithToInt64Extension,
    >;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoTurboshaftInstructionSelectorElidedChangeUint32ToUint64Test =
    ParameterizedTestSuiteInfoVtable<TurboshaftInstructionSelectorTestWithParamVtable<MachInst>, MachInst>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoTurboshaftInstructionSelectorMemoryAccessTest =
    ParameterizedTestSuiteInfoVtable<TurboshaftInstructionSelectorTestWithParamVtable<MemoryAccess>, MemoryAccess>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoTurboshaftInstructionSelectorAddSub128Test =
    ParameterizedTestSuiteInfoVtable<TurboshaftInstructionSelectorTestWithParamVtable<AddOrSub128>, AddOrSub128>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoTurboshaftInstructionSelectorSIMDArchShuffleTest =
    ParameterizedTestSuiteInfoVtable<TurboshaftInstructionSelectorTestWithParamVtable<ArchShuffle>, ArchShuffle>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoTurboshaftInstructionSelectorBranchIfOverflowTest = ParameterizedTestSuiteInfoVtable<
    TurboshaftInstructionSelectorTestWithParamVtable<OverflowBinopOp>,
    OverflowBinopOp,
>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoTurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest =
    ParameterizedTestSuiteInfoVtable<
        TurboshaftInstructionSelectorTestWithParamVtable<ShuffleWithZeroInput>,
        ShuffleWithZeroInput,
    >;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoTurboshaftInstructionSelectorSIMDSwizzleConstantTest =
    ParameterizedTestSuiteInfoVtable<
        TurboshaftInstructionSelectorTestWithParamVtable<SwizzleConstants>,
        SwizzleConstants,
    >;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoSourcePositionTest =
    ParameterizedTestSuiteInfoVtable<SourcePositionTest, tuple_2<i32, TestCaseData>>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoParameterizedMemoryProtectionTestWithSignalHandling =
    ParameterizedTestSuiteInfoVtable<ParameterizedMemoryProtectionTestWithSignalHandling, tuple_2<bool, bool>>;

/// LocalTestInfo structure keeps information about a single test registered
/// with TEST_P macro.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedTestSuiteInfoTestInfo<TestSuite, T> {
    pub test_base_name: basic_string<i8>,
    pub test_meta_factory: unique_ptr<TestMetaFactoryBase<T>, default_delete<TestMetaFactoryBase<T>>>,
    pub code_location: CodeLocation,
    pub _of: std::marker::PhantomData<(TestSuite, T)>,
}

impl<TestSuite: Copy, T: Copy> ParameterizedTestSuiteInfoTestInfo<TestSuite, T> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        a_test_base_name: *const i8,
        a_test_meta_factory: *mut TestMetaFactoryBase<T>,
        a_code_location: *mut CodeLocation,
    ) {
        <basic_string<i8>>::construct_with_s(
            &raw mut (*this).test_base_name,
            a_test_base_name,
            rt::zeroed!(allocator<i8>),
        );
        (*this).test_meta_factory =
            unique_ptr::<TestMetaFactoryBase<T>, default_delete<TestMetaFactoryBase<T>>>::with_p(a_test_meta_factory);
        CodeLocation::construct_move(&raw mut (*this).code_location, a_code_location);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy<U: Copy>(this: *mut Self) {
        CodeLocation::destroy(&raw mut (*this).code_location);
        unique_ptr::<TestMetaFactoryBase<T>, default_delete<TestMetaFactoryBase<T>>>::destroy::<U, (), ()>(
            &raw mut (*this).test_meta_factory,
        );
        <basic_string<i8>>::destroy(&raw mut (*this).test_base_name);
    }
}

/// Records data received from INSTANTIATE_TEST_SUITE_P macros:
///  <Instantiation name, Sequence generator creation function,
///     Name generator function, Source file, Source line>
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedTestSuiteInfoInstantiationInfo<TestSuite, T> {
    pub name: basic_string<i8>,
    pub generator: Option<unsafe fn(*mut ParamGenerator<T>)>,
    pub name_func: Option<unsafe fn(*mut basic_string<i8>, *const TestParamInfo<T>)>,
    pub file: *const i8,
    pub line: i32,
    pub _of: std::marker::PhantomData<TestSuite>,
}

impl<TestSuite: Copy, T: Copy> ParameterizedTestSuiteInfoInstantiationInfo<TestSuite, T> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        name_in: *mut basic_string<i8>,
        generator_in: Option<unsafe fn(*mut ParamGenerator<T>)>,
        name_func_in: Option<unsafe fn(*mut basic_string<i8>, *const TestParamInfo<T>)>,
        file_in: *const i8,
        line_in: i32,
    ) {
        <basic_string<i8>>::construct_move(&raw mut (*this).name, name_in);
        (*this).generator = generator_in;
        (*this).name_func = name_func_in;
        (*this).file = file_in;
        (*this).line = line_in;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).name, &raw mut (*p1).name);
        (*this).generator = (*p1).generator;
        (*this).name_func = (*p1).name_func;
        (*this).file = (*p1).file;
        (*this).line = (*p1).line;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).name); }
}

impl<TestSuite: Copy, T: Copy> ParameterizedTestSuiteInfoVtable<TestSuite, T> {
    /// TEST_P macro uses add_test_pattern() to record information
    /// about a single test in a LocalTestInfo structure.
    /// test_suite_name is the base name of the test suite (without invocation
    /// prefix). test_base_name is the name of an individual test without
    /// parameter index. For the test SequenceA/FooTest.DoBar/1 FooTest is
    /// test suite base name and DoBar is test base name.
    #[inline]
    pub unsafe fn add_test_pattern(
        this: *mut Self,
        p1: *const i8,
        test_base_name: *const i8,
        meta_factory: *mut TestMetaFactoryBase<T>,
        code_location: *mut CodeLocation,
    ) where
        __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>>: rt::Destroy,
        unique_ptr<
            ParameterizedTestSuiteInfoTestInfo<TestSuite, T>,
            default_delete<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>,
        >: rt::Destroy,
        SharedPtrPointerVtable<
            *mut ParameterizedTestSuiteInfoTestInfo<TestSuite, T>,
            shared_ptr_shared_ptr_default_delete<
                ParameterizedTestSuiteInfoTestInfo<TestSuite, T>,
                ParameterizedTestSuiteInfoTestInfo<TestSuite, T>,
            >,
            allocator<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>,
        >: memory::New<
                *mut ParameterizedTestSuiteInfoTestInfo<TestSuite, T>,
                shared_ptr_shared_ptr_default_delete<
                    ParameterizedTestSuiteInfoTestInfo<TestSuite, T>,
                    ParameterizedTestSuiteInfoTestInfo<TestSuite, T>,
                >,
                ParameterizedTestSuiteInfoTestInfo<TestSuite, T>,
            >,
    {
        {
            rt::temp!(t, CodeLocation);
            let p = rt::operator_new(size_of::<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>())
                as *mut ParameterizedTestSuiteInfoTestInfo<TestSuite, T>;
            CodeLocation::construct_move(t.p(), code_location);
            ParameterizedTestSuiteInfoTestInfo::<TestSuite, T>::construct(p, test_base_name, meta_factory, t.live());
            vector::<
                shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>,
                allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>>,
            >::emplace_back_17::<
                ParameterizedTestSuiteInfoTestInfo<TestSuite, T>,
                ParameterizedTestSuiteInfoTestInfo<TestSuite, T>,
                unique_ptr<
                    ParameterizedTestSuiteInfoTestInfo<TestSuite, T>,
                    default_delete<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>,
                >,
                shared_ptr_shared_ptr_default_delete<
                    ParameterizedTestSuiteInfoTestInfo<TestSuite, T>,
                    ParameterizedTestSuiteInfoTestInfo<TestSuite, T>,
                >,
            >(&raw mut (*this).tests, &mut { p });
        }
    }

    /// INSTANTIATE_TEST_SUITE_P macro uses AddGenerator() to record information
    /// about a generator.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn add_test_suite_instantiation(
        this: *mut Self,
        instantiation_name: *mut basic_string<i8>,
        mut func: Option<unsafe fn(*mut ParamGenerator<T>)>,
        mut name_func: Option<unsafe fn(*mut basic_string<i8>, *const TestParamInfo<T>)>,
        mut file: *const i8,
        mut line: i32,
    ) -> i32
    where
        __split_buffer<ParameterizedTestSuiteInfoInstantiationInfo<TestSuite, T>>: rt::Destroy,
    {
        vector::<
            ParameterizedTestSuiteInfoInstantiationInfo<TestSuite, T>,
            allocator<ParameterizedTestSuiteInfoInstantiationInfo<TestSuite, T>>,
        >::emplace_back_ref_2::<
            *mut basic_string<i8>,
            *mut Option<unsafe fn(*mut ParamGenerator<T>)>,
            *mut Option<unsafe fn(*mut basic_string<i8>, *const TestParamInfo<T>)>,
            *mut *const i8,
            *mut i32,
            basic_string<i8>,
            *mut Option<unsafe fn(*mut ParamGenerator<T>)>,
            Option<unsafe fn(*mut basic_string<i8>, *const TestParamInfo<T>)>,
            *mut *const i8,
            *mut i32,
        >(
            &raw mut (*this).instantiations,
            instantiation_name,
            &raw mut func,
            &raw mut name_func,
            &raw mut file,
            &raw mut line,
        );
        // Return value used only to run this method in namespace scope.
        0
    }

    #[inline]
    pub unsafe fn is_valid_param_name(name: *const basic_string<i8>) -> bool {
        // Check for empty string
        if <basic_string<i8>>::empty(name) {
            return false;
        }
        // Check for invalid characters
        for index in 0..<basic_string<i8>>::size(name) {
            if !is_al_num(*<basic_string<i8>>::index(name, index))
                && *<basic_string<i8>>::index(name, index) as u8 != b'_'
            {
                return false;
            }
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedTestSuiteInfoVtable_2<TestSuite, T> {
    pub destroy: unsafe fn(*mut ParameterizedTestSuiteInfoVtable<TestSuite, T>),
    pub delete: unsafe fn(*mut ParameterizedTestSuiteInfoVtable<TestSuite, T>),
    pub get_test_suite_name:
        unsafe fn(*const ParameterizedTestSuiteInfoVtable<TestSuite, T>) -> *const basic_string<i8>,
    pub get_test_suite_type_id: unsafe fn(*const ParameterizedTestSuiteInfoVtable<TestSuite, T>) -> *const rt::c_void,
    pub register_tests: unsafe fn(*mut ParameterizedTestSuiteInfoVtable<TestSuite, T>),
    pub _of: std::marker::PhantomData<TestSuite>,
}

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoVtableSlotConstraintTest =
    ParameterizedTestSuiteInfoVtable_2<SlotConstraintTest, tuple_2<ParameterType, i32>>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoVtableMachineLoadOperatorTest = ParameterizedTestSuiteInfoVtable_2<
    MachineOperatorTestWithParamVtable<MachineType>,
    tuple_2<MachineRepresentation, MachineType>,
>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoVtableLoopUnrollingAnalyzerSmallLoopTest =
    ParameterizedTestSuiteInfoVtable_2<LoopUnrollingAnalyzerTestWithParamVtable<BoundedLoop>, BoundedLoop>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoVtableLoopUnrollingAnalyzerPartialUnrollTest = ParameterizedTestSuiteInfoVtable_2<
    LoopUnrollingAnalyzerTestWithParamVtable<BoundedPartialLoop>,
    BoundedPartialLoop,
>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoVtableMachineType =
    ParameterizedTestSuiteInfoVtable_2<TurboshaftInstructionSelectorTestWithParamVtable<MachineType>, MachineType>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoVtableTurboshaftInstructionSelectorChangeUint32ToUint64Test =
    ParameterizedTestSuiteInfoVtable_2<
        TurboshaftInstructionSelectorTestWithParamVtable<BinaryOperation>,
        BinaryOperation,
    >;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoVtableTurboshaftInstructionSelectorChangeInt32ToInt64Test =
    ParameterizedTestSuiteInfoVtable_2<
        TurboshaftInstructionSelectorTestWithParamVtable<LoadWithToInt64Extension>,
        LoadWithToInt64Extension,
    >;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoVtableTurboshaftInstructionSelectorElidedChangeUint32ToUint64Test =
    ParameterizedTestSuiteInfoVtable_2<TurboshaftInstructionSelectorTestWithParamVtable<MachInst>, MachInst>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoVtableTurboshaftInstructionSelectorMemoryAccessTest =
    ParameterizedTestSuiteInfoVtable_2<TurboshaftInstructionSelectorTestWithParamVtable<MemoryAccess>, MemoryAccess>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoVtableTurboshaftInstructionSelectorAddSub128Test =
    ParameterizedTestSuiteInfoVtable_2<TurboshaftInstructionSelectorTestWithParamVtable<AddOrSub128>, AddOrSub128>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoVtableTurboshaftInstructionSelectorSIMDArchShuffleTest =
    ParameterizedTestSuiteInfoVtable_2<TurboshaftInstructionSelectorTestWithParamVtable<ArchShuffle>, ArchShuffle>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoVtableTurboshaftInstructionSelectorBranchIfOverflowTest =
    ParameterizedTestSuiteInfoVtable_2<
        TurboshaftInstructionSelectorTestWithParamVtable<OverflowBinopOp>,
        OverflowBinopOp,
    >;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoVtableTurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest =
    ParameterizedTestSuiteInfoVtable_2<
        TurboshaftInstructionSelectorTestWithParamVtable<ShuffleWithZeroInput>,
        ShuffleWithZeroInput,
    >;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoVtableTurboshaftInstructionSelectorSIMDSwizzleConstantTest =
    ParameterizedTestSuiteInfoVtable_2<
        TurboshaftInstructionSelectorTestWithParamVtable<SwizzleConstants>,
        SwizzleConstants,
    >;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoVtableSourcePositionTest =
    ParameterizedTestSuiteInfoVtable_2<SourcePositionTest, tuple_2<i32, TestCaseData>>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoVtableParameterizedMemoryProtectionTestWithSignalHandling =
    ParameterizedTestSuiteInfoVtable_2<ParameterizedMemoryProtectionTestWithSignalHandling, tuple_2<bool, bool>>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoTestInfoSlotConstraintTest =
    ParameterizedTestSuiteInfoTestInfo<SlotConstraintTest, tuple_2<ParameterType, i32>>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoTestInfoMachineLoadOperatorTest = ParameterizedTestSuiteInfoTestInfo<
    MachineOperatorTestWithParamVtable<MachineType>,
    tuple_2<MachineRepresentation, MachineType>,
>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoTestInfoLoopUnrollingAnalyzerSmallLoopTest =
    ParameterizedTestSuiteInfoTestInfo<LoopUnrollingAnalyzerTestWithParamVtable<BoundedLoop>, BoundedLoop>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoTestInfoLoopUnrollingAnalyzerPartialUnrollTest = ParameterizedTestSuiteInfoTestInfo<
    LoopUnrollingAnalyzerTestWithParamVtable<BoundedPartialLoop>,
    BoundedPartialLoop,
>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoTestInfoMachineType =
    ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorTestWithParamVtable<MachineType>, MachineType>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorChangeUint32ToUint64Test =
    ParameterizedTestSuiteInfoTestInfo<
        TurboshaftInstructionSelectorTestWithParamVtable<BinaryOperation>,
        BinaryOperation,
    >;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorChangeInt32ToInt64Test =
    ParameterizedTestSuiteInfoTestInfo<
        TurboshaftInstructionSelectorTestWithParamVtable<LoadWithToInt64Extension>,
        LoadWithToInt64Extension,
    >;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorElidedChangeUint32ToUint64Test =
    ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorTestWithParamVtable<MachInst>, MachInst>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorMemoryAccessTest =
    ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorTestWithParamVtable<MemoryAccess>, MemoryAccess>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorAddSub128Test =
    ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorTestWithParamVtable<AddOrSub128>, AddOrSub128>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorSIMDArchShuffleTest =
    ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorTestWithParamVtable<ArchShuffle>, ArchShuffle>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorBranchIfOverflowTest =
    ParameterizedTestSuiteInfoTestInfo<
        TurboshaftInstructionSelectorTestWithParamVtable<OverflowBinopOp>,
        OverflowBinopOp,
    >;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest =
    ParameterizedTestSuiteInfoTestInfo<
        TurboshaftInstructionSelectorTestWithParamVtable<ShuffleWithZeroInput>,
        ShuffleWithZeroInput,
    >;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorSIMDSwizzleConstantTest =
    ParameterizedTestSuiteInfoTestInfo<
        TurboshaftInstructionSelectorTestWithParamVtable<SwizzleConstants>,
        SwizzleConstants,
    >;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoTestInfoSourcePositionTest =
    ParameterizedTestSuiteInfoTestInfo<SourcePositionTest, tuple_2<i32, TestCaseData>>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoTestInfoParameterizedMemoryProtectionTestWithSignalHandling =
    ParameterizedTestSuiteInfoTestInfo<ParameterizedMemoryProtectionTestWithSignalHandling, tuple_2<bool, bool>>;

#[cfg(feature = "unittests")]
impl<TestSuite: Copy, T: Copy, U: Copy> Destroy<U, (), (), 0, 0, 0>
    for ParameterizedTestSuiteInfoTestInfo<TestSuite, T>
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ParameterizedTestSuiteInfoTestInfo::<TestSuite, T>::destroy::<U>(this) }
}

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoInstantiationInfoSlotConstraintTest =
    ParameterizedTestSuiteInfoInstantiationInfo<SlotConstraintTest, tuple_2<ParameterType, i32>>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoInstantiationInfoMachineLoadOperatorTest =
    ParameterizedTestSuiteInfoInstantiationInfo<
        MachineOperatorTestWithParamVtable<MachineType>,
        tuple_2<MachineRepresentation, MachineType>,
    >;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoInstantiationInfoLoopUnrollingAnalyzerSmallLoopTest =
    ParameterizedTestSuiteInfoInstantiationInfo<LoopUnrollingAnalyzerTestWithParamVtable<BoundedLoop>, BoundedLoop>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoInstantiationInfoLoopUnrollingAnalyzerPartialUnrollTest =
    ParameterizedTestSuiteInfoInstantiationInfo<
        LoopUnrollingAnalyzerTestWithParamVtable<BoundedPartialLoop>,
        BoundedPartialLoop,
    >;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoInstantiationInfoMachineType = ParameterizedTestSuiteInfoInstantiationInfo<
    TurboshaftInstructionSelectorTestWithParamVtable<MachineType>,
    MachineType,
>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorChangeUint32ToUint64Test =
    ParameterizedTestSuiteInfoInstantiationInfo<
        TurboshaftInstructionSelectorTestWithParamVtable<BinaryOperation>,
        BinaryOperation,
    >;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorChangeInt32ToInt64Test =
    ParameterizedTestSuiteInfoInstantiationInfo<
        TurboshaftInstructionSelectorTestWithParamVtable<LoadWithToInt64Extension>,
        LoadWithToInt64Extension,
    >;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorElidedChangeUint32ToUint64Test =
    ParameterizedTestSuiteInfoInstantiationInfo<TurboshaftInstructionSelectorTestWithParamVtable<MachInst>, MachInst>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorMemoryAccessTest =
    ParameterizedTestSuiteInfoInstantiationInfo<
        TurboshaftInstructionSelectorTestWithParamVtable<MemoryAccess>,
        MemoryAccess,
    >;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorAddSub128Test =
    ParameterizedTestSuiteInfoInstantiationInfo<
        TurboshaftInstructionSelectorTestWithParamVtable<AddOrSub128>,
        AddOrSub128,
    >;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorSIMDArchShuffleTest =
    ParameterizedTestSuiteInfoInstantiationInfo<
        TurboshaftInstructionSelectorTestWithParamVtable<ArchShuffle>,
        ArchShuffle,
    >;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorBranchIfOverflowTest =
    ParameterizedTestSuiteInfoInstantiationInfo<
        TurboshaftInstructionSelectorTestWithParamVtable<OverflowBinopOp>,
        OverflowBinopOp,
    >;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest =
    ParameterizedTestSuiteInfoInstantiationInfo<
        TurboshaftInstructionSelectorTestWithParamVtable<ShuffleWithZeroInput>,
        ShuffleWithZeroInput,
    >;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorSIMDSwizzleConstantTest =
    ParameterizedTestSuiteInfoInstantiationInfo<
        TurboshaftInstructionSelectorTestWithParamVtable<SwizzleConstants>,
        SwizzleConstants,
    >;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoInstantiationInfoSourcePositionTest =
    ParameterizedTestSuiteInfoInstantiationInfo<SourcePositionTest, tuple_2<i32, TestCaseData>>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoInstantiationInfoParameterizedMemoryProtectionTestWithSignalHandling =
    ParameterizedTestSuiteInfoInstantiationInfo<
        ParameterizedMemoryProtectionTestWithSignalHandling,
        tuple_2<bool, bool>,
    >;

impl<TestSuite: Copy, T: Copy>
    ConstructCopy<
        *mut ParameterizedTestSuiteInfoInstantiationInfo<TestSuite, T>,
        0,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        0,
    > for ParameterizedTestSuiteInfoInstantiationInfo<TestSuite, T>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        ParameterizedTestSuiteInfoInstantiationInfo::<TestSuite, T>::construct_move(this, p1)
    }
}

impl<TestSuite: Copy, T: Copy> Destroy<(), (), (), 0, 0, 0>
    for ParameterizedTestSuiteInfoInstantiationInfo<TestSuite, T>
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ParameterizedTestSuiteInfoInstantiationInfo::<TestSuite, T>::destroy(this) }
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
    pub test_suite_infos: VectorParameterizedTestSuiteInfoBase,
    pub suite_name_to_info_index: UnorderedMapUsizeString,
}

impl ParameterizedTestSuiteRegistry {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            test_suite_infos: VectorParameterizedTestSuiteInfoBase::new(),
            suite_name_to_info_index: UnorderedMapUsizeString::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        for test_suite_info in rt::each(
            VectorParameterizedTestSuiteInfoBase::begin(&raw mut (*this).test_suite_infos).__i,
            VectorParameterizedTestSuiteInfoBase::end(&raw mut (*this).test_suite_infos).__i,
        ) {
            if !(*test_suite_info).is_null() {
                ((**(*test_suite_info as *const *const ParameterizedTestSuiteInfoBaseVtable)).delete)(*test_suite_info);
            }
        }
        UnorderedMapUsizeString::destroy_6(&raw mut (*this).suite_name_to_info_index);
        VectorParameterizedTestSuiteInfoBase::destroy(&raw mut (*this).test_suite_infos);
    }

    #[inline]
    pub unsafe fn register_tests(this: *mut Self) {
        for test_suite_info in rt::each(
            VectorParameterizedTestSuiteInfoBase::begin(&raw mut (*this).test_suite_infos).__i,
            VectorParameterizedTestSuiteInfoBase::end(&raw mut (*this).test_suite_infos).__i,
        ) {
            ((**(*test_suite_info as *const *const ParameterizedTestSuiteInfoBaseVtable)).register_tests)(
                *test_suite_info,
            );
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
    pub unsafe fn construct(this: *mut Self) { MapTypeParameterizedTestSuiteInfo::construct(&raw mut (*this).suites); }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MapTypeParameterizedTestSuiteInfo::destroy_3(&raw mut (*this).suites); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeParameterizedTestSuiteInfo {
    pub code_location: CodeLocation,
    pub instantiated: bool,
}

impl TypeParameterizedTestSuiteInfo {
    #[inline]
    pub unsafe fn construct(this: *mut Self, c: *mut CodeLocation) {
        CodeLocation::construct_move(&raw mut (*this).code_location, c);
        (*this).instantiated = false;
    }
}

impl rt::Destroy for TypeParameterizedTestSuiteInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeParameterizedTestSuiteInfo) { TypeParameterizedTestSuiteInfo::destroy(this) }
}

impl TypeParameterizedTestSuiteInfo {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        CodeLocation::construct_copy(&raw mut (*this).code_location, &raw const (*p1).code_location);
        (*this).instantiated = (*p1).instantiated;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        CodeLocation::construct_move(&raw mut (*this).code_location, &raw mut (*p1).code_location);
        (*this).instantiated = (*p1).instantiated;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeLocation::destroy(&raw mut (*this).code_location); }
}

impl ConstructCopy<*const TypeParameterizedTestSuiteInfo, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for TypeParameterizedTestSuiteInfo
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        TypeParameterizedTestSuiteInfo::construct_copy(this, p1)
    }
}

impl ConstructCopy<*mut TypeParameterizedTestSuiteInfo, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for TypeParameterizedTestSuiteInfo
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        TypeParameterizedTestSuiteInfo::construct_move(this, p1)
    }
}

impl Destroy<(), (), (), 0, 0, 0> for TypeParameterizedTestSuiteInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { TypeParameterizedTestSuiteInfo::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueArray<Ts0> {
    pub v: FlatTuple_3<Ts0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueArray_5<Ts0, Ts5> {
    pub v: FlatTuple_2<Ts0, Ts5>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueArray_2<Ts0> {
    pub v: FlatTuple_4<Ts0>,
}

pub type ValueArraySharedFlagTag = ValueArray<StrongAlias<SharedFlagTag, bool>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueArray_3<Ts0> {
    pub v: FlatTuple_5<Ts0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueArray_4<Ts0, Ts5> {
    pub v: FlatTuple<Ts0, Ts5>,
}

impl<Ts0: Copy> ValueArray<Ts0> {
    #[inline]
    pub unsafe fn new(v: Ts0, v_2: Ts0) -> Self {
        Self { v: FlatTuple_3::<Ts0>::new(FlatTupleConstructTag { _empty: 0 }, v, v_2) }
    }

    #[inline]
    pub unsafe fn make_vector_2<T: Copy>(ret: *mut T, this: *const Self, p1: IntegerSequence0<usize>)
    where
        T: crate::lib::vector::Construct<Ts0>,
    {
        <T as crate::lib::vector::Construct<Ts0>>::construct(
            ret,
            initializer_list::<Ts0> {
                __begin: &[
                    *FlatTupleBase_2::<Ts0>::get(&raw const (*this).v.base),
                    *FlatTupleBase_2::<Ts0>::get_1(&raw const (*this).v.base),
                ] as *const [Ts0; 2] as *const Ts0,
                __size: 2,
            },
        );
    }

    #[inline]
    pub unsafe fn make_vector(ret: *mut vector<Ts0, allocator<Ts0>>, this: *const Self, p1: IntegerSequence0<usize>)
    where
        VectorConstructTransaction<Ts0, allocator<Ts0>, vector<Ts0, allocator<Ts0>>>: rt::Destroy,
    {
        vector::<Ts0, allocator<Ts0>>::construct_from_initializer_list_initializer_list_2(
            ret,
            initializer_list::<Ts0> {
                __begin: &[
                    *FlatTupleBase_2::<Ts0>::get(&raw const (*this).v.base),
                    *FlatTupleBase_2::<Ts0>::get_1(&raw const (*this).v.base),
                ] as *const [Ts0; 2] as *const Ts0,
                __size: 2,
            },
        );
    }
}

impl<Ts0: Copy, Ts5: Copy> ValueArray_5<Ts0, Ts5> {
    #[inline]
    pub unsafe fn new(v: Ts0, v_2: Ts0, v_3: Ts0, v_4: Ts0, v_5: Ts0, v_6: Ts5, v_7: Ts5, v_8: Ts5, v_9: Ts5) -> Self {
        Self {
            v: FlatTuple_2::<Ts0, Ts5>::new(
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
            ),
        }
    }
}

impl<Ts0: Copy> ValueArray_2<Ts0> {
    #[inline]
    pub unsafe fn new(v: Ts0, v_2: Ts0, v_3: Ts0) -> Self {
        Self { v: FlatTuple_4::<Ts0>::new(FlatTupleConstructTag { _empty: 0 }, v, v_2, v_3) }
    }

    #[inline]
    pub unsafe fn make_vector(ret: *mut vector<Ts0, allocator<Ts0>>, this: *const Self, p1: integer_sequence_2<usize>)
    where
        VectorConstructTransaction<Ts0, allocator<Ts0>, vector<Ts0, allocator<Ts0>>>: rt::Destroy,
    {
        vector::<Ts0, allocator<Ts0>>::construct_from_initializer_list(
            ret,
            initializer_list::<Ts0> {
                __begin: &[
                    *FlatTupleBase1::<Ts0>::get(&raw const (*this).v.base),
                    *FlatTupleBase1::<Ts0>::get_1(&raw const (*this).v.base),
                    *FlatTupleBase1::<Ts0>::get_2(&raw const (*this).v.base),
                ] as *const [Ts0; 3] as *const Ts0,
                __size: 3,
            },
        );
    }
}

impl<Ts0: Copy, Ts5: Copy> ValueArray_4<Ts0, Ts5> {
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
            v: FlatTuple::<Ts0, Ts5>::new(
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
}

impl<Ts0: Copy> ValueArray_3<Ts0> {
    #[inline]
    pub unsafe fn make_vector(ret: *mut vector<Ts0, allocator<Ts0>>, this: *const Self, p1: IntegerSequence0_2<usize>)
    where
        VectorConstructTransaction<Ts0, allocator<Ts0>, vector<Ts0, allocator<Ts0>>>: rt::Destroy,
    {
        vector::<Ts0, allocator<Ts0>>::construct_from_initializer_list(
            ret,
            initializer_list::<Ts0> {
                __begin: &[
                    *FlatTupleBase0::<Ts0>::get(&raw const (*this).v.base),
                    *FlatTupleBase0::<Ts0>::get_1(&raw const (*this).v.base),
                    *FlatTupleBase0::<Ts0>::get_2(&raw const (*this).v.base),
                    *FlatTupleBase0::<Ts0>::get_3(&raw const (*this).v.base),
                ] as *const [Ts0; 4] as *const Ts0,
                __size: 4,
            },
        );
    }
}

pub trait New_2<Ts0>: Sized {
    unsafe fn new(v: Ts0, v_2: Ts0, v_3: Ts0, v_4: Ts0) -> Self;
}

#[cfg(feature = "unittests")]
impl New_2<FlagAndName> for ValueArray_3<FlagAndName> {
    #[inline(always)]
    unsafe fn new(v: FlagAndName, v_2: FlagAndName, v_3: FlagAndName, v_4: FlagAndName) -> Self {
        ValueArray_3::<FlagAndName>::new(v, v_2, v_3, v_4)
    }
}

#[cfg(feature = "unittests")]
impl New_2<MicrotaskQueueTestConfig> for ValueArray_3<MicrotaskQueueTestConfig> {
    #[inline(always)]
    unsafe fn new(
        v: MicrotaskQueueTestConfig,
        v_2: MicrotaskQueueTestConfig,
        v_3: MicrotaskQueueTestConfig,
        v_4: MicrotaskQueueTestConfig,
    ) -> Self {
        ValueArray_3::<MicrotaskQueueTestConfig>::new(v, v_2, v_3, v_4)
    }
}

pub trait ToSharedFlagParamGenerator: Sized {
    unsafe fn to_shared_flag_param_generator(ret: *mut ParamGeneratorSharedFlag, this: *const Self);
}

pub trait ToValueTypeParamGenerator: Sized {
    unsafe fn to_value_type_param_generator(ret: *mut ParamGenerator<ValueType>, this: *const Self);
}

#[cfg(feature = "unittests")]
impl ToSharedFlagParamGenerator for ValueArray<bool> {
    #[inline(always)]
    unsafe fn to_shared_flag_param_generator(ret: *mut ParamGeneratorSharedFlag, this: *const Self) {
        ValueArray::<bool>::to_shared_flag_param_generator(ret, this)
    }
}

#[cfg(feature = "unittests")]
impl ToSharedFlagParamGenerator for ValueArraySharedFlagTag {
    #[inline(always)]
    unsafe fn to_shared_flag_param_generator(ret: *mut ParamGeneratorSharedFlag, this: *const Self) {
        ValueArraySharedFlagTag::to_shared_flag_param_generator(ret, this)
    }
}

#[cfg(feature = "unittests")]
impl ToValueTypeParamGenerator for ValueArrayIndependentValueType {
    #[inline(always)]
    unsafe fn to_value_type_param_generator(ret: *mut ParamGenerator<ValueType>, this: *const Self) {
        ValueArrayIndependentValueType::to_value_type_param_generator(ret, this)
    }
}

#[cfg(feature = "unittests")]
impl ToValueTypeParamGenerator for ValueArray_4<IndependentValueType, IndependentHeapType> {
    #[inline(always)]
    unsafe fn to_value_type_param_generator(ret: *mut ParamGenerator<ValueType>, this: *const Self) {
        ValueArray_4::<IndependentValueType, IndependentHeapType>::to_value_type_param_generator(ret, this)
    }
}

#[cfg(feature = "unittests")]
impl ToValueTypeParamGenerator for ValueArray_5<IndependentValueType, IndependentHeapType> {
    #[inline(always)]
    unsafe fn to_value_type_param_generator(ret: *mut ParamGenerator<ValueType>, this: *const Self) {
        ValueArray_5::<IndependentValueType, IndependentHeapType>::to_value_type_param_generator(ret, this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CartesianProductGenerator<T0, T1> {
    pub base: ParamGeneratorInterface<tuple_2<T0, T1>>,
    pub generators: tuple_2<ParamGenerator<T0>, ParamGenerator<T1>>,
    pub _of: std::marker::PhantomData<(T0, T1)>,
}

pub type CartesianProductGeneratorMachineRepresentation =
    CartesianProductGenerator<MachineRepresentation, tuple_2<MachineRepresentation, WriteBarrierKind>>;

pub type CartesianProductGeneratorSharedFlag = CartesianProductGenerator<ValueType, StrongAlias<SharedFlagTag, bool>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CartesianProductGeneratorIteratorImplVtable<T0, T1> {
    pub base_: ParamIteratorInterfaceVtable<tuple_2<T0, T1>>,
    pub base: *const ParamGeneratorInterface<tuple_2<T0, T1>>,
    pub begin: tuple_2<ParamIterator<T0>, ParamIterator<T1>>,
    pub end: tuple_2<ParamIterator<T0>, ParamIterator<T1>>,
    pub current: tuple_2<ParamIterator<T0>, ParamIterator<T1>>,
    pub current_value: shared_ptr<tuple_2<T0, T1>>,
    pub _of: std::marker::PhantomData<(T0, T1)>,
}

impl<T0: Copy, T1: Copy> CartesianProductGeneratorIteratorImplVtable<T0, T1> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn advance_if_end<T: Copy, U: Copy, const THIS_I: usize, const N: bool, V: Copy>(this: *mut Self)
    where
        U: Equals<T> + Clone_<T>,
        *mut tuple_2<ParamIterator<T0>, ParamIterator<T1>>:
            Get_2<*mut ParamIterator<T>, THIS_I, ParamIterator<T0>, ParamIterator<T1>>,
        ValuesInIteratorRangeGeneratorIterator<T0, V>: Equals<T0> + Clone_<T0> + Advance,
    {
        if ParamIterator::<T>::ne::<U>(
            <*mut tuple_2<ParamIterator<T0>, ParamIterator<T1>> as Get_2<
                *mut ParamIterator<T>,
                THIS_I,
                ParamIterator<T0>,
                ParamIterator<T1>,
            >>::get(&raw mut (*this).current),
            <*mut tuple_2<ParamIterator<T0>, ParamIterator<T1>> as Get_2<
                *mut ParamIterator<T>,
                THIS_I,
                ParamIterator<T0>,
                ParamIterator<T1>,
            >>::get(&raw mut (*this).end),
        ) {
            return;
        }
        let last = N;
        if last {
            // We are done. Nothing else to propagate.
            return;
        }
        ParamIterator::<T>::assign::<U>(
            <*mut tuple_2<ParamIterator<T0>, ParamIterator<T1>> as Get_2<
                *mut ParamIterator<T>,
                THIS_I,
                ParamIterator<T0>,
                ParamIterator<T1>,
            >>::get(&raw mut (*this).current),
            <*mut tuple_2<ParamIterator<T0>, ParamIterator<T1>> as Get_2<
                *mut ParamIterator<T>,
                THIS_I,
                ParamIterator<T0>,
                ParamIterator<T1>,
            >>::get(&raw mut (*this).begin),
        );
        ParamIterator::<T0>::inc::<ValuesInIteratorRangeGeneratorIterator<T0, V>>(get_0_tuple_ref::<
            ParamIterator<T0>,
            ParamIterator<T1>,
        >(&raw mut (*this).current));
        Self::advance_if_end::<T0, ValuesInIteratorRangeGeneratorIterator<T0, V>, 0, true, V>(this);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn compute_current_value<T: Copy, U: Copy>(this: *mut Self)
    where
        __allocation_guard<allocator<SharedPtrEmplaceVtable<tuple_2<T0, T1>>>, SharedPtrEmplaceVtable<tuple_2<T0, T1>>>:
            rt::Destroy,
        ValuesInIteratorRangeGeneratorIterator<T0, T>: Equals<T0> + Current<T0>,
        U: Equals<T1> + Current<T1>,
        SharedPtrEmplaceVtable<tuple_2<T0, T1>>: Construct_6<tuple_2<T0, T1>, T0, T1, *const T0, *const T1>,
    {
        if !Self::at_end::<T, U>(this) {
            let p = ParamIterator::<T0>::deref::<ValuesInIteratorRangeGeneratorIterator<T0, T>>(get_0_tuple_ref::<
                ParamIterator<T0>,
                ParamIterator<T1>,
            >(
                &raw mut (*this).current,
            ));
            let p_2 = ParamIterator::<T1>::deref::<U>(get_1_tuple_ref::<ParamIterator<T0>, ParamIterator<T1>>(
                &raw mut (*this).current,
            ));
            <shared_ptr<tuple_2<T0, T1>>>::assign_move(
                &raw mut (*this).current_value,
                &mut rt::scoped(make_shared_0_2::<T0, T1, tuple_2<T0, T1>, *const T0, *const T1>(*p, *p_2)).0,
            );
        }
    }

    #[inline]
    pub unsafe fn at_end<T: Copy, U: Copy>(this: *const Self) -> bool
    where
        ValuesInIteratorRangeGeneratorIterator<T0, T>: Equals<T0>,
        U: Equals<T1>,
    {
        let mut at_end = false;
        at_end = at_end
            || ParamIterator::<T0>::eq::<ValuesInIteratorRangeGeneratorIterator<T0, T>>(
                get_t_0_tuple_2::<ParamIterator<T0>, ParamIterator<T1>>(&raw const (*this).current),
                get_t_0_tuple_2::<ParamIterator<T0>, ParamIterator<T1>>(&raw const (*this).end),
            );
        let dummy: [bool; 2] = [at_end, {
            at_end = at_end
                || ParamIterator::<T1>::eq::<U>(
                    get_t_1_tuple_2::<ParamIterator<T0>, ParamIterator<T1>>(&raw const (*this).current),
                    get_t_1_tuple_2::<ParamIterator<T0>, ParamIterator<T1>>(&raw const (*this).end),
                );
            at_end
        }];
        at_end
    }
}

#[cfg(feature = "unittests")]
impl CartesianProductGeneratorIteratorImplBool {
    #[inline]
    pub unsafe fn advance_if_end<
        T: Copy,
        U: Copy,
        const THIS_I: usize,
        const N: bool,
        V: Copy,
        const M: usize,
        W: Copy,
        const K: bool,
    >(
        this: *mut Self,
    ) where
        ValuesInIteratorRangeGeneratorIterator<T, U>: Equals<T> + Clone_<T>,
        *mut TupleBoolParamIteratorValueType: Get<*mut ParamIterator<T>, THIS_I, ParamIterator<ValueType>, ParamIterator<bool>, ParamIteratorSharedFlag>
            + Get<*mut ParamIterator<V>, M, ParamIterator<ValueType>, ParamIterator<bool>, ParamIteratorSharedFlag>,
        ValuesInIteratorRangeGeneratorIterator<V, W>: Equals<V> + Clone_<V> + Advance,
    {
        if ParamIterator::<T>::ne::<ValuesInIteratorRangeGeneratorIterator<T, U>>(
            <*mut TupleBoolParamIteratorValueType as Get<
                *mut ParamIterator<T>,
                THIS_I,
                ParamIterator<ValueType>,
                ParamIterator<bool>,
                ParamIteratorSharedFlag,
            >>::get(&raw mut (*this).current),
            <*mut TupleBoolParamIteratorValueType as Get<
                *mut ParamIterator<T>,
                THIS_I,
                ParamIterator<ValueType>,
                ParamIterator<bool>,
                ParamIteratorSharedFlag,
            >>::get(&raw mut (*this).end),
        ) {
            return;
        }
        let last = N;
        if last {
            // We are done. Nothing else to propagate.
            return;
        }
        ParamIterator::<T>::assign::<ValuesInIteratorRangeGeneratorIterator<T, U>>(
            <*mut TupleBoolParamIteratorValueType as Get<
                *mut ParamIterator<T>,
                THIS_I,
                ParamIterator<ValueType>,
                ParamIterator<bool>,
                ParamIteratorSharedFlag,
            >>::get(&raw mut (*this).current),
            <*mut TupleBoolParamIteratorValueType as Get<
                *mut ParamIterator<T>,
                THIS_I,
                ParamIterator<ValueType>,
                ParamIterator<bool>,
                ParamIteratorSharedFlag,
            >>::get(&raw mut (*this).begin),
        );
        ParamIterator::<V>::inc::<ValuesInIteratorRangeGeneratorIterator<V, W>>(
            <*mut TupleBoolParamIteratorValueType as Get<
                *mut ParamIterator<V>,
                M,
                ParamIterator<ValueType>,
                ParamIterator<bool>,
                ParamIteratorSharedFlag,
            >>::get(&raw mut (*this).current),
        );
        Self::advance_if_end::<V, W, M, K, ValueType, 0, __wrap_iter<*const ValueType>, true>(this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CartesianProductGeneratorIteratorImplVtable_2<T0, T1> {
    pub destroy: unsafe fn(*mut CartesianProductGeneratorIteratorImplVtable<T0, T1>),
    pub delete: unsafe fn(*mut CartesianProductGeneratorIteratorImplVtable<T0, T1>),
    pub base_generator: unsafe fn(
        *const CartesianProductGeneratorIteratorImplVtable<T0, T1>,
    ) -> *const ParamGeneratorInterface<tuple_2<T0, T1>>,
    pub advance: unsafe fn(*mut CartesianProductGeneratorIteratorImplVtable<T0, T1>),
    pub clone: unsafe fn(
        *const CartesianProductGeneratorIteratorImplVtable<T0, T1>,
    ) -> *mut ParamIteratorInterfaceVtable<tuple_2<T0, T1>>,
    pub current: unsafe fn(*const CartesianProductGeneratorIteratorImplVtable<T0, T1>) -> *const tuple_2<T0, T1>,
    pub equals: unsafe fn(
        *const CartesianProductGeneratorIteratorImplVtable<T0, T1>,
        *const ParamIteratorInterfaceVtable<tuple_2<T0, T1>>,
    ) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CartesianProductGenerator_2<T0, T1> {
    pub destroy: unsafe fn(*mut CartesianProductGenerator<T0, T1>),
    pub delete: unsafe fn(*mut CartesianProductGenerator<T0, T1>),
    pub begin:
        unsafe fn(*const CartesianProductGenerator<T0, T1>) -> *mut ParamIteratorInterfaceVtable<tuple_2<T0, T1>>,
    pub end: unsafe fn(*const CartesianProductGenerator<T0, T1>) -> *mut ParamIteratorInterfaceVtable<tuple_2<T0, T1>>,
    pub _of: std::marker::PhantomData<(T0, T1)>,
}

pub type CartesianProductGeneratorVtableMachineRepresentation =
    CartesianProductGenerator_2<MachineRepresentation, tuple_2<MachineRepresentation, WriteBarrierKind>>;

pub type CartesianProductGeneratorVtableValueType =
    CartesianProductGenerator_2<ValueType, StrongAlias<SharedFlagTag, bool>>;

#[cfg(feature = "unittests")]
impl Begin<tuple_2<bool, bool>> for CartesianProductGenerator<bool, bool> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceBool {
        CartesianProductGenerator::<bool, bool>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<tuple_2<i32, TestCaseData>> for CartesianProductGenerator<i32, TestCaseData> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceI32 {
        CartesianProductGenerator::<i32, TestCaseData>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<TupleMachineRepresentationTuple> for CartesianProductGeneratorMachineRepresentation {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<TupleMachineRepresentationTuple> {
        CartesianProductGeneratorMachineRepresentation::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<tuple_2<MachineRepresentation, MachineType>>
    for CartesianProductGenerator<MachineRepresentation, MachineType>
{
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceMachineRepresentationMachineType {
        CartesianProductGenerator::<MachineRepresentation, MachineType>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<tuple_2<MachineRepresentation, WriteBarrierKind>>
    for CartesianProductGenerator<MachineRepresentation, WriteBarrierKind>
{
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceMachineRepresentationWriteBarrierKind {
        CartesianProductGenerator::<MachineRepresentation, WriteBarrierKind>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<tuple_2<ParameterType, i32>> for CartesianProductGenerator<ParameterType, i32> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceParameterType {
        CartesianProductGenerator::<ParameterType, i32>::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<TupleBoolValueType> for CartesianProductGeneratorBool {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<TupleBoolValueType> {
        CartesianProductGeneratorBool::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl Begin<TupleSharedFlagStrongAliasValueType> for CartesianProductGeneratorSharedFlag {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterfaceVtable<TupleSharedFlagStrongAliasValueType> {
        CartesianProductGeneratorSharedFlag::begin(this)
    }
}

#[cfg(feature = "unittests")]
impl End<tuple_2<bool, bool>> for CartesianProductGenerator<bool, bool> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceBool {
        CartesianProductGenerator::<bool, bool>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<tuple_2<i32, TestCaseData>> for CartesianProductGenerator<i32, TestCaseData> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceI32 {
        CartesianProductGenerator::<i32, TestCaseData>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<TupleMachineRepresentationTuple> for CartesianProductGeneratorMachineRepresentation {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<TupleMachineRepresentationTuple> {
        CartesianProductGeneratorMachineRepresentation::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<tuple_2<MachineRepresentation, MachineType>>
    for CartesianProductGenerator<MachineRepresentation, MachineType>
{
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceMachineRepresentationMachineType {
        CartesianProductGenerator::<MachineRepresentation, MachineType>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<tuple_2<MachineRepresentation, WriteBarrierKind>>
    for CartesianProductGenerator<MachineRepresentation, WriteBarrierKind>
{
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceMachineRepresentationWriteBarrierKind {
        CartesianProductGenerator::<MachineRepresentation, WriteBarrierKind>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<tuple_2<ParameterType, i32>> for CartesianProductGenerator<ParameterType, i32> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceParameterType {
        CartesianProductGenerator::<ParameterType, i32>::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<TupleBoolValueType> for CartesianProductGeneratorBool {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<TupleBoolValueType> {
        CartesianProductGeneratorBool::end(this)
    }
}

#[cfg(feature = "unittests")]
impl End<TupleSharedFlagStrongAliasValueType> for CartesianProductGeneratorSharedFlag {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterfaceVtable<TupleSharedFlagStrongAliasValueType> {
        CartesianProductGeneratorSharedFlag::end(this)
    }
}

pub type CartesianProductGeneratorIteratorImplMachineRepresentation = CartesianProductGeneratorIteratorImplVtable<
    MachineRepresentation,
    tuple_2<MachineRepresentation, WriteBarrierKind>,
>;

pub type CartesianProductGeneratorIteratorImplSharedFlag =
    CartesianProductGeneratorIteratorImplVtable<ValueType, StrongAlias<SharedFlagTag, bool>>;

pub type CartesianProductGeneratorIteratorImplVtableMachineRepresentation =
    CartesianProductGeneratorIteratorImplVtable_2<
        MachineRepresentation,
        tuple_2<MachineRepresentation, WriteBarrierKind>,
    >;

pub type CartesianProductGeneratorIteratorImplVtableValueType =
    CartesianProductGeneratorIteratorImplVtable_2<ValueType, StrongAlias<SharedFlagTag, bool>>;

#[cfg(feature = "unittests")]
impl Advance for CartesianProductGeneratorIteratorImplVtable<bool, bool> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { CartesianProductGeneratorIteratorImplVtable::<bool, bool>::advance(this) }
}

#[cfg(feature = "unittests")]
impl Advance for CartesianProductGeneratorIteratorImplVtable<i32, TestCaseData> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) {
        CartesianProductGeneratorIteratorImplVtable::<i32, TestCaseData>::advance(this)
    }
}

#[cfg(feature = "unittests")]
impl Advance for CartesianProductGeneratorIteratorImplMachineRepresentation {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { CartesianProductGeneratorIteratorImplMachineRepresentation::advance(this) }
}

#[cfg(feature = "unittests")]
impl Advance for CartesianProductGeneratorIteratorImplVtable<MachineRepresentation, MachineType> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) {
        CartesianProductGeneratorIteratorImplVtable::<MachineRepresentation, MachineType>::advance(this)
    }
}

#[cfg(feature = "unittests")]
impl Advance for CartesianProductGeneratorIteratorImplVtable<MachineRepresentation, WriteBarrierKind> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) {
        CartesianProductGeneratorIteratorImplVtable::<MachineRepresentation, WriteBarrierKind>::advance(this)
    }
}

#[cfg(feature = "unittests")]
impl Advance for CartesianProductGeneratorIteratorImplVtable<ParameterType, i32> {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) {
        CartesianProductGeneratorIteratorImplVtable::<ParameterType, i32>::advance(this)
    }
}

#[cfg(feature = "unittests")]
impl Advance for CartesianProductGeneratorIteratorImplBool {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { CartesianProductGeneratorIteratorImplBool::advance(this) }
}

#[cfg(feature = "unittests")]
impl Advance for CartesianProductGeneratorIteratorImplSharedFlag {
    #[inline(always)]
    unsafe fn advance(this: *mut Self) { CartesianProductGeneratorIteratorImplSharedFlag::advance(this) }
}

#[cfg(feature = "unittests")]
impl Clone_<tuple_2<MachineRepresentation, WriteBarrierKind>>
    for CartesianProductGeneratorIteratorImplVtable<MachineRepresentation, WriteBarrierKind>
{
    #[inline(always)]
    unsafe fn clone(this: *const Self) -> *mut ParamIteratorInterfaceMachineRepresentationWriteBarrierKind {
        CartesianProductGeneratorIteratorImplVtable::<MachineRepresentation, WriteBarrierKind>::clone(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<tuple_2<bool, bool>> for CartesianProductGeneratorIteratorImplVtable<bool, bool> {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const tuple_2<bool, bool> {
        CartesianProductGeneratorIteratorImplVtable::<bool, bool>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<tuple_2<i32, TestCaseData>> for CartesianProductGeneratorIteratorImplVtable<i32, TestCaseData> {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const tuple_2<i32, TestCaseData> {
        CartesianProductGeneratorIteratorImplVtable::<i32, TestCaseData>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<TupleMachineRepresentationTuple> for CartesianProductGeneratorIteratorImplMachineRepresentation {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const TupleMachineRepresentationTuple {
        CartesianProductGeneratorIteratorImplMachineRepresentation::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<tuple_2<MachineRepresentation, MachineType>>
    for CartesianProductGeneratorIteratorImplVtable<MachineRepresentation, MachineType>
{
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const tuple_2<MachineRepresentation, MachineType> {
        CartesianProductGeneratorIteratorImplVtable::<MachineRepresentation, MachineType>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<tuple_2<MachineRepresentation, WriteBarrierKind>>
    for CartesianProductGeneratorIteratorImplVtable<MachineRepresentation, WriteBarrierKind>
{
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const tuple_2<MachineRepresentation, WriteBarrierKind> {
        CartesianProductGeneratorIteratorImplVtable::<MachineRepresentation, WriteBarrierKind>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<tuple_2<ParameterType, i32>> for CartesianProductGeneratorIteratorImplVtable<ParameterType, i32> {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const tuple_2<ParameterType, i32> {
        CartesianProductGeneratorIteratorImplVtable::<ParameterType, i32>::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<TupleBoolValueType> for CartesianProductGeneratorIteratorImplBool {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const TupleBoolValueType {
        CartesianProductGeneratorIteratorImplBool::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Current<TupleSharedFlagStrongAliasValueType> for CartesianProductGeneratorIteratorImplSharedFlag {
    #[inline(always)]
    unsafe fn current(this: *const Self) -> *const TupleSharedFlagStrongAliasValueType {
        CartesianProductGeneratorIteratorImplSharedFlag::current(this)
    }
}

#[cfg(feature = "unittests")]
impl Equals<tuple_2<bool, bool>> for CartesianProductGeneratorIteratorImplVtable<bool, bool> {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceBool) -> bool {
        CartesianProductGeneratorIteratorImplVtable::<bool, bool>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<tuple_2<i32, TestCaseData>> for CartesianProductGeneratorIteratorImplVtable<i32, TestCaseData> {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceI32) -> bool {
        CartesianProductGeneratorIteratorImplVtable::<i32, TestCaseData>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<TupleMachineRepresentationTuple> for CartesianProductGeneratorIteratorImplMachineRepresentation {
    #[inline(always)]
    unsafe fn equals(
        this: *const Self,
        other: *const ParamIteratorInterfaceVtable<TupleMachineRepresentationTuple>,
    ) -> bool {
        CartesianProductGeneratorIteratorImplMachineRepresentation::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<tuple_2<MachineRepresentation, MachineType>>
    for CartesianProductGeneratorIteratorImplVtable<MachineRepresentation, MachineType>
{
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceMachineRepresentationMachineType) -> bool {
        CartesianProductGeneratorIteratorImplVtable::<MachineRepresentation, MachineType>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<tuple_2<MachineRepresentation, WriteBarrierKind>>
    for CartesianProductGeneratorIteratorImplVtable<MachineRepresentation, WriteBarrierKind>
{
    #[inline(always)]
    unsafe fn equals(
        this: *const Self,
        other: *const ParamIteratorInterfaceMachineRepresentationWriteBarrierKind,
    ) -> bool {
        CartesianProductGeneratorIteratorImplVtable::<MachineRepresentation, WriteBarrierKind>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<tuple_2<ParameterType, i32>> for CartesianProductGeneratorIteratorImplVtable<ParameterType, i32> {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceParameterType) -> bool {
        CartesianProductGeneratorIteratorImplVtable::<ParameterType, i32>::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<TupleBoolValueType> for CartesianProductGeneratorIteratorImplBool {
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterfaceVtable<TupleBoolValueType>) -> bool {
        CartesianProductGeneratorIteratorImplBool::equals(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Equals<TupleSharedFlagStrongAliasValueType> for CartesianProductGeneratorIteratorImplSharedFlag {
    #[inline(always)]
    unsafe fn equals(
        this: *const Self,
        other: *const ParamIteratorInterfaceVtable<TupleSharedFlagStrongAliasValueType>,
    ) -> bool {
        CartesianProductGeneratorIteratorImplSharedFlag::equals(this, other)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CartesianProductHolder<Gen0, Gen1> {
    pub generators: tuple_2<Gen0, Gen1>,
}

pub type CartesianProductHolderBoolParamGenerator = CartesianProductHolder<ParamGenerator<bool>, ParamGenerator<bool>>;

impl<Gen0: Copy, Gen1: Copy> CartesianProductHolder<Gen0, Gen1> {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self
    where
        tuple_2<Gen0, Gen1>: modules_fuzztest::New<*mut tuple_2<Gen0, Gen1>, false, (), (), (), false>,
    {
        Self {
            generators: <tuple_2<Gen0, Gen1> as modules_fuzztest::New<
                *mut tuple_2<Gen0, Gen1>,
                false,
                (),
                (),
                (),
                false,
            >>::new(&raw mut (*p1).generators),
        }
    }
}

impl<T: Copy, U: Copy> CartesianProductHolder<ParamGenerator<T>, ParamGenerator<U>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        tuple_2::<ParamGenerator<T>, ParamGenerator<U>>::destroy(&raw mut (*this).generators);
    }
}

pub type CartesianProductHolderMachineRepresentation =
    CartesianProductHolder<ParamGenerator<MachineRepresentation>, CartesianProductHolderWriteBarrierKind>;

pub type CartesianProductHolderMachineType =
    CartesianProductHolder<ParamGenerator<MachineRepresentation>, ParamGenerator<MachineType>>;

pub type CartesianProductHolderWriteBarrierKind =
    CartesianProductHolder<ParamGenerator<MachineRepresentation>, ValueArray<WriteBarrierKind>>;

#[cfg(feature = "unittests")]
pub type CartesianProductHolderI32 = CartesianProductHolder<ParamGenerator<ParameterType>, ParamGenerator<i32>>;

#[cfg(feature = "unittests")]
pub type CartesianProductHolderTestCaseData = CartesianProductHolder<ValueArray_2<i32>, ParamGenerator<TestCaseData>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CartesianProductHolderBoolValueArray<Gen0> {
    pub generators: tuple_3<Gen0, ValueArray<bool>, ValueArray<bool>>,
}

pub type CartesianProductHolderSharedFlag =
    CartesianProductHolder<ValueArray_4<IndependentValueType, IndependentHeapType>, ValueArraySharedFlagTag>;

pub type CartesianProductHolderBoolValueArrayBool =
    CartesianProductHolderBoolValueArray<ValueArray_5<IndependentValueType, IndependentHeapType>>;

impl<Gen0: Copy, Gen1: Copy> modules_fuzztest::New<*mut CartesianProductHolder<Gen0, Gen1>, false, (), (), (), false>
    for CartesianProductHolder<Gen0, Gen1>
where
    tuple_2<Gen0, Gen1>: modules_fuzztest::New<*mut tuple_2<Gen0, Gen1>, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { CartesianProductHolder::<Gen0, Gen1>::new_move(p1) }
}

impl<T: Copy, U: Copy> Destroy<(), (), (), 0, 0, 0> for CartesianProductHolder<ParamGenerator<T>, ParamGenerator<U>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CartesianProductHolder::<ParamGenerator<T>, ParamGenerator<U>>::destroy(this) }
}

#[cfg(feature = "unittests")]
impl Destroy<(), (), (), 0, 0, 0> for CartesianProductHolderMachineRepresentation {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        CartesianProductHolderMachineRepresentation::destroy_machine_representation(this)
    }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*const CartesianProductHolderWriteBarrierKind, false, (), (), (), false>
    for CartesianProductHolderWriteBarrierKind
{
    #[inline(always)]
    unsafe fn new(p1: *const Self) -> Self { CartesianProductHolderWriteBarrierKind::new_copy(p1) }
}

#[cfg(feature = "unittests")]
impl Destroy<(), (), (), 0, 0, 0> for CartesianProductHolderTestCaseData {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CartesianProductHolderTestCaseData::destroy_test_case_data(this) }
}

impl<T: Copy, Gen1: Copy> CartesianProductHolder<ParamGenerator<T>, Gen1> {
    #[inline]
    pub unsafe fn new(g: *const ParamGenerator<T>, g_2: *const Gen1) -> Self
    where
        Gen1: modules_fuzztest::New<*const Gen1, false, (), (), (), false>,
    {
        Self { generators: tuple_2::<ParamGenerator<T>, Gen1>::with_t_3(g, g_2) }
    }
}

impl<Gen0: Copy> CartesianProductHolderBoolValueArray<Gen0> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new(g: *const Gen0, g_2: ValueArray<bool>, g_3: ValueArray<bool>) -> Self {
        Self {
            generators: tuple_3::<Gen0, ValueArray<bool>, ValueArray<bool>>::with_t_independent_value_type(g, g_2, g_3),
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_value_type_tuple_param_generator(ret: *mut ParamGenerator<TupleBoolValueType>, this: *const Self)
    where
        Gen0: ToValueTypeParamGenerator,
    {
        *ret = {
            rt::temp!(t, TupleBoolParamGeneratorValueType);
            ParamGenerator::<TupleBoolValueType>::new(rt::new_at(
                rt::operator_new(size_of::<CartesianProductGeneratorBool>()) as *mut CartesianProductGeneratorBool,
                CartesianProductGeneratorBool::new({
                    TupleBoolParamGeneratorValueType::construct_from_independent_value_type::<Gen0>(
                        t.p(),
                        &raw const (*this).generators,
                    );
                    t.live()
                }),
            ) as *mut ParamGeneratorInterface<TupleBoolValueType>)
        };
    }
}

pub trait New_3<T, Gen1>: Sized {
    unsafe fn new(g: T, g_2: *const Gen1) -> Self;
}

impl<T: Copy, Gen1: Copy> New_3<*const ParamGenerator<T>, Gen1> for CartesianProductHolder<ParamGenerator<T>, Gen1>
where
    Gen1: modules_fuzztest::New<*const Gen1, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn new(g: *const ParamGenerator<T>, g_2: *const Gen1) -> Self {
        CartesianProductHolder::<ParamGenerator<T>, Gen1>::new(g, g_2)
    }
}

#[cfg(feature = "unittests")]
impl New_3<ValueArray_2<i32>, ParamGenerator<TestCaseData>> for CartesianProductHolderTestCaseData {
    #[inline(always)]
    unsafe fn new(g: ValueArray_2<i32>, g_2: *const ParamGenerator<TestCaseData>) -> Self {
        CartesianProductHolderTestCaseData::new_i32(g, g_2)
    }
}

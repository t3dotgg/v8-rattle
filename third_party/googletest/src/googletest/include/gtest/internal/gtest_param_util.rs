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

use crate::include::v8_maybe;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::algorithm::UnwrapRange;
use crate::lib::bit_reference::__bit_iterator;
use crate::lib::filesystem::path;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::map::MapTypeParameterizedTestSuiteInfo;
use crate::lib::memory::{
    ConstructWithAWasmWrapperHandle, Delete, NewWithPCardinalityInterface, NewWithPU8, UniquePtrDefaultDelete,
    __allocation_guard, __shared_ptr_emplace, __shared_ptr_pointer, allocator, default_delete, make_shared_0_2,
    shared_ptr, shared_ptr_shared_ptr_default_delete, unique_ptr,
};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::set::SetStringString;
use crate::lib::split_buffer::__split_buffer;
use crate::lib::string::{add_copy_copy_str, string};
use crate::lib::tuple::{TupleParamGeneratorParamGenerator, TupleParamIterator, tuple};
use crate::lib::unordered_map::UnorderedMapUsizeString;
use crate::lib::utility::{integer_sequence, integer_sequence_2, integer_sequence_4};
use crate::lib::vector::{VectorConstructTransaction, vector};
use crate::src::base::small_vector::Distance;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::compiler::simplified_operator::ElementAccess;
use crate::src::compiler::turboshaft::assembler;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::ostream::endl;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::runtime::runtime::FunctionId;
use crate::src::wasm::value_type::{IndependentHeapType, IndependentValueType, ValueType};
use crate::src::wasm::wasm_module::AddressType;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::Test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    PrintTo, PrintToString, UniversalPrinter, UniversalTersePrinter, print_to_string, print_to_string_3,
    print_to_string_4,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, FlatTuple, FlatTuple11, FlatTuple3, FlatTuple4, FlatTuple9, FlatTupleBase3, FlatTupleBaseUsize_2,
    FlatTupleBase_2, FlatTupleConstructTag, SuiteApiResolver, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    GTestLog, GTestLogSeverity, checked_downcast_to_actual_type_const, is_al_num,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    insert_synthetic_test_case, is_true, make_and_register_test_info,
};
use crate::third_party::libc__::src::src::string::to_string_usize;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    ToSharedFlagParamGenerator, ToValueTypeParamGenerator, TupleValueTypeParamGenerator, TupleValueTypeParamIterator,
    get_copy_param_iterator_0, get_copy_param_iterator_1, get_mut_param_iterator_0, get_mut_param_iterator_1,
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
use crate::test_::unittests::compiler::common_operator_unittest::{CommonSharedOperatorTest, SharedOperator};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::js_operator_unittest::JSSharedOperatorTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::machine_operator_unittest::{MachineLoadOperatorTest, MachineStoreOperatorTest};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::{
    ParameterType, SlotConstraintTestSlotConstraintTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::simplified_operator_unittest::{
    PureOperator, SimplifiedElementAccessOperatorTest, SimplifiedPureOperatorTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{
    BoundedLoop, BoundedPartialLoop, LoopUnrollingAnalyzerSmallLoopTest,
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
    TurboshaftInstructionSelectorChangeInt32ToInt64TestChangeInt32ToInt64WithLoadTest,
    TurboshaftInstructionSelectorChangeUint32ToUint64TestChangeUint32ToUint64Test,
    TurboshaftInstructionSelectorElidedChangeUint32ToUint64TestParameterTest,
    TurboshaftInstructionSelectorSIMDArchShuffleTestSIMDArchShuffleTest,
    TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTestSIMDShuffleWithZeroInputTestTest,
    TurboshaftInstructionSelectorSIMDSwizzleConstantTestSimdSwizzleConstantTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleBoolBool, TupleI32TestCaseData, TupleMachineRepresentationMachineRepresentation,
    TupleMachineRepresentationMachineType, TupleMachineRepresentationParamGeneratorWriteBarrierKind,
    TupleMachineRepresentationWriteBarrierKind, TupleParameterType, TupleValueTypeSharedFlagSharedFlagTag,
};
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
use crate::test_::unittests::flags::flag_definitions_unittest::FlagAndName;
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::source_positions_unittest::TestCaseData;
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
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::NewWithV;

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
    pub unsafe fn new_2(a_param: *const ParamType, an_index: usize) -> Self {
        Self { param: *a_param, index: an_index }
    }
}

/// Interface for iterating over elements provided by an implementation
/// of ParamGeneratorInterface<T>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParamIteratorInterface<T> {
    pub vptr: *const rt::Table,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> ParamIteratorInterface<T> {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ParamIteratorInterfaceVtable<T>)).delete)(this) }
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

impl<T: Copy> Delete<(), (), ()> for ParamIteratorInterface<T> {
    #[inline(always)]
    unsafe fn delete(this: *mut Self) { ParamIteratorInterface::<T>::delete(this) }
}

/// Class iterating over elements provided by an implementation of
/// ParamGeneratorInterface<T>. It wraps ParamIteratorInterface<T>
/// and implements the const forward iterator concept.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParamIterator<T> {
    pub impl_: unique_ptr<ParamIteratorInterface<T>, default_delete<ParamIteratorInterface<T>>>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> ParamIterator<T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<ParamIteratorInterface<T>, default_delete<ParamIteratorInterface<T>>>::destroy::<(), (), ()>(
            &raw mut (*this).impl_,
        );
    }

    /// ParamIterator assumes ownership of the impl_ pointer.
    #[inline]
    pub unsafe fn new_copy<U: Copy>(other: *const Self) -> Self
    where
        U: Clone_<T>,
    {
        Self {
            impl_: unique_ptr::<ParamIteratorInterface<T>, default_delete<ParamIteratorInterface<T>>>::with_p(
                <U as Clone_<T>>::clone((*other).impl_.arrow() as *const U),
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn assign<U: Copy>(this: *mut Self, other: *const Self) -> *mut Self
    where
        U: Clone_<T>,
    {
        if this as *const Self != other {
            unique_ptr::<ParamIteratorInterface<T>, default_delete<ParamIteratorInterface<T>>>::reset_ptr::<(), (), ()>(
                &raw mut (*this).impl_,
                <U as Clone_<T>>::clone((*other).impl_.arrow() as *const U),
            );
        }
        this
    }

    #[inline]
    pub unsafe fn deref<U: Copy>(this: *const Self) -> *const T
    where
        U: Current<T>,
    {
        <U as Current<T>>::current((*this).impl_.arrow() as *const U)
    }

    /// Prefix version of operator++.
    #[inline]
    pub unsafe fn inc<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(this: *mut Self) -> *mut Self
    where
        U: Advance<V, W, X, Y>,
    {
        <U as Advance<V, W, X, Y>>::advance((*this).impl_.arrow() as *mut U);
        this
    }

    #[inline]
    pub unsafe fn eq<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(this: *const Self, other: *const Self) -> bool
    where
        U: Equals<T, V, W, X, Y>,
    {
        (*this).impl_.get() == (*other).impl_.get()
            || <U as Equals<T, V, W, X, Y>>::equals((*this).impl_.arrow() as *const U, (*other).impl_.deref())
    }

    #[inline]
    pub unsafe fn ne<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(this: *const Self, other: *const Self) -> bool
    where
        U: Equals<T, V, W, X, Y>,
    {
        !Self::eq::<U, V, W, X, Y>(this, other)
    }

    #[inline]
    pub unsafe fn new(impl_: *mut ParamIteratorInterface<T>) -> Self {
        Self {
            impl_: unique_ptr::<ParamIteratorInterface<T>, default_delete<ParamIteratorInterface<T>>>::with_p(impl_),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy> v8_maybe::Destroy<(), (), (), 0, 0, 0> for ParamIterator<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ParamIterator::<T>::destroy(this) }
}

impl<T: Copy> rt::Destroy for ParamIterator<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParamIterator<T>) { ParamIterator::<T>::destroy(this) }
}

pub trait Clone_<T>: Sized {
    unsafe fn clone(this: *const Self) -> *mut ParamIteratorInterface<T>;
}

impl<T: Copy, U: Copy> NewWithZone<*const ParamIterator<T>, U, false, (), (), false> for ParamIterator<T>
where
    U: Clone_<T>,
{
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self { ParamIterator::<T>::new_copy::<U>(other) }
}

pub trait Current<T>: Sized {
    unsafe fn current(this: *const Self) -> *const T;
}

pub trait Advance<T, U, V, W>: Sized {
    unsafe fn advance(this: *mut Self);
}

pub trait Equals<T, U, V, W, X>: Sized {
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterface<T>) -> bool;
}

/// ParamGeneratorInterface<T> is the binary interface to access generators
/// defined in other translation units.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParamGeneratorInterface<T> {
    pub vptr: *const rt::Table,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> ParamGeneratorInterface<T> {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const ParamGeneratorInterfaceVtable<T>)).delete)(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParamGeneratorInterfaceVtable<T> {
    pub destroy: unsafe fn(*mut ParamGeneratorInterface<T>),
    pub delete: unsafe fn(*mut ParamGeneratorInterface<T>),
    pub begin: unsafe fn(*const ParamGeneratorInterface<T>) -> *mut ParamIteratorInterface<T>,
    pub end: unsafe fn(*const ParamGeneratorInterface<T>) -> *mut ParamIteratorInterface<T>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> Delete<(), (), ()> for ParamGeneratorInterface<T> {
    #[inline(always)]
    unsafe fn delete(this: *mut Self) { ParamGeneratorInterface::<T>::delete(this) }
}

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
        __shared_ptr_pointer<
            *mut ParamGeneratorInterface<T>,
            shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<T>, ParamGeneratorInterface<T>>,
            allocator<ParamGeneratorInterface<T>>,
        >: NewWithPU8<ParamGeneratorInterface<T>>,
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
        *ret = ParamIterator::<T>::new(<U as Begin<T>>::begin((*this).impl_.arrow() as *const U));
    }

    #[inline]
    pub unsafe fn end<U: Copy>(ret: *mut ParamIterator<T>, this: *const Self)
    where
        U: End<T>,
    {
        *ret = ParamIterator::<T>::new(<U as End<T>>::end((*this).impl_.arrow() as *const U));
    }
}

impl<T: Copy> v8_maybe::Destroy<(), (), (), 0, 0, 0> for ParamGenerator<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ParamGenerator::<T>::destroy(this) }
}

impl<T: Copy> rt::Destroy for ParamGenerator<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParamGenerator<T>) { ParamGenerator::<T>::destroy(this) }
}

impl<T: Copy> NewWithZone<*const ParamGenerator<T>, (), false, (), (), false> for ParamGenerator<T> {
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self { ParamGenerator::<T>::new_copy(other) }
}

pub trait Begin<T>: Sized {
    unsafe fn begin(this: *const Self) -> *mut ParamIteratorInterface<T>;
}

pub trait End<T>: Sized {
    unsafe fn end(this: *const Self) -> *mut ParamIteratorInterface<T>;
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

/// class ValuesInIteratorRangeGenerator::Iterator
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValuesInIteratorRangeGeneratorIterator<T, U = __wrap_iter<*const T>> {
    pub base_: ParamIteratorInterface<T>,
    pub base: *const ParamGeneratorInterface<T>,
    pub iterator: U,
    /// A cached value of *iterator. We keep it here to allow access by
    /// pointer in the wrapping iterator's operator->().
    /// value needs to be mutable to be accessed in Current().
    /// Use of std::unique_ptr helps manage cached value's lifetime,
    /// which is bound by the lifespan of the iterator itself.
    pub value: UniquePtrDefaultDelete<T>,
}

impl<T: Copy> ValuesInIteratorRangeGeneratorIterator<T> {
    #[inline]
    pub unsafe fn equals(this: *const Self, other: *const ParamIteratorInterface<T>) -> bool
    where
        Self: BaseGenerator<T>,
    {
        // Having the same base generator guarantees that the other
        // iterator is of the same type and we can downcast.
        if !is_true(
            <Self as BaseGenerator<T>>::base_generator(this)
                == <Self as BaseGenerator<T>>::base_generator(other as *const Self),
        ) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".as_ptr(),
                    348,
                );
                ostream::shl(
                    print_str(
                        print_str(
                            print_str(
                                GTestLog::get_stream(t.live()),
                                c"Condition BaseGenerator() == other.BaseGenerator() failed. ".as_ptr(),
                            ),
                            c"The program attempted to compare iterators ".as_ptr(),
                        ),
                        c"from different generators.".as_ptr(),
                    ),
                    Some(endl),
                );
            }
        }
        eq_wrap_iter_wrap_iter::<T>(
            (*this).iterator,
            (*checked_downcast_to_actual_type_const::<T, ValuesInIteratorRangeGeneratorIterator<T>>(other)).iterator,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValuesInIteratorRangeGeneratorIteratorVtable<T, U = __wrap_iter<*const T>> {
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
        ForwardIterator: Distance + UnwrapRange<*const MachineType>,
    {
        let mut this = Self {
            base: ParamGeneratorInterface::<MachineType>::new(),
            container: vector::<MachineType, allocator<MachineType>>::with_first_first::<
                ForwardIterator,
                *const MachineType,
            >(begin, end),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(VALUES_IN_ITERATOR_RANGE_GENERATOR_MACHINE_TYPE_VTABLE);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValuesInIteratorRangeGeneratorVtable<T, U = vector<T, allocator<T>>> {
    pub destroy: unsafe fn(*mut ValuesInIteratorRangeGenerator<T, U>),
    pub delete: unsafe fn(*mut ValuesInIteratorRangeGenerator<T, U>),
    pub begin: unsafe fn(*const ValuesInIteratorRangeGenerator<T, U>) -> *mut ParamIteratorInterface<T>,
    pub end: unsafe fn(*const ValuesInIteratorRangeGenerator<T, U>) -> *mut ParamIteratorInterface<T>,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<i32> as gtest_param_test::New<__wrap_iter<*const i32>>: new(begin: __wrap_iter<*const i32>, end: __wrap_iter<*const i32>) -> Self = <ValuesInIteratorRangeGenerator<i32>>::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<path> as gtest_param_test::New<__wrap_iter<*const path>>: new(begin: __wrap_iter<*const path>, end: __wrap_iter<*const path>) -> Self = <ValuesInIteratorRangeGenerator<path>>::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<SharedFlag> as gtest_param_test::New<__wrap_iter<*const SharedFlag>>: new(begin: __wrap_iter<*const SharedFlag>, end: __wrap_iter<*const SharedFlag>) -> Self = <ValuesInIteratorRangeGenerator<SharedFlag>>::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<FlagAndName> as gtest_param_test::New<__wrap_iter<*const FlagAndName>>: new(begin: __wrap_iter<*const FlagAndName>, end: __wrap_iter<*const FlagAndName>) -> Self = <ValuesInIteratorRangeGenerator<FlagAndName>>::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<MachineRepresentation> as gtest_param_test::New<*const MachineRepresentation>: new(begin: *const MachineRepresentation, end: *const MachineRepresentation) -> Self = <ValuesInIteratorRangeGenerator<MachineRepresentation>>::new);

#[cfg(feature = "unittests")]
impl<ForwardIterator: Copy> gtest_param_test::New<ForwardIterator> for ValuesInIteratorRangeGenerator<MachineType>
where
    ForwardIterator: Distance + UnwrapRange<*const MachineType>,
{
    #[inline(always)]
    unsafe fn new(begin: ForwardIterator, end: ForwardIterator) -> Self {
        <ValuesInIteratorRangeGenerator<MachineType>>::new::<ForwardIterator>(begin, end)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<MicrotaskQueueTestConfig> as gtest_param_test::New<__wrap_iter<*const MicrotaskQueueTestConfig>>: new(begin: __wrap_iter<*const MicrotaskQueueTestConfig>, end: __wrap_iter<*const MicrotaskQueueTestConfig>) -> Self = <ValuesInIteratorRangeGenerator<MicrotaskQueueTestConfig>>::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<FunctionId> as gtest_param_test::New<__wrap_iter<*const FunctionId>>: new(begin: __wrap_iter<*const FunctionId>, end: __wrap_iter<*const FunctionId>) -> Self = <ValuesInIteratorRangeGenerator<FunctionId>>::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<ParameterType> as gtest_param_test::New<*const ParameterType>: new(begin: *const ParameterType, end: *const ParameterType) -> Self = <ValuesInIteratorRangeGenerator<ParameterType>>::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<ElementAccess> as gtest_param_test::New<*const ElementAccess>: new(begin: *const ElementAccess, end: *const ElementAccess) -> Self = <ValuesInIteratorRangeGenerator<ElementAccess>>::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<WriteBarrierKind> as gtest_param_test::New<__wrap_iter<*const WriteBarrierKind>>: new(begin: __wrap_iter<*const WriteBarrierKind>, end: __wrap_iter<*const WriteBarrierKind>) -> Self = <ValuesInIteratorRangeGenerator<WriteBarrierKind>>::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<SharedOperator> as gtest_param_test::New<*const SharedOperator>: new(begin: *const SharedOperator, end: *const SharedOperator) -> Self = <ValuesInIteratorRangeGenerator<SharedOperator>>::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<js_operator_unittest::SharedOperator> as gtest_param_test::New<*const js_operator_unittest::SharedOperator>: new(begin: *const js_operator_unittest::SharedOperator, end: *const js_operator_unittest::SharedOperator) -> Self = <ValuesInIteratorRangeGenerator<js_operator_unittest::SharedOperator>>::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<PureOperator> as gtest_param_test::New<*const PureOperator>: new(begin: *const PureOperator, end: *const PureOperator) -> Self = <ValuesInIteratorRangeGenerator<PureOperator>>::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<BinaryOperation> as gtest_param_test::New<*const BinaryOperation>: new(begin: *const BinaryOperation, end: *const BinaryOperation) -> Self = <ValuesInIteratorRangeGenerator<BinaryOperation>>::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<LoadWithToInt64Extension> as gtest_param_test::New<*const LoadWithToInt64Extension>: new(begin: *const LoadWithToInt64Extension, end: *const LoadWithToInt64Extension) -> Self = <ValuesInIteratorRangeGenerator<LoadWithToInt64Extension>>::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<MachInst2> as gtest_param_test::New<*const MachInst2>: new(begin: *const MachInst2, end: *const MachInst2) -> Self = <ValuesInIteratorRangeGenerator<MachInst2>>::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<MemoryAccess> as gtest_param_test::New<*const MemoryAccess>: new(begin: *const MemoryAccess, end: *const MemoryAccess) -> Self = <ValuesInIteratorRangeGenerator<MemoryAccess>>::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<AddOrSub128> as gtest_param_test::New<*const AddOrSub128>: new(begin: *const AddOrSub128, end: *const AddOrSub128) -> Self = <ValuesInIteratorRangeGenerator<AddOrSub128>>::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<ArchShuffle> as gtest_param_test::New<*const ArchShuffle>: new(begin: *const ArchShuffle, end: *const ArchShuffle) -> Self = <ValuesInIteratorRangeGenerator<ArchShuffle>>::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<BoundedLoop> as gtest_param_test::New<*const BoundedLoop>: new(begin: *const BoundedLoop, end: *const BoundedLoop) -> Self = <ValuesInIteratorRangeGenerator<BoundedLoop>>::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<BoundedPartialLoop> as gtest_param_test::New<*const BoundedPartialLoop>: new(begin: *const BoundedPartialLoop, end: *const BoundedPartialLoop) -> Self = <ValuesInIteratorRangeGenerator<BoundedPartialLoop>>::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<OverflowBinopOp> as gtest_param_test::New<*const OverflowBinopOp>: new(begin: *const OverflowBinopOp, end: *const OverflowBinopOp) -> Self = <ValuesInIteratorRangeGenerator<OverflowBinopOp>>::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<ShuffleWithZeroInput> as gtest_param_test::New<*const ShuffleWithZeroInput>: new(begin: *const ShuffleWithZeroInput, end: *const ShuffleWithZeroInput) -> Self = <ValuesInIteratorRangeGenerator<ShuffleWithZeroInput>>::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<SwizzleConstants> as gtest_param_test::New<*const SwizzleConstants>: new(begin: *const SwizzleConstants, end: *const SwizzleConstants) -> Self = <ValuesInIteratorRangeGenerator<SwizzleConstants>>::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<TestCaseData> as gtest_param_test::New<*const TestCaseData>: new(begin: *const TestCaseData, end: *const TestCaseData) -> Self = <ValuesInIteratorRangeGenerator<TestCaseData>>::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<AddressType> as gtest_param_test::New<__wrap_iter<*const AddressType>>: new(begin: __wrap_iter<*const AddressType>, end: __wrap_iter<*const AddressType>) -> Self = <ValuesInIteratorRangeGenerator<AddressType>>::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<CompileType> as gtest_param_test::New<__wrap_iter<*const CompileType>>: new(begin: __wrap_iter<*const CompileType>, end: __wrap_iter<*const CompileType>) -> Self = <ValuesInIteratorRangeGenerator<CompileType>>::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<TrapHandlerStyle> as gtest_param_test::New<__wrap_iter<*const TrapHandlerStyle>>: new(begin: __wrap_iter<*const TrapHandlerStyle>, end: __wrap_iter<*const TrapHandlerStyle>) -> Self = <ValuesInIteratorRangeGenerator<TrapHandlerStyle>>::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<ValueType> as gtest_param_test::New<__wrap_iter<*const ValueType>>: new(begin: __wrap_iter<*const ValueType>, end: __wrap_iter<*const ValueType>) -> Self = <ValuesInIteratorRangeGenerator<ValueType>>::new);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<bool, VectorBool> as Begin<bool>: begin(this: *const Self) -> *mut ParamIteratorInterface<bool> = ValuesInIteratorRangeGenerator::<bool, VectorBool>::begin);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<path> as Begin<path>: begin(this: *const Self) -> *mut ParamIteratorInterface<path> = <ValuesInIteratorRangeGenerator<path>>::begin);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<SharedFlag> as Begin<SharedFlag>: begin(this: *const Self) -> *mut ParamIteratorInterface<SharedFlag> = <ValuesInIteratorRangeGenerator<SharedFlag>>::begin);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<FlagAndName> as Begin<FlagAndName>: begin(this: *const Self) -> *mut ParamIteratorInterface<FlagAndName> = <ValuesInIteratorRangeGenerator<FlagAndName>>::begin);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<MachineRepresentation> as Begin<MachineRepresentation>: begin(this: *const Self) -> *mut ParamIteratorInterface<MachineRepresentation> = <ValuesInIteratorRangeGenerator<MachineRepresentation>>::begin);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<MachineType> as Begin<MachineType>: begin(this: *const Self) -> *mut ParamIteratorInterface<MachineType> = <ValuesInIteratorRangeGenerator<MachineType>>::begin);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<MicrotaskQueueTestConfig> as Begin<MicrotaskQueueTestConfig>: begin(this: *const Self) -> *mut ParamIteratorInterface<MicrotaskQueueTestConfig> = <ValuesInIteratorRangeGenerator<MicrotaskQueueTestConfig>>::begin);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<FunctionId> as Begin<FunctionId>: begin(this: *const Self) -> *mut ParamIteratorInterface<FunctionId> = <ValuesInIteratorRangeGenerator<FunctionId>>::begin);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<ParameterType> as Begin<ParameterType>: begin(this: *const Self) -> *mut ParamIteratorInterface<ParameterType> = <ValuesInIteratorRangeGenerator<ParameterType>>::begin);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<ElementAccess> as Begin<ElementAccess>: begin(this: *const Self) -> *mut ParamIteratorInterface<ElementAccess> = <ValuesInIteratorRangeGenerator<ElementAccess>>::begin);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<WriteBarrierKind> as Begin<WriteBarrierKind>: begin(this: *const Self) -> *mut ParamIteratorInterface<WriteBarrierKind> = <ValuesInIteratorRangeGenerator<WriteBarrierKind>>::begin);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<SharedOperator> as Begin<SharedOperator>: begin(this: *const Self) -> *mut ParamIteratorInterface<SharedOperator> = <ValuesInIteratorRangeGenerator<SharedOperator>>::begin);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<js_operator_unittest::SharedOperator> as Begin<js_operator_unittest::SharedOperator>: begin(this: *const Self) -> *mut ParamIteratorInterface<js_operator_unittest::SharedOperator> = <ValuesInIteratorRangeGenerator<js_operator_unittest::SharedOperator>>::begin);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<PureOperator> as Begin<PureOperator>: begin(this: *const Self) -> *mut ParamIteratorInterface<PureOperator> = <ValuesInIteratorRangeGenerator<PureOperator>>::begin);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<BinaryOperation> as Begin<BinaryOperation>: begin(this: *const Self) -> *mut ParamIteratorInterface<BinaryOperation> = <ValuesInIteratorRangeGenerator<BinaryOperation>>::begin);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<LoadWithToInt64Extension> as Begin<LoadWithToInt64Extension>: begin(this: *const Self) -> *mut ParamIteratorInterface<LoadWithToInt64Extension> = <ValuesInIteratorRangeGenerator<LoadWithToInt64Extension>>::begin);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<MachInst2> as Begin<MachInst2>: begin(this: *const Self) -> *mut ParamIteratorInterface<MachInst2> = <ValuesInIteratorRangeGenerator<MachInst2>>::begin);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<MemoryAccess> as Begin<MemoryAccess>: begin(this: *const Self) -> *mut ParamIteratorInterface<MemoryAccess> = <ValuesInIteratorRangeGenerator<MemoryAccess>>::begin);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<AddOrSub128> as Begin<AddOrSub128>: begin(this: *const Self) -> *mut ParamIteratorInterface<AddOrSub128> = <ValuesInIteratorRangeGenerator<AddOrSub128>>::begin);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<ArchShuffle> as Begin<ArchShuffle>: begin(this: *const Self) -> *mut ParamIteratorInterface<ArchShuffle> = <ValuesInIteratorRangeGenerator<ArchShuffle>>::begin);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<BoundedLoop> as Begin<BoundedLoop>: begin(this: *const Self) -> *mut ParamIteratorInterface<BoundedLoop> = <ValuesInIteratorRangeGenerator<BoundedLoop>>::begin);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<BoundedPartialLoop> as Begin<BoundedPartialLoop>: begin(this: *const Self) -> *mut ParamIteratorInterface<BoundedPartialLoop> = <ValuesInIteratorRangeGenerator<BoundedPartialLoop>>::begin);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<OverflowBinopOp> as Begin<OverflowBinopOp>: begin(this: *const Self) -> *mut ParamIteratorInterface<OverflowBinopOp> = <ValuesInIteratorRangeGenerator<OverflowBinopOp>>::begin);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<ShuffleWithZeroInput> as Begin<ShuffleWithZeroInput>: begin(this: *const Self) -> *mut ParamIteratorInterface<ShuffleWithZeroInput> = <ValuesInIteratorRangeGenerator<ShuffleWithZeroInput>>::begin);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<SwizzleConstants> as Begin<SwizzleConstants>: begin(this: *const Self) -> *mut ParamIteratorInterface<SwizzleConstants> = <ValuesInIteratorRangeGenerator<SwizzleConstants>>::begin);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<TestCaseData> as Begin<TestCaseData>: begin(this: *const Self) -> *mut ParamIteratorInterface<TestCaseData> = <ValuesInIteratorRangeGenerator<TestCaseData>>::begin);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<AddressType> as Begin<AddressType>: begin(this: *const Self) -> *mut ParamIteratorInterface<AddressType> = <ValuesInIteratorRangeGenerator<AddressType>>::begin);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<CompileType> as Begin<CompileType>: begin(this: *const Self) -> *mut ParamIteratorInterface<CompileType> = <ValuesInIteratorRangeGenerator<CompileType>>::begin);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<TrapHandlerStyle> as Begin<TrapHandlerStyle>: begin(this: *const Self) -> *mut ParamIteratorInterface<TrapHandlerStyle> = <ValuesInIteratorRangeGenerator<TrapHandlerStyle>>::begin);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<ValueType> as Begin<ValueType>: begin(this: *const Self) -> *mut ParamIteratorInterface<ValueType> = <ValuesInIteratorRangeGenerator<ValueType>>::begin);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<bool, VectorBool> as End<bool>: end(this: *const Self) -> *mut ParamIteratorInterface<bool> = ValuesInIteratorRangeGenerator::<bool, VectorBool>::end);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<path> as End<path>: end(this: *const Self) -> *mut ParamIteratorInterface<path> = <ValuesInIteratorRangeGenerator<path>>::end);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<SharedFlag> as End<SharedFlag>: end(this: *const Self) -> *mut ParamIteratorInterface<SharedFlag> = <ValuesInIteratorRangeGenerator<SharedFlag>>::end);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<FlagAndName> as End<FlagAndName>: end(this: *const Self) -> *mut ParamIteratorInterface<FlagAndName> = <ValuesInIteratorRangeGenerator<FlagAndName>>::end);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<MachineRepresentation> as End<MachineRepresentation>: end(this: *const Self) -> *mut ParamIteratorInterface<MachineRepresentation> = <ValuesInIteratorRangeGenerator<MachineRepresentation>>::end);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<MachineType> as End<MachineType>: end(this: *const Self) -> *mut ParamIteratorInterface<MachineType> = <ValuesInIteratorRangeGenerator<MachineType>>::end);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<MicrotaskQueueTestConfig> as End<MicrotaskQueueTestConfig>: end(this: *const Self) -> *mut ParamIteratorInterface<MicrotaskQueueTestConfig> = <ValuesInIteratorRangeGenerator<MicrotaskQueueTestConfig>>::end);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<FunctionId> as End<FunctionId>: end(this: *const Self) -> *mut ParamIteratorInterface<FunctionId> = <ValuesInIteratorRangeGenerator<FunctionId>>::end);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<ParameterType> as End<ParameterType>: end(this: *const Self) -> *mut ParamIteratorInterface<ParameterType> = <ValuesInIteratorRangeGenerator<ParameterType>>::end);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<ElementAccess> as End<ElementAccess>: end(this: *const Self) -> *mut ParamIteratorInterface<ElementAccess> = <ValuesInIteratorRangeGenerator<ElementAccess>>::end);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<WriteBarrierKind> as End<WriteBarrierKind>: end(this: *const Self) -> *mut ParamIteratorInterface<WriteBarrierKind> = <ValuesInIteratorRangeGenerator<WriteBarrierKind>>::end);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<SharedOperator> as End<SharedOperator>: end(this: *const Self) -> *mut ParamIteratorInterface<SharedOperator> = <ValuesInIteratorRangeGenerator<SharedOperator>>::end);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<js_operator_unittest::SharedOperator> as End<js_operator_unittest::SharedOperator>: end(this: *const Self) -> *mut ParamIteratorInterface<js_operator_unittest::SharedOperator> = <ValuesInIteratorRangeGenerator<js_operator_unittest::SharedOperator>>::end);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<PureOperator> as End<PureOperator>: end(this: *const Self) -> *mut ParamIteratorInterface<PureOperator> = <ValuesInIteratorRangeGenerator<PureOperator>>::end);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<BinaryOperation> as End<BinaryOperation>: end(this: *const Self) -> *mut ParamIteratorInterface<BinaryOperation> = <ValuesInIteratorRangeGenerator<BinaryOperation>>::end);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<LoadWithToInt64Extension> as End<LoadWithToInt64Extension>: end(this: *const Self) -> *mut ParamIteratorInterface<LoadWithToInt64Extension> = <ValuesInIteratorRangeGenerator<LoadWithToInt64Extension>>::end);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<MachInst2> as End<MachInst2>: end(this: *const Self) -> *mut ParamIteratorInterface<MachInst2> = <ValuesInIteratorRangeGenerator<MachInst2>>::end);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<MemoryAccess> as End<MemoryAccess>: end(this: *const Self) -> *mut ParamIteratorInterface<MemoryAccess> = <ValuesInIteratorRangeGenerator<MemoryAccess>>::end);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<AddOrSub128> as End<AddOrSub128>: end(this: *const Self) -> *mut ParamIteratorInterface<AddOrSub128> = <ValuesInIteratorRangeGenerator<AddOrSub128>>::end);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<ArchShuffle> as End<ArchShuffle>: end(this: *const Self) -> *mut ParamIteratorInterface<ArchShuffle> = <ValuesInIteratorRangeGenerator<ArchShuffle>>::end);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<BoundedLoop> as End<BoundedLoop>: end(this: *const Self) -> *mut ParamIteratorInterface<BoundedLoop> = <ValuesInIteratorRangeGenerator<BoundedLoop>>::end);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<BoundedPartialLoop> as End<BoundedPartialLoop>: end(this: *const Self) -> *mut ParamIteratorInterface<BoundedPartialLoop> = <ValuesInIteratorRangeGenerator<BoundedPartialLoop>>::end);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<OverflowBinopOp> as End<OverflowBinopOp>: end(this: *const Self) -> *mut ParamIteratorInterface<OverflowBinopOp> = <ValuesInIteratorRangeGenerator<OverflowBinopOp>>::end);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<ShuffleWithZeroInput> as End<ShuffleWithZeroInput>: end(this: *const Self) -> *mut ParamIteratorInterface<ShuffleWithZeroInput> = <ValuesInIteratorRangeGenerator<ShuffleWithZeroInput>>::end);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<SwizzleConstants> as End<SwizzleConstants>: end(this: *const Self) -> *mut ParamIteratorInterface<SwizzleConstants> = <ValuesInIteratorRangeGenerator<SwizzleConstants>>::end);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<TestCaseData> as End<TestCaseData>: end(this: *const Self) -> *mut ParamIteratorInterface<TestCaseData> = <ValuesInIteratorRangeGenerator<TestCaseData>>::end);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<AddressType> as End<AddressType>: end(this: *const Self) -> *mut ParamIteratorInterface<AddressType> = <ValuesInIteratorRangeGenerator<AddressType>>::end);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<CompileType> as End<CompileType>: end(this: *const Self) -> *mut ParamIteratorInterface<CompileType> = <ValuesInIteratorRangeGenerator<CompileType>>::end);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<TrapHandlerStyle> as End<TrapHandlerStyle>: end(this: *const Self) -> *mut ParamIteratorInterface<TrapHandlerStyle> = <ValuesInIteratorRangeGenerator<TrapHandlerStyle>>::end);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGenerator<ValueType> as End<ValueType>: end(this: *const Self) -> *mut ParamIteratorInterface<ValueType> = <ValuesInIteratorRangeGenerator<ValueType>>::end);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<path> as BaseGenerator<path>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<path> = <ValuesInIteratorRangeGeneratorIterator<path>>::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<SharedFlag> as BaseGenerator<SharedFlag>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<SharedFlag> = <ValuesInIteratorRangeGeneratorIterator<SharedFlag>>::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<FlagAndName> as BaseGenerator<FlagAndName>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<FlagAndName> = <ValuesInIteratorRangeGeneratorIterator<FlagAndName>>::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<MachineRepresentation> as BaseGenerator<MachineRepresentation>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<MachineRepresentation> = <ValuesInIteratorRangeGeneratorIterator<MachineRepresentation>>::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<MachineType> as BaseGenerator<MachineType>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<MachineType> = <ValuesInIteratorRangeGeneratorIterator<MachineType>>::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<MicrotaskQueueTestConfig> as BaseGenerator<MicrotaskQueueTestConfig>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<MicrotaskQueueTestConfig> = <ValuesInIteratorRangeGeneratorIterator<MicrotaskQueueTestConfig>>::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<FunctionId> as BaseGenerator<FunctionId>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<FunctionId> = <ValuesInIteratorRangeGeneratorIterator<FunctionId>>::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<ParameterType> as BaseGenerator<ParameterType>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<ParameterType> = <ValuesInIteratorRangeGeneratorIterator<ParameterType>>::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<ElementAccess> as BaseGenerator<ElementAccess>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<ElementAccess> = <ValuesInIteratorRangeGeneratorIterator<ElementAccess>>::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<WriteBarrierKind> as BaseGenerator<WriteBarrierKind>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<WriteBarrierKind> = <ValuesInIteratorRangeGeneratorIterator<WriteBarrierKind>>::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<SharedOperator> as BaseGenerator<SharedOperator>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<SharedOperator> = <ValuesInIteratorRangeGeneratorIterator<SharedOperator>>::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<js_operator_unittest::SharedOperator> as BaseGenerator<js_operator_unittest::SharedOperator>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<js_operator_unittest::SharedOperator> = <ValuesInIteratorRangeGeneratorIterator<js_operator_unittest::SharedOperator>>::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<PureOperator> as BaseGenerator<PureOperator>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<PureOperator> = <ValuesInIteratorRangeGeneratorIterator<PureOperator>>::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<BinaryOperation> as BaseGenerator<BinaryOperation>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<BinaryOperation> = <ValuesInIteratorRangeGeneratorIterator<BinaryOperation>>::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<LoadWithToInt64Extension> as BaseGenerator<LoadWithToInt64Extension>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<LoadWithToInt64Extension> = <ValuesInIteratorRangeGeneratorIterator<LoadWithToInt64Extension>>::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<MachInst2> as BaseGenerator<MachInst2>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<MachInst2> = <ValuesInIteratorRangeGeneratorIterator<MachInst2>>::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<MemoryAccess> as BaseGenerator<MemoryAccess>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<MemoryAccess> = <ValuesInIteratorRangeGeneratorIterator<MemoryAccess>>::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<AddOrSub128> as BaseGenerator<AddOrSub128>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<AddOrSub128> = <ValuesInIteratorRangeGeneratorIterator<AddOrSub128>>::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<ArchShuffle> as BaseGenerator<ArchShuffle>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<ArchShuffle> = <ValuesInIteratorRangeGeneratorIterator<ArchShuffle>>::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<BoundedLoop> as BaseGenerator<BoundedLoop>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<BoundedLoop> = <ValuesInIteratorRangeGeneratorIterator<BoundedLoop>>::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<BoundedPartialLoop> as BaseGenerator<BoundedPartialLoop>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<BoundedPartialLoop> = <ValuesInIteratorRangeGeneratorIterator<BoundedPartialLoop>>::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<OverflowBinopOp> as BaseGenerator<OverflowBinopOp>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<OverflowBinopOp> = <ValuesInIteratorRangeGeneratorIterator<OverflowBinopOp>>::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<ShuffleWithZeroInput> as BaseGenerator<ShuffleWithZeroInput>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<ShuffleWithZeroInput> = <ValuesInIteratorRangeGeneratorIterator<ShuffleWithZeroInput>>::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<SwizzleConstants> as BaseGenerator<SwizzleConstants>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<SwizzleConstants> = <ValuesInIteratorRangeGeneratorIterator<SwizzleConstants>>::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<TestCaseData> as BaseGenerator<TestCaseData>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<TestCaseData> = <ValuesInIteratorRangeGeneratorIterator<TestCaseData>>::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<AddressType> as BaseGenerator<AddressType>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<AddressType> = <ValuesInIteratorRangeGeneratorIterator<AddressType>>::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<CompileType> as BaseGenerator<CompileType>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<CompileType> = <ValuesInIteratorRangeGeneratorIterator<CompileType>>::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<TrapHandlerStyle> as BaseGenerator<TrapHandlerStyle>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<TrapHandlerStyle> = <ValuesInIteratorRangeGeneratorIterator<TrapHandlerStyle>>::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<ValueType> as BaseGenerator<ValueType>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<ValueType> = <ValuesInIteratorRangeGeneratorIterator<ValueType>>::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<bool, __bit_iterator<VectorBool, true>> as Advance<(), (), (), ()>: advance(this: *mut Self) = ValuesInIteratorRangeGeneratorIterator::<bool, __bit_iterator<VectorBool, true>>::advance);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<path> as Advance<(), (), (), ()>: advance(this: *mut Self) = <ValuesInIteratorRangeGeneratorIterator<path>>::advance);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<SharedFlag> as Advance<(), (), (), ()>: advance(this: *mut Self) = <ValuesInIteratorRangeGeneratorIterator<SharedFlag>>::advance);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<FlagAndName> as Advance<(), (), (), ()>: advance(this: *mut Self) = <ValuesInIteratorRangeGeneratorIterator<FlagAndName>>::advance);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<MachineRepresentation> as Advance<(), (), (), ()>: advance(this: *mut Self) = <ValuesInIteratorRangeGeneratorIterator<MachineRepresentation>>::advance);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<MachineType> as Advance<(), (), (), ()>: advance(this: *mut Self) = <ValuesInIteratorRangeGeneratorIterator<MachineType>>::advance);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<MicrotaskQueueTestConfig> as Advance<(), (), (), ()>: advance(this: *mut Self) = <ValuesInIteratorRangeGeneratorIterator<MicrotaskQueueTestConfig>>::advance);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<FunctionId> as Advance<(), (), (), ()>: advance(this: *mut Self) = <ValuesInIteratorRangeGeneratorIterator<FunctionId>>::advance);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<ParameterType> as Advance<(), (), (), ()>: advance(this: *mut Self) = <ValuesInIteratorRangeGeneratorIterator<ParameterType>>::advance);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<ElementAccess> as Advance<(), (), (), ()>: advance(this: *mut Self) = <ValuesInIteratorRangeGeneratorIterator<ElementAccess>>::advance);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<WriteBarrierKind> as Advance<(), (), (), ()>: advance(this: *mut Self) = <ValuesInIteratorRangeGeneratorIterator<WriteBarrierKind>>::advance);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<SharedOperator> as Advance<(), (), (), ()>: advance(this: *mut Self) = <ValuesInIteratorRangeGeneratorIterator<SharedOperator>>::advance);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<js_operator_unittest::SharedOperator> as Advance<(), (), (), ()>: advance(this: *mut Self) = <ValuesInIteratorRangeGeneratorIterator<js_operator_unittest::SharedOperator>>::advance);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<PureOperator> as Advance<(), (), (), ()>: advance(this: *mut Self) = <ValuesInIteratorRangeGeneratorIterator<PureOperator>>::advance);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<BinaryOperation> as Advance<(), (), (), ()>: advance(this: *mut Self) = <ValuesInIteratorRangeGeneratorIterator<BinaryOperation>>::advance);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<LoadWithToInt64Extension> as Advance<(), (), (), ()>: advance(this: *mut Self) = <ValuesInIteratorRangeGeneratorIterator<LoadWithToInt64Extension>>::advance);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<MachInst2> as Advance<(), (), (), ()>: advance(this: *mut Self) = <ValuesInIteratorRangeGeneratorIterator<MachInst2>>::advance);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<MemoryAccess> as Advance<(), (), (), ()>: advance(this: *mut Self) = <ValuesInIteratorRangeGeneratorIterator<MemoryAccess>>::advance);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<AddOrSub128> as Advance<(), (), (), ()>: advance(this: *mut Self) = <ValuesInIteratorRangeGeneratorIterator<AddOrSub128>>::advance);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<ArchShuffle> as Advance<(), (), (), ()>: advance(this: *mut Self) = <ValuesInIteratorRangeGeneratorIterator<ArchShuffle>>::advance);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<BoundedLoop> as Advance<(), (), (), ()>: advance(this: *mut Self) = <ValuesInIteratorRangeGeneratorIterator<BoundedLoop>>::advance);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<BoundedPartialLoop> as Advance<(), (), (), ()>: advance(this: *mut Self) = <ValuesInIteratorRangeGeneratorIterator<BoundedPartialLoop>>::advance);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<OverflowBinopOp> as Advance<(), (), (), ()>: advance(this: *mut Self) = <ValuesInIteratorRangeGeneratorIterator<OverflowBinopOp>>::advance);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<ShuffleWithZeroInput> as Advance<(), (), (), ()>: advance(this: *mut Self) = <ValuesInIteratorRangeGeneratorIterator<ShuffleWithZeroInput>>::advance);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<SwizzleConstants> as Advance<(), (), (), ()>: advance(this: *mut Self) = <ValuesInIteratorRangeGeneratorIterator<SwizzleConstants>>::advance);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<TestCaseData> as Advance<(), (), (), ()>: advance(this: *mut Self) = <ValuesInIteratorRangeGeneratorIterator<TestCaseData>>::advance);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<AddressType> as Advance<(), (), (), ()>: advance(this: *mut Self) = <ValuesInIteratorRangeGeneratorIterator<AddressType>>::advance);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<CompileType> as Advance<(), (), (), ()>: advance(this: *mut Self) = <ValuesInIteratorRangeGeneratorIterator<CompileType>>::advance);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<TrapHandlerStyle> as Advance<(), (), (), ()>: advance(this: *mut Self) = <ValuesInIteratorRangeGeneratorIterator<TrapHandlerStyle>>::advance);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<ValueType> as Advance<(), (), (), ()>: advance(this: *mut Self) = <ValuesInIteratorRangeGeneratorIterator<ValueType>>::advance);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<bool, __bit_iterator<VectorBool, true>> as Clone_<bool>: clone(this: *const Self) -> *mut ParamIteratorInterface<bool> = ValuesInIteratorRangeGeneratorIterator::<bool, __bit_iterator<VectorBool, true>>::clone);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<SharedFlag> as Clone_<SharedFlag>: clone(this: *const Self) -> *mut ParamIteratorInterface<SharedFlag> = <ValuesInIteratorRangeGeneratorIterator<SharedFlag>>::clone);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<MachineRepresentation> as Clone_<MachineRepresentation>: clone(this: *const Self) -> *mut ParamIteratorInterface<MachineRepresentation> = <ValuesInIteratorRangeGeneratorIterator<MachineRepresentation>>::clone);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<MachineType> as Clone_<MachineType>: clone(this: *const Self) -> *mut ParamIteratorInterface<MachineType> = <ValuesInIteratorRangeGeneratorIterator<MachineType>>::clone);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<ParameterType> as Clone_<ParameterType>: clone(this: *const Self) -> *mut ParamIteratorInterface<ParameterType> = <ValuesInIteratorRangeGeneratorIterator<ParameterType>>::clone);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<WriteBarrierKind> as Clone_<WriteBarrierKind>: clone(this: *const Self) -> *mut ParamIteratorInterface<WriteBarrierKind> = <ValuesInIteratorRangeGeneratorIterator<WriteBarrierKind>>::clone);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<TestCaseData> as Clone_<TestCaseData>: clone(this: *const Self) -> *mut ParamIteratorInterface<TestCaseData> = <ValuesInIteratorRangeGeneratorIterator<TestCaseData>>::clone);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<ValueType> as Clone_<ValueType>: clone(this: *const Self) -> *mut ParamIteratorInterface<ValueType> = <ValuesInIteratorRangeGeneratorIterator<ValueType>>::clone);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<bool, __bit_iterator<VectorBool, true>> as Current<bool>: current(this: *const Self) -> *const bool = ValuesInIteratorRangeGeneratorIterator::<bool, __bit_iterator<VectorBool, true>>::current);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<path> as Current<path>: current(this: *const Self) -> *const path = <ValuesInIteratorRangeGeneratorIterator<path>>::current);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<SharedFlag> as Current<SharedFlag>: current(this: *const Self) -> *const SharedFlag = <ValuesInIteratorRangeGeneratorIterator<SharedFlag>>::current);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<FlagAndName> as Current<FlagAndName>: current(this: *const Self) -> *const FlagAndName = <ValuesInIteratorRangeGeneratorIterator<FlagAndName>>::current);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<MachineRepresentation> as Current<MachineRepresentation>: current(this: *const Self) -> *const MachineRepresentation = <ValuesInIteratorRangeGeneratorIterator<MachineRepresentation>>::current);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<MachineType> as Current<MachineType>: current(this: *const Self) -> *const MachineType = <ValuesInIteratorRangeGeneratorIterator<MachineType>>::current);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<MicrotaskQueueTestConfig> as Current<MicrotaskQueueTestConfig>: current(this: *const Self) -> *const MicrotaskQueueTestConfig = <ValuesInIteratorRangeGeneratorIterator<MicrotaskQueueTestConfig>>::current);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<FunctionId> as Current<FunctionId>: current(this: *const Self) -> *const FunctionId = <ValuesInIteratorRangeGeneratorIterator<FunctionId>>::current);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<ParameterType> as Current<ParameterType>: current(this: *const Self) -> *const ParameterType = <ValuesInIteratorRangeGeneratorIterator<ParameterType>>::current);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<ElementAccess> as Current<ElementAccess>: current(this: *const Self) -> *const ElementAccess = <ValuesInIteratorRangeGeneratorIterator<ElementAccess>>::current);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<WriteBarrierKind> as Current<WriteBarrierKind>: current(this: *const Self) -> *const WriteBarrierKind = <ValuesInIteratorRangeGeneratorIterator<WriteBarrierKind>>::current);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<SharedOperator> as Current<SharedOperator>: current(this: *const Self) -> *const SharedOperator = <ValuesInIteratorRangeGeneratorIterator<SharedOperator>>::current);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<js_operator_unittest::SharedOperator> as Current<js_operator_unittest::SharedOperator>: current(this: *const Self) -> *const js_operator_unittest::SharedOperator = <ValuesInIteratorRangeGeneratorIterator<js_operator_unittest::SharedOperator>>::current);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<PureOperator> as Current<PureOperator>: current(this: *const Self) -> *const PureOperator = <ValuesInIteratorRangeGeneratorIterator<PureOperator>>::current);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<BinaryOperation> as Current<BinaryOperation>: current(this: *const Self) -> *const BinaryOperation = <ValuesInIteratorRangeGeneratorIterator<BinaryOperation>>::current);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<LoadWithToInt64Extension> as Current<LoadWithToInt64Extension>: current(this: *const Self) -> *const LoadWithToInt64Extension = <ValuesInIteratorRangeGeneratorIterator<LoadWithToInt64Extension>>::current);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<MachInst2> as Current<MachInst2>: current(this: *const Self) -> *const MachInst2 = <ValuesInIteratorRangeGeneratorIterator<MachInst2>>::current);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<MemoryAccess> as Current<MemoryAccess>: current(this: *const Self) -> *const MemoryAccess = <ValuesInIteratorRangeGeneratorIterator<MemoryAccess>>::current);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<AddOrSub128> as Current<AddOrSub128>: current(this: *const Self) -> *const AddOrSub128 = <ValuesInIteratorRangeGeneratorIterator<AddOrSub128>>::current);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<ArchShuffle> as Current<ArchShuffle>: current(this: *const Self) -> *const ArchShuffle = <ValuesInIteratorRangeGeneratorIterator<ArchShuffle>>::current);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<BoundedLoop> as Current<BoundedLoop>: current(this: *const Self) -> *const BoundedLoop = <ValuesInIteratorRangeGeneratorIterator<BoundedLoop>>::current);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<BoundedPartialLoop> as Current<BoundedPartialLoop>: current(this: *const Self) -> *const BoundedPartialLoop = <ValuesInIteratorRangeGeneratorIterator<BoundedPartialLoop>>::current);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<OverflowBinopOp> as Current<OverflowBinopOp>: current(this: *const Self) -> *const OverflowBinopOp = <ValuesInIteratorRangeGeneratorIterator<OverflowBinopOp>>::current);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<ShuffleWithZeroInput> as Current<ShuffleWithZeroInput>: current(this: *const Self) -> *const ShuffleWithZeroInput = <ValuesInIteratorRangeGeneratorIterator<ShuffleWithZeroInput>>::current);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<SwizzleConstants> as Current<SwizzleConstants>: current(this: *const Self) -> *const SwizzleConstants = <ValuesInIteratorRangeGeneratorIterator<SwizzleConstants>>::current);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<TestCaseData> as Current<TestCaseData>: current(this: *const Self) -> *const TestCaseData = <ValuesInIteratorRangeGeneratorIterator<TestCaseData>>::current);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<AddressType> as Current<AddressType>: current(this: *const Self) -> *const AddressType = <ValuesInIteratorRangeGeneratorIterator<AddressType>>::current);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<CompileType> as Current<CompileType>: current(this: *const Self) -> *const CompileType = <ValuesInIteratorRangeGeneratorIterator<CompileType>>::current);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<TrapHandlerStyle> as Current<TrapHandlerStyle>: current(this: *const Self) -> *const TrapHandlerStyle = <ValuesInIteratorRangeGeneratorIterator<TrapHandlerStyle>>::current);
#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<ValueType> as Current<ValueType>: current(this: *const Self) -> *const ValueType = <ValuesInIteratorRangeGeneratorIterator<ValueType>>::current);

pub trait BaseGenerator<T>: Sized {
    unsafe fn base_generator(this: *const Self) -> *const ParamGeneratorInterface<T>;
}

#[cfg(feature = "unittests")]
rt::forward!(ValuesInIteratorRangeGeneratorIterator<bool, __bit_iterator<VectorBool, true>> as Equals<bool, (), (), (), ()>: equals(this: *const Self, other: *const ParamIteratorInterface<bool>) -> bool = ValuesInIteratorRangeGeneratorIterator::<bool, __bit_iterator<VectorBool, true>>::equals);

impl<T: Copy> Equals<T, (), (), (), ()> for ValuesInIteratorRangeGeneratorIterator<T>
where
    Self: BaseGenerator<T>,
{
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterface<T>) -> bool {
        <ValuesInIteratorRangeGeneratorIterator<T>>::equals(this, other)
    }
}

/// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
///
/// Default parameterized test name generator, returns a string containing the
/// integer test parameter index.
pub unsafe fn default_param_name_2<ParamType: Copy>(ret: *mut string, info: TestParamInfo<ParamType>) {
    to_string_usize(ret, info.index);
}

pub unsafe fn default_param_name<ParamType: Copy>(ret: *mut string, info: *const TestParamInfo<ParamType>) {
    to_string_usize(ret, (*info).index);
}

pub unsafe fn test_not_empty<T: Copy>(p1: impl Fn(*mut string, *const TestParamInfo<T>) + Copy) {}

/// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
///
/// Stores a parameter value and later creates tests parameterized with that
/// value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedTestFactory<TestClass, T> {
    pub base: TestFactoryBase,
    pub parameter: T,
    pub _of: std::marker::PhantomData<TestClass>,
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
    pub _of: std::marker::PhantomData<TestClass>,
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
rt::forward!(ParameterizedTestFactory<BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest, FunctionId> as New<FunctionId>: new(parameter: FunctionId) -> Self = ParameterizedTestFactory::<BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest, FunctionId>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MicrotaskQueueTestBufferGrowthTest, MicrotaskQueueTestConfig> as New<MicrotaskQueueTestConfig>: new(parameter: MicrotaskQueueTestConfig) -> Self = ParameterizedTestFactory::<MicrotaskQueueTestBufferGrowthTest, MicrotaskQueueTestConfig>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MicrotaskQueueTestDetachGlobalChainTest, MicrotaskQueueTestConfig> as New<MicrotaskQueueTestConfig>: new(parameter: MicrotaskQueueTestConfig) -> Self = ParameterizedTestFactory::<MicrotaskQueueTestDetachGlobalChainTest, MicrotaskQueueTestConfig>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MicrotaskQueueTestDetachGlobalEnqueueTest, MicrotaskQueueTestConfig> as New<MicrotaskQueueTestConfig>: new(parameter: MicrotaskQueueTestConfig) -> Self = ParameterizedTestFactory::<MicrotaskQueueTestDetachGlobalEnqueueTest, MicrotaskQueueTestConfig>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MicrotaskQueueTestDetachGlobalHandlerContextTest, MicrotaskQueueTestConfig> as New<MicrotaskQueueTestConfig>: new(parameter: MicrotaskQueueTestConfig) -> Self = ParameterizedTestFactory::<MicrotaskQueueTestDetachGlobalHandlerContextTest, MicrotaskQueueTestConfig>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MicrotaskQueueTestDetachGlobalInactiveHandlerTest, MicrotaskQueueTestConfig> as New<MicrotaskQueueTestConfig>: new(parameter: MicrotaskQueueTestConfig) -> Self = ParameterizedTestFactory::<MicrotaskQueueTestDetachGlobalInactiveHandlerTest, MicrotaskQueueTestConfig>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest, MicrotaskQueueTestConfig> as New<MicrotaskQueueTestConfig>: new(parameter: MicrotaskQueueTestConfig) -> Self = ParameterizedTestFactory::<MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest, MicrotaskQueueTestConfig>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest, MicrotaskQueueTestConfig> as New<MicrotaskQueueTestConfig>: new(parameter: MicrotaskQueueTestConfig) -> Self = ParameterizedTestFactory::<MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest, MicrotaskQueueTestConfig>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest, MicrotaskQueueTestConfig> as New<MicrotaskQueueTestConfig>: new(parameter: MicrotaskQueueTestConfig) -> Self = ParameterizedTestFactory::<MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest, MicrotaskQueueTestConfig>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MicrotaskQueueTestDetachGlobalRunTest, MicrotaskQueueTestConfig> as New<MicrotaskQueueTestConfig>: new(parameter: MicrotaskQueueTestConfig) -> Self = ParameterizedTestFactory::<MicrotaskQueueTestDetachGlobalRunTest, MicrotaskQueueTestConfig>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MicrotaskQueueTestEnqueueAndRunTest, MicrotaskQueueTestConfig> as New<MicrotaskQueueTestConfig>: new(parameter: MicrotaskQueueTestConfig) -> Self = ParameterizedTestFactory::<MicrotaskQueueTestEnqueueAndRunTest, MicrotaskQueueTestConfig>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MicrotaskQueueTestMicrotasksScopeTest, MicrotaskQueueTestConfig> as New<MicrotaskQueueTestConfig>: new(parameter: MicrotaskQueueTestConfig) -> Self = ParameterizedTestFactory::<MicrotaskQueueTestMicrotasksScopeTest, MicrotaskQueueTestConfig>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MicrotaskQueueTestPromiseHandlerContextTest, MicrotaskQueueTestConfig> as New<MicrotaskQueueTestConfig>: new(parameter: MicrotaskQueueTestConfig) -> Self = ParameterizedTestFactory::<MicrotaskQueueTestPromiseHandlerContextTest, MicrotaskQueueTestConfig>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MicrotaskQueueTestSetMicrotasksPolicyTest, MicrotaskQueueTestConfig> as New<MicrotaskQueueTestConfig>: new(parameter: MicrotaskQueueTestConfig) -> Self = ParameterizedTestFactory::<MicrotaskQueueTestSetMicrotasksPolicyTest, MicrotaskQueueTestConfig>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<MicrotaskQueueTestVisitRootTest, MicrotaskQueueTestConfig> as New<MicrotaskQueueTestConfig>: new(parameter: MicrotaskQueueTestConfig) -> Self = ParameterizedTestFactory::<MicrotaskQueueTestVisitRootTest, MicrotaskQueueTestConfig>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<SlotConstraintTestSlotConstraintTest, TupleParameterType> as New<TupleParameterType>: new(parameter: TupleParameterType) -> Self = ParameterizedTestFactory::<SlotConstraintTestSlotConstraintTest, TupleParameterType>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TurboshaftInstructionSelectorChangeInt32ToInt64TestChangeInt32ToInt64WithLoadTest, LoadWithToInt64Extension> as New<LoadWithToInt64Extension>: new(parameter: LoadWithToInt64Extension) -> Self = ParameterizedTestFactory::<TurboshaftInstructionSelectorChangeInt32ToInt64TestChangeInt32ToInt64WithLoadTest, LoadWithToInt64Extension>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128AliasingTest, AddOrSub128> as New<AddOrSub128>: new(parameter: AddOrSub128) -> Self = ParameterizedTestFactory::<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128AliasingTest, AddOrSub128>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128ImmediateTest, AddOrSub128> as New<AddOrSub128>: new(parameter: AddOrSub128) -> Self = ParameterizedTestFactory::<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128ImmediateTest, AddOrSub128>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128UsesSameLoadForBothHalvesTest, AddOrSub128> as New<AddOrSub128>: new(parameter: AddOrSub128) -> Self = ParameterizedTestFactory::<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128UsesSameLoadForBothHalvesTest, AddOrSub128>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithBothMemoryOperandsTest, AddOrSub128> as New<AddOrSub128>: new(parameter: AddOrSub128) -> Self = ParameterizedTestFactory::<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithBothMemoryOperandsTest, AddOrSub128>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithMemoryOperandHighTest, AddOrSub128> as New<AddOrSub128>: new(parameter: AddOrSub128) -> Self = ParameterizedTestFactory::<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128WithMemoryOperandHighTest, AddOrSub128>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128Test, AddOrSub128> as New<AddOrSub128>: new(parameter: AddOrSub128) -> Self = ParameterizedTestFactory::<TurboshaftInstructionSelectorAddSub128TestWord64AddSub128Test, AddOrSub128>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TurboshaftInstructionSelectorPhiTestDoublenessTest, MachineType> as New<MachineType>: new(parameter: MachineType) -> Self = ParameterizedTestFactory::<TurboshaftInstructionSelectorPhiTestDoublenessTest, MachineType>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TurboshaftInstructionSelectorPhiTestReferencenessTest, MachineType> as New<MachineType>: new(parameter: MachineType) -> Self = ParameterizedTestFactory::<TurboshaftInstructionSelectorPhiTestReferencenessTest, MachineType>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TurboshaftInstructionSelectorPhiTestSingleInputTest, MachineType> as New<MachineType>: new(parameter: MachineType) -> Self = ParameterizedTestFactory::<TurboshaftInstructionSelectorPhiTestSingleInputTest, MachineType>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestAtomicInvalidPackedArrayTest, TupleValueTypeSharedFlagSharedFlagTag> as New<TupleValueTypeSharedFlagSharedFlagTag>: new(parameter: TupleValueTypeSharedFlagSharedFlagTag) -> Self = ParameterizedTestFactory::<FunctionBodyDecoderTestAtomicInvalidPackedArrayTest, TupleValueTypeSharedFlagSharedFlagTag>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestAtomicInvalidPackedStructTest, TupleValueTypeSharedFlagSharedFlagTag> as New<TupleValueTypeSharedFlagSharedFlagTag>: new(parameter: TupleValueTypeSharedFlagSharedFlagTag) -> Self = ParameterizedTestFactory::<FunctionBodyDecoderTestAtomicInvalidPackedStructTest, TupleValueTypeSharedFlagSharedFlagTag>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactoryFunctionBodyDecoderTestAtomicInvalidArrayTest as New<tuple<ValueType, bool, SharedFlag>>: new(parameter: tuple<ValueType, bool, SharedFlag>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactoryFunctionBodyDecoderTestAtomicInvalidStructTest as New<tuple<ValueType, bool, SharedFlag>>: new(parameter: tuple<ValueType, bool, SharedFlag>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactoryFunctionBodyDecoderTestAtomicRMWInvalidArrayTest as New<tuple<ValueType, bool, SharedFlag>>: new(parameter: tuple<ValueType, bool, SharedFlag>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactoryFunctionBodyDecoderTestAtomicRMWInvalidStructTest as New<tuple<ValueType, bool, SharedFlag>>: new(parameter: tuple<ValueType, bool, SharedFlag>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory32Test, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = ParameterizedTestFactory::<FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory32Test, AddressType>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory64Test, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = ParameterizedTestFactory::<FunctionBodyDecoderTestOnBothMemoryTypes64BitOffsetOnMemory64Test, AddressType>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestOnBothMemoryTypesAddressTypesTest, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = ParameterizedTestFactory::<FunctionBodyDecoderTestOnBothMemoryTypesAddressTypesTest, AddressType>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestOnBothMemoryTypesCopyDifferentMemTypesTest, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = ParameterizedTestFactory::<FunctionBodyDecoderTestOnBothMemoryTypesCopyDifferentMemTypesTest, AddressType>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestOnBothMemoryTypesMemoryGrowTest, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = ParameterizedTestFactory::<FunctionBodyDecoderTestOnBothMemoryTypesMemoryGrowTest, AddressType>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestOnBothMemoryTypesMemorySizeTest, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = ParameterizedTestFactory::<FunctionBodyDecoderTestOnBothMemoryTypesMemorySizeTest, AddressType>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestTable64Table64CallIndirectTest, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = ParameterizedTestFactory::<FunctionBodyDecoderTestTable64Table64CallIndirectTest, AddressType>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestTable64Table64CopyDifferentTypesTest, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = ParameterizedTestFactory::<FunctionBodyDecoderTestTable64Table64CopyDifferentTypesTest, AddressType>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestTable64Table64CopyTest, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = ParameterizedTestFactory::<FunctionBodyDecoderTestTable64Table64CopyTest, AddressType>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestTable64Table64FillTest, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = ParameterizedTestFactory::<FunctionBodyDecoderTestTable64Table64FillTest, AddressType>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestTable64Table64GetTest, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = ParameterizedTestFactory::<FunctionBodyDecoderTestTable64Table64GetTest, AddressType>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestTable64Table64GrowTest, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = ParameterizedTestFactory::<FunctionBodyDecoderTestTable64Table64GrowTest, AddressType>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestTable64Table64InitTest, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = ParameterizedTestFactory::<FunctionBodyDecoderTestTable64Table64InitTest, AddressType>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestTable64Table64ReturnCallIndirectTest, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = ParameterizedTestFactory::<FunctionBodyDecoderTestTable64Table64ReturnCallIndirectTest, AddressType>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestTable64Table64SetTest, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = ParameterizedTestFactory::<FunctionBodyDecoderTestTable64Table64SetTest, AddressType>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<FunctionBodyDecoderTestTable64Table64SizeTest, AddressType> as New<AddressType>: new(parameter: AddressType) -> Self = ParameterizedTestFactory::<FunctionBodyDecoderTestTable64Table64SizeTest, AddressType>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest, TupleBoolBool> as New<TupleBoolBool>: new(parameter: TupleBoolBool) -> Self = ParameterizedTestFactory::<ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest, TupleBoolBool>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest, TrapHandlerStyle> as New<TrapHandlerStyle>: new(parameter: TrapHandlerStyle) -> Self = ParameterizedTestFactory::<TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest, TrapHandlerStyle>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TrapHandlerTestTestCrashInWasmWrongCrashTypeTest, TrapHandlerStyle> as New<TrapHandlerStyle>: new(parameter: TrapHandlerStyle) -> Self = ParameterizedTestFactory::<TrapHandlerTestTestCrashInWasmWrongCrashTypeTest, TrapHandlerStyle>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TrapHandlerTestTestReleaseHandlerDataTest, TrapHandlerStyle> as New<TrapHandlerStyle>: new(parameter: TrapHandlerStyle) -> Self = ParameterizedTestFactory::<TrapHandlerTestTestReleaseHandlerDataTest, TrapHandlerStyle>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<TrapHandlerTestTestTrapHandlerRecoveryTest, TrapHandlerStyle> as New<TrapHandlerStyle>: new(parameter: TrapHandlerStyle) -> Self = ParameterizedTestFactory::<TrapHandlerTestTestTrapHandlerRecoveryTest, TrapHandlerStyle>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<WasmUseCounterTestMemory64AndRefTypesTest, CompileType> as New<CompileType>: new(parameter: CompileType) -> Self = ParameterizedTestFactory::<WasmUseCounterTestMemory64AndRefTypesTest, CompileType>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<WasmUseCounterTestMemory64Test, CompileType> as New<CompileType>: new(parameter: CompileType) -> Self = ParameterizedTestFactory::<WasmUseCounterTestMemory64Test, CompileType>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<WasmUseCounterTestMemory64TwiceTest, CompileType> as New<CompileType>: new(parameter: CompileType) -> Self = ParameterizedTestFactory::<WasmUseCounterTestMemory64TwiceTest, CompileType>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<WasmUseCounterTestRefTestTest, CompileType> as New<CompileType>: new(parameter: CompileType) -> Self = ParameterizedTestFactory::<WasmUseCounterTestRefTestTest, CompileType>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<WasmUseCounterTestSimpleModuleTest, CompileType> as New<CompileType>: new(parameter: CompileType) -> Self = ParameterizedTestFactory::<WasmUseCounterTestSimpleModuleTest, CompileType>::new);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestFactory<WasmUseCounterTestStructNewTest, CompileType> as New<CompileType>: new(parameter: CompileType) -> Self = ParameterizedTestFactory::<WasmUseCounterTestStructNewTest, CompileType>::new);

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

impl<ParamType: Copy> TestMetaFactoryBase<ParamType> {
    #[inline(always)]
    pub unsafe fn delete<T: Copy>(this: *mut Self) {
        ((**(this as *const *const TestMetaFactoryBaseVtable<ParamType, T>)).delete)(this)
    }

    #[inline(always)]
    pub unsafe fn create_test_factory<T: Copy>(this: *mut Self, parameter: T) -> *mut TestFactoryBase {
        ((**(this as *const *const TestMetaFactoryBaseVtable<ParamType, T>)).create_test_factory)(this, parameter)
    }

    #[inline(always)]
    pub unsafe fn create_test_factory_2<T: Copy>(this: *mut Self, parameter: ParamType) -> *mut TestFactoryBase {
        ((**(this as *const *const TestMetaFactoryBaseVtable<ParamType, T>)).create_test_factory)(
            this,
            rt::same_bytes(parameter),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestMetaFactoryBaseVtable<ParamType, T = ParamType> {
    pub destroy: unsafe fn(*mut TestMetaFactoryBase<ParamType>),
    pub delete: unsafe fn(*mut TestMetaFactoryBase<ParamType>),
    pub create_test_factory: unsafe fn(*mut TestMetaFactoryBase<ParamType>, T) -> *mut TestFactoryBase,
    pub _of: std::marker::PhantomData<ParamType>,
}

pub type TestMetaFactoryBaseVtable_2 = TestMetaFactoryBaseVtable<tuple<ValueType, bool, SharedFlag>, usize>;

impl<ParamType: Copy, T: Copy> Delete<T, (), ()> for TestMetaFactoryBase<ParamType> {
    #[inline(always)]
    unsafe fn delete(this: *mut Self) { TestMetaFactoryBase::<ParamType>::delete::<T>(this) }
}

rt::forward!(TestMetaFactoryBase<i32> as CreateTestFactory<i32>: create_test_factory(this: *mut Self, parameter: i32) -> *mut TestFactoryBase = Self::create_test_factory::<i32>);
rt::forward!(TestMetaFactoryBase<path> as CreateTestFactory<*mut path>: create_test_factory(this: *mut Self, parameter: *mut path) -> *mut TestFactoryBase = Self::create_test_factory::<*mut path>);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactoryBase<TupleMachineRepresentationMachineRepresentation> as CreateTestFactory<TupleMachineRepresentationMachineRepresentation>: create_test_factory(this: *mut Self, parameter: TupleMachineRepresentationMachineRepresentation) -> *mut TestFactoryBase = Self::create_test_factory::<TupleMachineRepresentationMachineRepresentation>);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactoryBase<TupleMachineRepresentationMachineType> as CreateTestFactory<TupleMachineRepresentationMachineType>: create_test_factory(this: *mut Self, parameter: TupleMachineRepresentationMachineType) -> *mut TestFactoryBase = Self::create_test_factory::<TupleMachineRepresentationMachineType>);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactoryBase<FlagAndName> as CreateTestFactory<FlagAndName>: create_test_factory(this: *mut Self, parameter: FlagAndName) -> *mut TestFactoryBase = Self::create_test_factory::<FlagAndName>);
rt::forward!(TestMetaFactoryBase<ElementAccess> as CreateTestFactory<ElementAccess>: create_test_factory(this: *mut Self, parameter: ElementAccess) -> *mut TestFactoryBase = Self::create_test_factory::<ElementAccess>);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactoryBase<SharedOperator> as CreateTestFactory<SharedOperator>: create_test_factory(this: *mut Self, parameter: SharedOperator) -> *mut TestFactoryBase = Self::create_test_factory::<SharedOperator>);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactoryBase<js_operator_unittest::SharedOperator> as CreateTestFactory<js_operator_unittest::SharedOperator>: create_test_factory(this: *mut Self, parameter: js_operator_unittest::SharedOperator) -> *mut TestFactoryBase = Self::create_test_factory::<js_operator_unittest::SharedOperator>);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactoryBase<PureOperator> as CreateTestFactory<PureOperator>: create_test_factory(this: *mut Self, parameter: PureOperator) -> *mut TestFactoryBase = Self::create_test_factory::<PureOperator>);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactoryBase<MemoryAccess> as CreateTestFactory<MemoryAccess>: create_test_factory(this: *mut Self, parameter: MemoryAccess) -> *mut TestFactoryBase = Self::create_test_factory::<MemoryAccess>);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactoryBase<BoundedLoop> as CreateTestFactory<BoundedLoop>: create_test_factory(this: *mut Self, parameter: BoundedLoop) -> *mut TestFactoryBase = Self::create_test_factory::<BoundedLoop>);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactoryBase<OverflowBinopOp> as CreateTestFactory<OverflowBinopOp>: create_test_factory(this: *mut Self, parameter: OverflowBinopOp) -> *mut TestFactoryBase = Self::create_test_factory::<OverflowBinopOp>);
rt::forward!(TestMetaFactoryBase<tuple<ValueType, bool, SharedFlag>> as CreateTestFactory<tuple<ValueType, bool, SharedFlag>>: create_test_factory(this: *mut Self, parameter: tuple<ValueType, bool, SharedFlag>) -> *mut TestFactoryBase = Self::create_test_factory_2::<usize>);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactoryBase<TupleValueTypeSharedFlagSharedFlagTag> as CreateTestFactory<TupleValueTypeSharedFlagSharedFlagTag>: create_test_factory(this: *mut Self, parameter: TupleValueTypeSharedFlagSharedFlagTag) -> *mut TestFactoryBase = Self::create_test_factory_2::<usize>);
rt::forward!(TestMetaFactoryBase<MachineType> as CreateTestFactory<MachineType>: create_test_factory(this: *mut Self, parameter: MachineType) -> *mut TestFactoryBase = Self::create_test_factory_2::<u16>);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactoryBase<MicrotaskQueueTestConfig> as CreateTestFactory<MicrotaskQueueTestConfig>: create_test_factory(this: *mut Self, parameter: MicrotaskQueueTestConfig) -> *mut TestFactoryBase = Self::create_test_factory_2::<u16>);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactoryBase<AddOrSub128> as CreateTestFactory<AddOrSub128>: create_test_factory(this: *mut Self, parameter: AddOrSub128) -> *mut TestFactoryBase = Self::create_test_factory_2::<usize>);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactoryBase<AddressType> as CreateTestFactory<AddressType>: create_test_factory(this: *mut Self, parameter: AddressType) -> *mut TestFactoryBase = TestMetaFactoryBase::<AddressType>::create_test_factory_address_type);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactoryBase<CompileType> as CreateTestFactory<CompileType>: create_test_factory(this: *mut Self, parameter: CompileType) -> *mut TestFactoryBase = TestMetaFactoryBase::<CompileType>::create_test_factory_compile_type);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactoryBase<TrapHandlerStyle> as CreateTestFactory<TrapHandlerStyle>: create_test_factory(this: *mut Self, parameter: TrapHandlerStyle) -> *mut TestFactoryBase = TestMetaFactoryBase::<TrapHandlerStyle>::create_test_factory_trap_handler_style);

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
    pub _of: std::marker::PhantomData<(TestSuite, T)>,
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

impl<TestSuite: Copy, T: Copy> TestMetaFactory<TestSuite, T> {
    #[inline]
    pub unsafe fn create_test_factory(this: *mut Self, parameter: T) -> *mut TestFactoryBase
    where
        ParameterizedTestFactory<TestSuite, T>: New<T>,
    {
        rt::new_at(
            rt::operator_new(size_of::<ParameterizedTestFactory<TestSuite, T>>())
                as *mut ParameterizedTestFactory<TestSuite, T>,
            <ParameterizedTestFactory<TestSuite, T> as New<T>>::new(parameter),
        ) as *mut TestFactoryBase
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestMetaFactoryVtable<TestSuite, T, U = T> {
    pub destroy: unsafe fn(*mut TestMetaFactory<TestSuite, T>),
    pub delete: unsafe fn(*mut TestMetaFactory<TestSuite, T>),
    pub create_test_factory: unsafe fn(*mut TestMetaFactory<TestSuite, T>, U) -> *mut TestFactoryBase,
    pub _of: std::marker::PhantomData<(TestSuite, T)>,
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

#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactory<BytecodeVerifierForbiddenRuntimeFunctionTestBasicTest, FunctionId> as CreateTestFactoryFunctionId<FunctionId>: create_test_factory(this: *mut Self, parameter: FunctionId) -> *mut TestFactoryBase = Self::create_test_factory);

#[cfg(feature = "unittests")]
impl<T: Copy> CreateTestFactoryFunctionId<MicrotaskQueueTestConfig> for TestMetaFactory<T, MicrotaskQueueTestConfig>
where
    ParameterizedTestFactory<T, MicrotaskQueueTestConfig>: New<MicrotaskQueueTestConfig>,
{
    #[inline(always)]
    unsafe fn create_test_factory(this: *mut Self, parameter: MicrotaskQueueTestConfig) -> *mut TestFactoryBase {
        TestMetaFactory::<T, MicrotaskQueueTestConfig>::create_test_factory(this, parameter)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactory<SlotConstraintTestSlotConstraintTest, TupleParameterType> as CreateTestFactoryFunctionId<TupleParameterType>: create_test_factory(this: *mut Self, parameter: TupleParameterType) -> *mut TestFactoryBase = Self::create_test_factory);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactory<TurboshaftInstructionSelectorChangeInt32ToInt64TestChangeInt32ToInt64WithLoadTest, LoadWithToInt64Extension> as CreateTestFactoryFunctionId<LoadWithToInt64Extension>: create_test_factory(this: *mut Self, parameter: LoadWithToInt64Extension) -> *mut TestFactoryBase = Self::create_test_factory);

#[cfg(feature = "unittests")]
impl<T: Copy> CreateTestFactoryFunctionId<AddOrSub128> for TestMetaFactory<T, AddOrSub128>
where
    ParameterizedTestFactory<T, AddOrSub128>: New<AddOrSub128>,
{
    #[inline(always)]
    unsafe fn create_test_factory(this: *mut Self, parameter: AddOrSub128) -> *mut TestFactoryBase {
        TestMetaFactory::<T, AddOrSub128>::create_test_factory(this, parameter)
    }
}

impl<T: Copy> CreateTestFactoryFunctionId<MachineType> for TestMetaFactory<T, MachineType>
where
    ParameterizedTestFactory<T, MachineType>: New<MachineType>,
{
    #[inline(always)]
    unsafe fn create_test_factory(this: *mut Self, parameter: MachineType) -> *mut TestFactoryBase {
        TestMetaFactory::<T, MachineType>::create_test_factory(this, parameter)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CreateTestFactoryFunctionId<TupleValueTypeSharedFlagSharedFlagTag>
    for TestMetaFactory<T, TupleValueTypeSharedFlagSharedFlagTag>
where
    ParameterizedTestFactory<T, TupleValueTypeSharedFlagSharedFlagTag>: New<TupleValueTypeSharedFlagSharedFlagTag>,
{
    #[inline(always)]
    unsafe fn create_test_factory(
        this: *mut Self,
        parameter: TupleValueTypeSharedFlagSharedFlagTag,
    ) -> *mut TestFactoryBase {
        TestMetaFactory::<T, TupleValueTypeSharedFlagSharedFlagTag>::create_test_factory(this, parameter)
    }
}

impl<T: Copy> CreateTestFactoryFunctionId<tuple<ValueType, bool, SharedFlag>>
    for TestMetaFactory<T, tuple<ValueType, bool, SharedFlag>>
where
    ParameterizedTestFactory<T, tuple<ValueType, bool, SharedFlag>>: New<tuple<ValueType, bool, SharedFlag>>,
{
    #[inline(always)]
    unsafe fn create_test_factory(
        this: *mut Self,
        parameter: tuple<ValueType, bool, SharedFlag>,
    ) -> *mut TestFactoryBase {
        TestMetaFactory::<T, tuple<ValueType, bool, SharedFlag>>::create_test_factory(this, parameter)
    }
}

impl<T: Copy> CreateTestFactoryFunctionId<AddressType> for TestMetaFactory<T, AddressType>
where
    ParameterizedTestFactory<T, AddressType>: New<AddressType>,
{
    #[inline(always)]
    unsafe fn create_test_factory(this: *mut Self, parameter: AddressType) -> *mut TestFactoryBase {
        TestMetaFactory::<T, AddressType>::create_test_factory(this, parameter)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactory<ParameterizedMemoryProtectionTestWithSignalHandlingTestSignalHandlerTest, TupleBoolBool> as CreateTestFactoryFunctionId<TupleBoolBool>: create_test_factory(this: *mut Self, parameter: TupleBoolBool) -> *mut TestFactoryBase = Self::create_test_factory);

#[cfg(feature = "unittests")]
impl<T: Copy> CreateTestFactoryFunctionId<TrapHandlerStyle> for TestMetaFactory<T, TrapHandlerStyle>
where
    ParameterizedTestFactory<T, TrapHandlerStyle>: New<TrapHandlerStyle>,
{
    #[inline(always)]
    unsafe fn create_test_factory(this: *mut Self, parameter: TrapHandlerStyle) -> *mut TestFactoryBase {
        TestMetaFactory::<T, TrapHandlerStyle>::create_test_factory(this, parameter)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CreateTestFactoryFunctionId<CompileType> for TestMetaFactory<T, CompileType>
where
    ParameterizedTestFactory<T, CompileType>: New<CompileType>,
{
    #[inline(always)]
    unsafe fn create_test_factory(this: *mut Self, parameter: CompileType) -> *mut TestFactoryBase {
        TestMetaFactory::<T, CompileType>::create_test_factory(this, parameter)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactory<TurboshaftInstructionSelectorChangeUint32ToUint64TestChangeUint32ToUint64Test, BinaryOperation> as CreateTestFactoryFunctionId<BinaryOperation>: create_test_factory(this: *mut Self, parameter: BinaryOperation) -> *mut TestFactoryBase = TestMetaFactory::<TurboshaftInstructionSelectorChangeUint32ToUint64TestChangeUint32ToUint64Test, BinaryOperation>::create_test_factory_turboshaft_instruction_selector_change_uint32_to_uint64_test_change_uint32_to_uint64_test);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactory<TurboshaftInstructionSelectorElidedChangeUint32ToUint64TestParameterTest, MachInst2> as CreateTestFactoryMachInst2<MachInst2>: create_test_factory(this: *mut Self, parameter: MachInst2) -> *mut TestFactoryBase = TestMetaFactory::<TurboshaftInstructionSelectorElidedChangeUint32ToUint64TestParameterTest, MachInst2>::create_test_factory_turboshaft_instruction_selector_elided_change_uint32_to_uint64_test_parameter_test);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactory<TurboshaftInstructionSelectorSIMDArchShuffleTestSIMDArchShuffleTest, ArchShuffle> as CreateTestFactoryMachInst2<ArchShuffle>: create_test_factory(this: *mut Self, parameter: ArchShuffle) -> *mut TestFactoryBase = TestMetaFactory::<TurboshaftInstructionSelectorSIMDArchShuffleTestSIMDArchShuffleTest, ArchShuffle>::create_test_factory_turboshaft_instruction_selector_simd_arch_shuffle_test_simd_arch_shuffle_test);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactory<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTestSIMDShuffleWithZeroInputTestTest, ShuffleWithZeroInput> as CreateTestFactoryMachInst2<ShuffleWithZeroInput>: create_test_factory(this: *mut Self, parameter: ShuffleWithZeroInput) -> *mut TestFactoryBase = TestMetaFactory::<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTestSIMDShuffleWithZeroInputTestTest, ShuffleWithZeroInput>::create_test_factory_turboshaft_instruction_selector_simd_shuffle_with_zero_input_test_simd_shuffle_with_zero_input_test_test);
#[cfg(feature = "unittests")]
rt::forward!(TestMetaFactory<TurboshaftInstructionSelectorSIMDSwizzleConstantTestSimdSwizzleConstantTest, SwizzleConstants> as CreateTestFactoryMachInst2<SwizzleConstants>: create_test_factory(this: *mut Self, parameter: SwizzleConstants) -> *mut TestFactoryBase = TestMetaFactory::<TurboshaftInstructionSelectorSIMDSwizzleConstantTestSimdSwizzleConstantTest, SwizzleConstants>::create_test_factory_turboshaft_instruction_selector_simd_swizzle_constant_test_simd_swizzle_constant_test);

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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const ParameterizedTestSuiteInfoBaseVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    /// Test suite id to verify identity.
    #[inline(always)]
    pub unsafe fn get_test_suite_type_id(this: *const Self) -> *const rt::c_void {
        ((**(this as *const *const ParameterizedTestSuiteInfoBaseVtable)).get_test_suite_type_id)(this)
    }

    /// UnitTest class invokes this method to register tests in this
    /// test suite right before running them in RUN_ALL_TESTS macro.
    /// This method should not be called more than once on any single
    /// instance of a ParameterizedTestSuiteInfoBase derived class.
    #[inline(always)]
    pub unsafe fn register_tests(this: *mut Self) {
        ((**(this as *const *const ParameterizedTestSuiteInfoBaseVtable)).register_tests)(this)
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(PARAMETERIZED_TEST_SUITE_INFO_BASE_VTABLE) } }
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
pub struct ParameterizedTestSuiteInfo<TestSuite, T> {
    pub base: ParameterizedTestSuiteInfoBase,
    pub test_suite_name: string,
    pub code_location: CodeLocation,
    pub tests: vector<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>,
        allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>>,
    >,
    pub instantiations: vector<InstantiationInfo<TestSuite, T>, allocator<InstantiationInfo<TestSuite, T>>>,
    pub _of: std::marker::PhantomData<TestSuite>,
}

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
    pub _of: std::marker::PhantomData<(TestSuite, T)>,
}

impl<TestSuite: Copy, T: Copy> ParameterizedTestSuiteInfoTestInfo<TestSuite, T> {
    #[inline]
    pub unsafe fn new(
        a_test_base_name: *const i8,
        a_test_meta_factory: *mut TestMetaFactoryBase<T>,
        a_code_location: *mut CodeLocation,
    ) -> Self {
        Self {
            test_base_name: string::with_s(a_test_base_name, rt::zeroed!(allocator<i8>)),
            test_meta_factory: unique_ptr::<TestMetaFactoryBase<T>, default_delete<TestMetaFactoryBase<T>>>::with_p(
                a_test_meta_factory,
            ),
            code_location: CodeLocation::new_move(a_code_location),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy<U: Copy>(this: *mut Self) {
        CodeLocation::destroy(&raw mut (*this).code_location);
        unique_ptr::<TestMetaFactoryBase<T>, default_delete<TestMetaFactoryBase<T>>>::destroy::<U, (), ()>(
            &raw mut (*this).test_meta_factory,
        );
        string::destroy(&raw mut (*this).test_base_name);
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
    pub file: *const i8,
    pub line: i32,
    pub _of: std::marker::PhantomData<TestSuite>,
}

impl<TestSuite: Copy, T: Copy> InstantiationInfo<TestSuite, T> {
    #[inline]
    pub unsafe fn new(
        name_in: *mut string,
        generator_in: Option<unsafe fn(*mut ParamGenerator<T>)>,
        name_func_in: Option<unsafe fn(*mut string, *const TestParamInfo<T>)>,
        file_in: *const i8,
        line_in: i32,
    ) -> Self {
        Self {
            name: string::new_move(name_in),
            generator: generator_in,
            name_func: name_func_in,
            file: file_in,
            line: line_in,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            name: string::new_move(&raw mut (*other).name),
            generator: (*other).generator,
            name_func: (*other).name_func,
            file: (*other).file,
            line: (*other).line,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).name); }
}

impl<TestSuite: Copy, T: Copy> ParameterizedTestSuiteInfo<TestSuite, T> {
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
        __shared_ptr_pointer<
            *mut ParameterizedTestSuiteInfoTestInfo<TestSuite, T>,
            shared_ptr_shared_ptr_default_delete<
                ParameterizedTestSuiteInfoTestInfo<TestSuite, T>,
                ParameterizedTestSuiteInfoTestInfo<TestSuite, T>,
            >,
            allocator<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>,
        >: NewWithPCardinalityInterface<
                *mut ParameterizedTestSuiteInfoTestInfo<TestSuite, T>,
                shared_ptr_shared_ptr_default_delete<
                    ParameterizedTestSuiteInfoTestInfo<TestSuite, T>,
                    ParameterizedTestSuiteInfoTestInfo<TestSuite, T>,
                >,
                ParameterizedTestSuiteInfoTestInfo<TestSuite, T>,
            >,
    {
        vector::<
            shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>,
            allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>>,
        >::emplace_back_14::<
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
        >(
            &raw mut (*this).tests,
            &mut rt::new_at(
                rt::operator_new(size_of::<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>())
                    as *mut ParameterizedTestSuiteInfoTestInfo<TestSuite, T>,
                ParameterizedTestSuiteInfoTestInfo::<TestSuite, T>::new(
                    test_base_name,
                    meta_factory,
                    &mut rt::scoped(CodeLocation::new_move(code_location)).0,
                ),
            ),
        );
    }

    /// INSTANTIATE_TEST_SUITE_P macro uses AddGenerator() to record information
    /// about a generator.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn add_test_suite_instantiation(
        this: *mut Self,
        instantiation_name: *mut string,
        mut func: Option<unsafe fn(*mut ParamGenerator<T>)>,
        mut name_func: Option<unsafe fn(*mut string, *const TestParamInfo<T>)>,
        mut file: *const i8,
        mut line: i32,
    ) -> i32
    where
        __split_buffer<InstantiationInfo<TestSuite, T>>: rt::Destroy,
    {
        vector::<InstantiationInfo<TestSuite, T>, allocator<InstantiationInfo<TestSuite, T>>>::emplace_back_ref::<
            *mut string,
            *mut Option<unsafe fn(*mut ParamGenerator<T>)>,
            *mut Option<unsafe fn(*mut string, *const TestParamInfo<T>)>,
            *mut *const i8,
            *mut i32,
            string,
            *mut Option<unsafe fn(*mut ParamGenerator<T>)>,
            Option<unsafe fn(*mut string, *const TestParamInfo<T>)>,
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

    /// UnitTest class invokes this method to register tests in this test suite
    /// right before running tests in RUN_ALL_TESTS macro.
    /// This method should not be called more than once on any single
    /// instance of a ParameterizedTestSuiteInfoBase derived class.
    /// UnitTest has a guard to prevent from calling this method more than once.
    /// register_tests
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn register_tests_5<U: Copy>(this: *mut Self)
    where
        ValuesInIteratorRangeGenerator<T>: Begin<T> + End<T>,
        ValuesInIteratorRangeGeneratorIterator<T>: BaseGenerator<T> + Current<T> + Advance<(), (), (), ()>,
        T: PrintTo,
        Self: GetTestSuiteTypeId_5 + GetTestSuiteName_5,
        TestMetaFactory<U, T>: CreateTestFactoryFunctionId<T>,
    {
        let mut generated_instantiations = false;
        rt::scoped!(string, test_suite_name = string::new());
        rt::scoped!(string, test_name = string::new());
        for test_info in rt::each(
            vector::<
                shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>,
                allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>>,
            >::begin_mut(&raw mut (*this).tests)
            .__i,
            vector::<
                shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>,
                allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>>,
            >::end_mut(&raw mut (*this).tests)
            .__i,
        ) {
            for instantiation in rt::each(
                vector::<InstantiationInfo<TestSuite, T>, allocator<InstantiationInfo<TestSuite, T>>>::begin_mut(
                    &raw mut (*this).instantiations,
                )
                .__i,
                vector::<InstantiationInfo<TestSuite, T>, allocator<InstantiationInfo<TestSuite, T>>>::end_mut(
                    &raw mut (*this).instantiations,
                )
                .__i,
            ) {
                let instantiation_name = &raw const (*instantiation).name;
                let mut generator = rt::room::<ParamGenerator<T>>();
                rt::known((*instantiation).generator)(&raw mut generator);
                let _generator = rt::guard(&raw mut generator);
                let name_func = (*instantiation).name_func;
                let file = (*instantiation).file;
                let line = (*instantiation).line;
                if !string::empty(instantiation_name) {
                    {
                        rt::temp!(t, string);
                        add_copy_copy_str(t.p(), instantiation_name, c"/".as_ptr());
                        string::assign_move(&raw mut test_suite_name, t.live());
                    }
                } else {
                    string::clear(&raw mut test_suite_name);
                }
                string::add_assign(&raw mut test_suite_name, &raw const (*this).test_suite_name);
                let mut i: usize = 0;
                rt::object!(test_param_names = SetStringString::construct());
                {
                    let mut begin = rt::room::<ParamIterator<T>>();
                    ParamGenerator::<T>::begin::<ValuesInIteratorRangeGenerator<T>>(
                        &raw mut begin,
                        &raw const generator,
                    );
                    let _begin = rt::guard(&raw mut begin);
                    let mut end = rt::room::<ParamIterator<T>>();
                    ParamGenerator::<T>::end::<ValuesInIteratorRangeGenerator<T>>(&raw mut end, &raw const generator);
                    let _end = rt::guard(&raw mut end);
                    while ParamIterator::<T>::ne::<ValuesInIteratorRangeGeneratorIterator<T>, (), (), (), ()>(
                        &raw const begin,
                        &raw const end,
                    ) {
                        {
                            let param = ParamIterator::<T>::deref::<ValuesInIteratorRangeGeneratorIterator<T>>(
                                &raw const begin,
                            );
                            generated_instantiations = true;
                            string::clear(&raw mut test_name);
                            let mut param_name = rt::room!(string);
                            rt::known(name_func)(&raw mut param_name, &TestParamInfo::<T>::new(*param, i));
                            let _param_name = rt::guard(&raw mut param_name);
                            if !is_true(Self::is_valid_param_name(&raw const param_name)) {
                                {
                                    rt::temp!(t, GTestLog);
                                    GTestLog::construct(t.p(), GTestLogSeverity::GTEST_FATAL, c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".as_ptr(), 585);
                                    ostream::shl(print_str(ostream::shl_i32(print_str(print_str(print_str(print_string(print_str(print_str(GTestLog::get_stream(t.live()), c"Condition IsValidParamName(param_name) failed. ".as_ptr()), c"Parameterized test name '".as_ptr()), &raw const param_name), c"' is invalid (contains spaces, dashes, or any non-alphanumeric characters other than underscores), in ".as_ptr()), file), c" line ".as_ptr()), line), rt::EMPTY.as_ptr()), Some(endl));
                                }
                            }
                            if !is_true(SetStringString::count_string(test_param_names, &raw const param_name) == 0) {
                                {
                                    rt::temp!(t, GTestLog);
                                    GTestLog::construct(t.p(), GTestLogSeverity::GTEST_FATAL, c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".as_ptr(), 591);
                                    ostream::shl(ostream::shl_i32(print_str(print_str(print_str(print_string(print_str(print_str(GTestLog::get_stream(t.live()), c"Condition test_param_names.count(param_name) == 0 failed. ".as_ptr()), c"Duplicate parameterized test name '".as_ptr()), &raw const param_name), c"', in ".as_ptr()), file), c" line ".as_ptr()), line), Some(endl));
                                }
                            }
                            if !string::empty(&raw const (*(*test_info).arrow()).test_base_name) {
                                string::append_i8(
                                    string::append(
                                        &raw mut test_name,
                                        &raw const (*(*test_info).arrow()).test_base_name,
                                    ),
                                    c"/".as_ptr(),
                                );
                            }
                            string::add_assign(&raw mut test_name, &raw const param_name);
                            SetStringString::insert_string(test_param_names, &raw mut param_name);
                            // No type parameter.
                            {
                                rt::temp!(t, string);
                                rt::temp!(t_2, string);
                                rt::temp!(t_3, CodeLocation);
                                *t.p() = string::new_copy(&raw const test_suite_name);
                                make_and_register_test_info(
                                    t.live(),
                                    string::c_str(&raw const test_name),
                                    /* type_param= */ std::ptr::null::<i8>(),
                                    string::c_str({
                                        print_to_string_3::<T, UniversalTersePrinter, UniversalPrinter>(t_2.p(), param);
                                        t_2.live()
                                    }),
                                    {
                                        *t_3.p() =
                                            CodeLocation::new_copy(&raw const (*(*test_info).arrow()).code_location);
                                        t_3.live()
                                    },
                                    <Self as GetTestSuiteTypeId_5>::get_test_suite_type_id(this),
                                    SuiteApiResolver::<TestSuite>::get_set_up_case_or_suite(file, line),
                                    SuiteApiResolver::<TestSuite>::get_tear_down_case_or_suite(file, line),
                                    <TestMetaFactory<U, T> as CreateTestFactoryFunctionId<T>>::create_test_factory(
                                        (*(*test_info).arrow()).test_meta_factory.arrow() as *mut TestMetaFactory<U, T>,
                                        *param,
                                    ),
                                );
                            }
                            i = i.wrapping_add(1);
                        }
                        ParamIterator::<T>::inc::<ValuesInIteratorRangeGeneratorIterator<T>, (), (), (), ()>(
                            &raw mut begin,
                        );
                    }
                } // for param
            }
        }
        if !generated_instantiations {
            // There are no generaotrs, or they all generate nothing ...
            insert_synthetic_test_case(
                <Self as GetTestSuiteName_5>::get_test_suite_name(this),
                &mut rt::scoped(CodeLocation::new_copy(&raw const (*this).code_location)).0,
                !vector::<
                    shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>,
                    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>>,
                >::empty(&raw const (*this).tests),
            );
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn register_tests(this: *mut Self)
    where
        ValuesInIteratorRangeGenerator<T>: Begin<T> + End<T>,
        ValuesInIteratorRangeGeneratorIterator<T>: BaseGenerator<T> + Current<T> + Advance<(), (), (), ()>,
        *const T: PrintTo,
        Self: GetTestSuiteTypeId + GetTestSuiteName,
    {
        let mut generated_instantiations = false;
        rt::scoped!(string, test_suite_name = string::new());
        rt::scoped!(string, test_name = string::new());
        for test_info in rt::each(
            vector::<
                shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>,
                allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>>,
            >::begin_mut(&raw mut (*this).tests)
            .__i,
            vector::<
                shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>,
                allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>>,
            >::end_mut(&raw mut (*this).tests)
            .__i,
        ) {
            for instantiation in rt::each(
                vector::<InstantiationInfo<TestSuite, T>, allocator<InstantiationInfo<TestSuite, T>>>::begin_mut(
                    &raw mut (*this).instantiations,
                )
                .__i,
                vector::<InstantiationInfo<TestSuite, T>, allocator<InstantiationInfo<TestSuite, T>>>::end_mut(
                    &raw mut (*this).instantiations,
                )
                .__i,
            ) {
                let instantiation_name = &raw const (*instantiation).name;
                let mut generator = rt::room::<ParamGenerator<T>>();
                rt::known((*instantiation).generator)(&raw mut generator);
                let _generator = rt::guard(&raw mut generator);
                let name_func = (*instantiation).name_func;
                let file = (*instantiation).file;
                let line = (*instantiation).line;
                if !string::empty(instantiation_name) {
                    {
                        rt::temp!(t, string);
                        add_copy_copy_str(t.p(), instantiation_name, c"/".as_ptr());
                        string::assign_move(&raw mut test_suite_name, t.live());
                    }
                } else {
                    string::clear(&raw mut test_suite_name);
                }
                string::add_assign(&raw mut test_suite_name, &raw const (*this).test_suite_name);
                let mut i: usize = 0;
                rt::object!(test_param_names = SetStringString::construct());
                {
                    let mut begin = rt::room::<ParamIterator<T>>();
                    ParamGenerator::<T>::begin::<ValuesInIteratorRangeGenerator<T>>(
                        &raw mut begin,
                        &raw const generator,
                    );
                    let _begin = rt::guard(&raw mut begin);
                    let mut end = rt::room::<ParamIterator<T>>();
                    ParamGenerator::<T>::end::<ValuesInIteratorRangeGenerator<T>>(&raw mut end, &raw const generator);
                    let _end = rt::guard(&raw mut end);
                    while ParamIterator::<T>::ne::<ValuesInIteratorRangeGeneratorIterator<T>, (), (), (), ()>(
                        &raw const begin,
                        &raw const end,
                    ) {
                        {
                            let param = ParamIterator::<T>::deref::<ValuesInIteratorRangeGeneratorIterator<T>>(
                                &raw const begin,
                            );
                            generated_instantiations = true;
                            string::clear(&raw mut test_name);
                            let mut param_name = rt::room!(string);
                            rt::known(name_func)(&raw mut param_name, &TestParamInfo::<T>::new_2(param, i));
                            let _param_name = rt::guard(&raw mut param_name);
                            if !is_true(Self::is_valid_param_name(&raw const param_name)) {
                                {
                                    rt::temp!(t, GTestLog);
                                    GTestLog::construct(t.p(), GTestLogSeverity::GTEST_FATAL, c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".as_ptr(), 585);
                                    ostream::shl(print_str(ostream::shl_i32(print_str(print_str(print_str(print_string(print_str(print_str(GTestLog::get_stream(t.live()), c"Condition IsValidParamName(param_name) failed. ".as_ptr()), c"Parameterized test name '".as_ptr()), &raw const param_name), c"' is invalid (contains spaces, dashes, or any non-alphanumeric characters other than underscores), in ".as_ptr()), file), c" line ".as_ptr()), line), rt::EMPTY.as_ptr()), Some(endl));
                                }
                            }
                            if !is_true(SetStringString::count_string(test_param_names, &raw const param_name) == 0) {
                                {
                                    rt::temp!(t, GTestLog);
                                    GTestLog::construct(t.p(), GTestLogSeverity::GTEST_FATAL, c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".as_ptr(), 591);
                                    ostream::shl(ostream::shl_i32(print_str(print_str(print_str(print_string(print_str(print_str(GTestLog::get_stream(t.live()), c"Condition test_param_names.count(param_name) == 0 failed. ".as_ptr()), c"Duplicate parameterized test name '".as_ptr()), &raw const param_name), c"', in ".as_ptr()), file), c" line ".as_ptr()), line), Some(endl));
                                }
                            }
                            if !string::empty(&raw const (*(*test_info).arrow()).test_base_name) {
                                string::append_i8(
                                    string::append(
                                        &raw mut test_name,
                                        &raw const (*(*test_info).arrow()).test_base_name,
                                    ),
                                    c"/".as_ptr(),
                                );
                            }
                            string::add_assign(&raw mut test_name, &raw const param_name);
                            SetStringString::insert_string(test_param_names, &raw mut param_name);
                            // No type parameter.
                            {
                                rt::temp!(t, string);
                                rt::temp!(t_2, string);
                                rt::temp!(t_3, CodeLocation);
                                *t.p() = string::new_copy(&raw const test_suite_name);
                                make_and_register_test_info(
                                    t.live(),
                                    string::c_str(&raw const test_name),
                                    /* type_param= */ std::ptr::null::<i8>(),
                                    string::c_str({
                                        print_to_string::<T, UniversalPrinter>(t_2.p(), param);
                                        t_2.live()
                                    }),
                                    {
                                        *t_3.p() =
                                            CodeLocation::new_copy(&raw const (*(*test_info).arrow()).code_location);
                                        t_3.live()
                                    },
                                    <Self as GetTestSuiteTypeId>::get_test_suite_type_id(this),
                                    SuiteApiResolver::<TestSuite>::get_set_up_case_or_suite(file, line),
                                    SuiteApiResolver::<TestSuite>::get_tear_down_case_or_suite(file, line),
                                    TestMetaFactoryBase::<T>::create_test_factory::<T>(
                                        (*(*test_info).arrow()).test_meta_factory.arrow(),
                                        *param,
                                    ),
                                );
                            }
                            i = i.wrapping_add(1);
                        }
                        ParamIterator::<T>::inc::<ValuesInIteratorRangeGeneratorIterator<T>, (), (), (), ()>(
                            &raw mut begin,
                        );
                    }
                } // for param
            }
        }
        if !generated_instantiations {
            // There are no generaotrs, or they all generate nothing ...
            insert_synthetic_test_case(
                <Self as GetTestSuiteName>::get_test_suite_name(this),
                &mut rt::scoped(CodeLocation::new_copy(&raw const (*this).code_location)).0,
                !vector::<
                    shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>,
                    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>>,
                >::empty(&raw const (*this).tests),
            );
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn register_tests_2<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(this: *mut Self)
    where
        U: Begin<T> + End<T>,
        V: Equals<T, W, X, Y, Z> + Current<T> + Advance<X, Y, Z, W>,
        *mut string: PrintToString<*const T>,
        Self: GetTestSuiteTypeId_2 + GetTestSuiteName_2,
        TestMetaFactoryBase<T>: CreateTestFactory<T>,
    {
        let mut generated_instantiations = false;
        rt::scoped!(string, test_suite_name = string::new());
        rt::scoped!(string, test_name = string::new());
        for test_info in rt::each(
            vector::<
                shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>,
                allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>>,
            >::begin_mut(&raw mut (*this).tests)
            .__i,
            vector::<
                shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>,
                allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>>,
            >::end_mut(&raw mut (*this).tests)
            .__i,
        ) {
            for instantiation in rt::each(
                vector::<InstantiationInfo<TestSuite, T>, allocator<InstantiationInfo<TestSuite, T>>>::begin_mut(
                    &raw mut (*this).instantiations,
                )
                .__i,
                vector::<InstantiationInfo<TestSuite, T>, allocator<InstantiationInfo<TestSuite, T>>>::end_mut(
                    &raw mut (*this).instantiations,
                )
                .__i,
            ) {
                let instantiation_name = &raw const (*instantiation).name;
                let mut generator = rt::room::<ParamGenerator<T>>();
                rt::known((*instantiation).generator)(&raw mut generator);
                let _generator = rt::guard(&raw mut generator);
                let name_func = (*instantiation).name_func;
                let file = (*instantiation).file;
                let line = (*instantiation).line;
                if !string::empty(instantiation_name) {
                    {
                        rt::temp!(t, string);
                        add_copy_copy_str(t.p(), instantiation_name, c"/".as_ptr());
                        string::assign_move(&raw mut test_suite_name, t.live());
                    }
                } else {
                    string::clear(&raw mut test_suite_name);
                }
                string::add_assign(&raw mut test_suite_name, &raw const (*this).test_suite_name);
                let mut i: usize = 0;
                rt::object!(test_param_names = SetStringString::construct());
                {
                    let mut begin = rt::room::<ParamIterator<T>>();
                    ParamGenerator::<T>::begin::<U>(&raw mut begin, &raw const generator);
                    let _begin = rt::guard(&raw mut begin);
                    let mut end = rt::room::<ParamIterator<T>>();
                    ParamGenerator::<T>::end::<U>(&raw mut end, &raw const generator);
                    let _end = rt::guard(&raw mut end);
                    while ParamIterator::<T>::ne::<V, W, X, Y, Z>(&raw const begin, &raw const end) {
                        {
                            let param = ParamIterator::<T>::deref::<V>(&raw const begin);
                            generated_instantiations = true;
                            string::clear(&raw mut test_name);
                            let mut param_name = rt::room!(string);
                            rt::known(name_func)(&raw mut param_name, &TestParamInfo::<T>::new(*param, i));
                            let _param_name = rt::guard(&raw mut param_name);
                            if !is_true(Self::is_valid_param_name(&raw const param_name)) {
                                {
                                    rt::temp!(t, GTestLog);
                                    GTestLog::construct(t.p(), GTestLogSeverity::GTEST_FATAL, c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".as_ptr(), 585);
                                    ostream::shl(print_str(ostream::shl_i32(print_str(print_str(print_str(print_string(print_str(print_str(GTestLog::get_stream(t.live()), c"Condition IsValidParamName(param_name) failed. ".as_ptr()), c"Parameterized test name '".as_ptr()), &raw const param_name), c"' is invalid (contains spaces, dashes, or any non-alphanumeric characters other than underscores), in ".as_ptr()), file), c" line ".as_ptr()), line), rt::EMPTY.as_ptr()), Some(endl));
                                }
                            }
                            if !is_true(SetStringString::count_string(test_param_names, &raw const param_name) == 0) {
                                {
                                    rt::temp!(t, GTestLog);
                                    GTestLog::construct(t.p(), GTestLogSeverity::GTEST_FATAL, c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".as_ptr(), 591);
                                    ostream::shl(ostream::shl_i32(print_str(print_str(print_str(print_string(print_str(print_str(GTestLog::get_stream(t.live()), c"Condition test_param_names.count(param_name) == 0 failed. ".as_ptr()), c"Duplicate parameterized test name '".as_ptr()), &raw const param_name), c"', in ".as_ptr()), file), c" line ".as_ptr()), line), Some(endl));
                                }
                            }
                            if !string::empty(&raw const (*(*test_info).arrow()).test_base_name) {
                                string::append_i8(
                                    string::append(
                                        &raw mut test_name,
                                        &raw const (*(*test_info).arrow()).test_base_name,
                                    ),
                                    c"/".as_ptr(),
                                );
                            }
                            string::add_assign(&raw mut test_name, &raw const param_name);
                            SetStringString::insert_string(test_param_names, &raw mut param_name);
                            // No type parameter.
                            {
                                rt::temp!(t, string);
                                rt::temp!(t_2, string);
                                rt::temp!(t_3, CodeLocation);
                                *t.p() = string::new_copy(&raw const test_suite_name);
                                make_and_register_test_info(
                                    t.live(),
                                    string::c_str(&raw const test_name),
                                    /* type_param= */ std::ptr::null::<i8>(),
                                    string::c_str({
                                        <*mut string as PrintToString<*const T>>::print_to_string(t_2.p(), param);
                                        t_2.live()
                                    }),
                                    {
                                        *t_3.p() =
                                            CodeLocation::new_copy(&raw const (*(*test_info).arrow()).code_location);
                                        t_3.live()
                                    },
                                    <Self as GetTestSuiteTypeId_2>::get_test_suite_type_id(this),
                                    SuiteApiResolver::<TestSuite>::get_set_up_case_or_suite(file, line),
                                    SuiteApiResolver::<TestSuite>::get_tear_down_case_or_suite(file, line),
                                    <TestMetaFactoryBase<T> as CreateTestFactory<T>>::create_test_factory(
                                        (*(*test_info).arrow()).test_meta_factory.arrow(),
                                        *param,
                                    ),
                                );
                            }
                            i = i.wrapping_add(1);
                        }
                        ParamIterator::<T>::inc::<V, X, Y, Z, W>(&raw mut begin);
                    }
                } // for param
            }
        }
        if !generated_instantiations {
            // There are no generaotrs, or they all generate nothing ...
            insert_synthetic_test_case(
                <Self as GetTestSuiteName_2>::get_test_suite_name(this),
                &mut rt::scoped(CodeLocation::new_copy(&raw const (*this).code_location)).0,
                !vector::<
                    shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>,
                    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>>,
                >::empty(&raw const (*this).tests),
            );
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn register_tests_3(this: *mut Self)
    where
        ValuesInIteratorRangeGenerator<T>: Begin<T> + End<T>,
        ValuesInIteratorRangeGeneratorIterator<T>: BaseGenerator<T> + Current<T> + Advance<(), (), (), ()>,
        T: PrintTo,
        Self: GetTestSuiteTypeId_3 + GetTestSuiteName_3,
        TestMetaFactoryBase<T>: CreateTestFactory<T>,
    {
        let mut generated_instantiations = false;
        rt::scoped!(string, test_suite_name = string::new());
        rt::scoped!(string, test_name = string::new());
        for test_info in rt::each(
            vector::<
                shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>,
                allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>>,
            >::begin_mut(&raw mut (*this).tests)
            .__i,
            vector::<
                shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>,
                allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>>,
            >::end_mut(&raw mut (*this).tests)
            .__i,
        ) {
            for instantiation in rt::each(
                vector::<InstantiationInfo<TestSuite, T>, allocator<InstantiationInfo<TestSuite, T>>>::begin_mut(
                    &raw mut (*this).instantiations,
                )
                .__i,
                vector::<InstantiationInfo<TestSuite, T>, allocator<InstantiationInfo<TestSuite, T>>>::end_mut(
                    &raw mut (*this).instantiations,
                )
                .__i,
            ) {
                let instantiation_name = &raw const (*instantiation).name;
                let mut generator = rt::room::<ParamGenerator<T>>();
                rt::known((*instantiation).generator)(&raw mut generator);
                let _generator = rt::guard(&raw mut generator);
                let name_func = (*instantiation).name_func;
                let file = (*instantiation).file;
                let line = (*instantiation).line;
                if !string::empty(instantiation_name) {
                    {
                        rt::temp!(t, string);
                        add_copy_copy_str(t.p(), instantiation_name, c"/".as_ptr());
                        string::assign_move(&raw mut test_suite_name, t.live());
                    }
                } else {
                    string::clear(&raw mut test_suite_name);
                }
                string::add_assign(&raw mut test_suite_name, &raw const (*this).test_suite_name);
                let mut i: usize = 0;
                rt::object!(test_param_names = SetStringString::construct());
                {
                    let mut begin = rt::room::<ParamIterator<T>>();
                    ParamGenerator::<T>::begin::<ValuesInIteratorRangeGenerator<T>>(
                        &raw mut begin,
                        &raw const generator,
                    );
                    let _begin = rt::guard(&raw mut begin);
                    let mut end = rt::room::<ParamIterator<T>>();
                    ParamGenerator::<T>::end::<ValuesInIteratorRangeGenerator<T>>(&raw mut end, &raw const generator);
                    let _end = rt::guard(&raw mut end);
                    while ParamIterator::<T>::ne::<ValuesInIteratorRangeGeneratorIterator<T>, (), (), (), ()>(
                        &raw const begin,
                        &raw const end,
                    ) {
                        {
                            let param = ParamIterator::<T>::deref::<ValuesInIteratorRangeGeneratorIterator<T>>(
                                &raw const begin,
                            );
                            generated_instantiations = true;
                            string::clear(&raw mut test_name);
                            let mut param_name = rt::room!(string);
                            rt::known(name_func)(&raw mut param_name, &TestParamInfo::<T>::new(*param, i));
                            let _param_name = rt::guard(&raw mut param_name);
                            if !is_true(Self::is_valid_param_name(&raw const param_name)) {
                                {
                                    rt::temp!(t, GTestLog);
                                    GTestLog::construct(t.p(), GTestLogSeverity::GTEST_FATAL, c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".as_ptr(), 585);
                                    ostream::shl(print_str(ostream::shl_i32(print_str(print_str(print_str(print_string(print_str(print_str(GTestLog::get_stream(t.live()), c"Condition IsValidParamName(param_name) failed. ".as_ptr()), c"Parameterized test name '".as_ptr()), &raw const param_name), c"' is invalid (contains spaces, dashes, or any non-alphanumeric characters other than underscores), in ".as_ptr()), file), c" line ".as_ptr()), line), rt::EMPTY.as_ptr()), Some(endl));
                                }
                            }
                            if !is_true(SetStringString::count_string(test_param_names, &raw const param_name) == 0) {
                                {
                                    rt::temp!(t, GTestLog);
                                    GTestLog::construct(t.p(), GTestLogSeverity::GTEST_FATAL, c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".as_ptr(), 591);
                                    ostream::shl(ostream::shl_i32(print_str(print_str(print_str(print_string(print_str(print_str(GTestLog::get_stream(t.live()), c"Condition test_param_names.count(param_name) == 0 failed. ".as_ptr()), c"Duplicate parameterized test name '".as_ptr()), &raw const param_name), c"', in ".as_ptr()), file), c" line ".as_ptr()), line), Some(endl));
                                }
                            }
                            if !string::empty(&raw const (*(*test_info).arrow()).test_base_name) {
                                string::append_i8(
                                    string::append(
                                        &raw mut test_name,
                                        &raw const (*(*test_info).arrow()).test_base_name,
                                    ),
                                    c"/".as_ptr(),
                                );
                            }
                            string::add_assign(&raw mut test_name, &raw const param_name);
                            SetStringString::insert_string(test_param_names, &raw mut param_name);
                            // No type parameter.
                            {
                                rt::temp!(t, string);
                                rt::temp!(t_2, string);
                                rt::temp!(t_3, CodeLocation);
                                *t.p() = string::new_copy(&raw const test_suite_name);
                                make_and_register_test_info(
                                    t.live(),
                                    string::c_str(&raw const test_name),
                                    /* type_param= */ std::ptr::null::<i8>(),
                                    string::c_str({
                                        print_to_string_3::<T, UniversalTersePrinter, UniversalPrinter>(t_2.p(), param);
                                        t_2.live()
                                    }),
                                    {
                                        *t_3.p() =
                                            CodeLocation::new_copy(&raw const (*(*test_info).arrow()).code_location);
                                        t_3.live()
                                    },
                                    <Self as GetTestSuiteTypeId_3>::get_test_suite_type_id(this),
                                    SuiteApiResolver::<TestSuite>::get_set_up_case_or_suite(file, line),
                                    SuiteApiResolver::<TestSuite>::get_tear_down_case_or_suite(file, line),
                                    <TestMetaFactoryBase<T> as CreateTestFactory<T>>::create_test_factory(
                                        (*(*test_info).arrow()).test_meta_factory.arrow(),
                                        *param,
                                    ),
                                );
                            }
                            i = i.wrapping_add(1);
                        }
                        ParamIterator::<T>::inc::<ValuesInIteratorRangeGeneratorIterator<T>, (), (), (), ()>(
                            &raw mut begin,
                        );
                    }
                } // for param
            }
        }
        if !generated_instantiations {
            // There are no generaotrs, or they all generate nothing ...
            insert_synthetic_test_case(
                <Self as GetTestSuiteName_3>::get_test_suite_name(this),
                &mut rt::scoped(CodeLocation::new_copy(&raw const (*this).code_location)).0,
                !vector::<
                    shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>,
                    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TestSuite, T>>>,
                >::empty(&raw const (*this).tests),
            );
        }
    }

    #[inline]
    pub unsafe fn is_valid_param_name(name: *const string) -> bool {
        // Check for empty string
        if string::empty(name) {
            return false;
        }
        // Check for invalid characters
        for index in 0..string::size(name) {
            if !is_al_num(*string::index(name, index)) && *string::index(name, index) as u8 != b'_' {
                return false;
            }
        }
        true
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorTestWithParam<T>, T> {
    #[inline]
    pub unsafe fn register_tests_4<U: Copy>(this: *mut Self)
    where
        ValuesInIteratorRangeGenerator<T>: Begin<T> + End<T>,
        ValuesInIteratorRangeGeneratorIterator<T>: BaseGenerator<T> + Current<T> + Advance<(), (), (), ()>,
        Self: GetTestSuiteTypeId_4 + GetTestSuiteName_4,
        TestMetaFactory<U, T>: CreateTestFactoryMachInst2<T>,
    {
        let mut generated_instantiations = false;
        rt::scoped!(string, test_suite_name = string::new());
        rt::scoped!(string, test_name = string::new());
        for test_info in rt::each(
            vector::<
                shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorTestWithParam<T>, T>>,
                allocator<
                    shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorTestWithParam<T>, T>>,
                >,
            >::begin_mut(&raw mut (*this).tests)
            .__i,
            vector::<
                shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorTestWithParam<T>, T>>,
                allocator<
                    shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorTestWithParam<T>, T>>,
                >,
            >::end_mut(&raw mut (*this).tests)
            .__i,
        ) {
            for instantiation in rt::each(
                vector::<
                    InstantiationInfo<TurboshaftInstructionSelectorTestWithParam<T>, T>,
                    allocator<InstantiationInfo<TurboshaftInstructionSelectorTestWithParam<T>, T>>,
                >::begin_mut(&raw mut (*this).instantiations)
                .__i,
                vector::<
                    InstantiationInfo<TurboshaftInstructionSelectorTestWithParam<T>, T>,
                    allocator<InstantiationInfo<TurboshaftInstructionSelectorTestWithParam<T>, T>>,
                >::end_mut(&raw mut (*this).instantiations)
                .__i,
            ) {
                let instantiation_name = &raw const (*instantiation).name;
                let mut generator = rt::room::<ParamGenerator<T>>();
                rt::known((*instantiation).generator)(&raw mut generator);
                let _generator = rt::guard(&raw mut generator);
                let name_func = (*instantiation).name_func;
                let file = (*instantiation).file;
                let line = (*instantiation).line;
                if !string::empty(instantiation_name) {
                    {
                        rt::temp!(t, string);
                        add_copy_copy_str(t.p(), instantiation_name, c"/".as_ptr());
                        string::assign_move(&raw mut test_suite_name, t.live());
                    }
                } else {
                    string::clear(&raw mut test_suite_name);
                }
                string::add_assign(&raw mut test_suite_name, &raw const (*this).test_suite_name);
                let mut i: usize = 0;
                rt::object!(test_param_names = SetStringString::construct());
                {
                    let mut begin = rt::room::<ParamIterator<T>>();
                    ParamGenerator::<T>::begin::<ValuesInIteratorRangeGenerator<T>>(
                        &raw mut begin,
                        &raw const generator,
                    );
                    let _begin = rt::guard(&raw mut begin);
                    let mut end = rt::room::<ParamIterator<T>>();
                    ParamGenerator::<T>::end::<ValuesInIteratorRangeGenerator<T>>(&raw mut end, &raw const generator);
                    let _end = rt::guard(&raw mut end);
                    while ParamIterator::<T>::ne::<ValuesInIteratorRangeGeneratorIterator<T>, (), (), (), ()>(
                        &raw const begin,
                        &raw const end,
                    ) {
                        {
                            let param = ParamIterator::<T>::deref::<ValuesInIteratorRangeGeneratorIterator<T>>(
                                &raw const begin,
                            );
                            generated_instantiations = true;
                            string::clear(&raw mut test_name);
                            let mut param_name = rt::room!(string);
                            rt::known(name_func)(&raw mut param_name, &TestParamInfo::<T>::new_2(param, i));
                            let _param_name = rt::guard(&raw mut param_name);
                            if !is_true(Self::is_valid_param_name(&raw const param_name)) {
                                {
                                    rt::temp!(t, GTestLog);
                                    GTestLog::construct(t.p(), GTestLogSeverity::GTEST_FATAL, c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".as_ptr(), 585);
                                    ostream::shl(print_str(ostream::shl_i32(print_str(print_str(print_str(print_string(print_str(print_str(GTestLog::get_stream(t.live()), c"Condition IsValidParamName(param_name) failed. ".as_ptr()), c"Parameterized test name '".as_ptr()), &raw const param_name), c"' is invalid (contains spaces, dashes, or any non-alphanumeric characters other than underscores), in ".as_ptr()), file), c" line ".as_ptr()), line), rt::EMPTY.as_ptr()), Some(endl));
                                }
                            }
                            if !is_true(SetStringString::count_string(test_param_names, &raw const param_name) == 0) {
                                {
                                    rt::temp!(t, GTestLog);
                                    GTestLog::construct(t.p(), GTestLogSeverity::GTEST_FATAL, c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".as_ptr(), 591);
                                    ostream::shl(ostream::shl_i32(print_str(print_str(print_str(print_string(print_str(print_str(GTestLog::get_stream(t.live()), c"Condition test_param_names.count(param_name) == 0 failed. ".as_ptr()), c"Duplicate parameterized test name '".as_ptr()), &raw const param_name), c"', in ".as_ptr()), file), c" line ".as_ptr()), line), Some(endl));
                                }
                            }
                            if !string::empty(&raw const (*(*test_info).arrow()).test_base_name) {
                                string::append_i8(
                                    string::append(
                                        &raw mut test_name,
                                        &raw const (*(*test_info).arrow()).test_base_name,
                                    ),
                                    c"/".as_ptr(),
                                );
                            }
                            string::add_assign(&raw mut test_name, &raw const param_name);
                            SetStringString::insert_string(test_param_names, &raw mut param_name);
                            // No type parameter.
                            {
                                rt::temp!(t, string);
                                rt::temp!(t_2, string);
                                rt::temp!(t_3, CodeLocation);
                                *t.p() = string::new_copy(&raw const test_suite_name);
                                make_and_register_test_info(t.live(), string::c_str(&raw const test_name), /* type_param= */ std::ptr::null::<i8>(), string::c_str({
                                    print_to_string_4::<T>(t_2.p(), param);
                                    t_2.live()
                                }), {
                                    *t_3.p() = CodeLocation::new_copy(&raw const (*(*test_info).arrow()).code_location);
                                    t_3.live()
                                }, <Self as GetTestSuiteTypeId_4>::get_test_suite_type_id(this), SuiteApiResolver::<TurboshaftInstructionSelectorTestWithParam<T>>::get_set_up_case_or_suite(file, line), SuiteApiResolver::<TurboshaftInstructionSelectorTestWithParam<T>>::get_tear_down_case_or_suite(file, line), <TestMetaFactory<U, T> as CreateTestFactoryMachInst2<T>>::create_test_factory((*(*test_info).arrow()).test_meta_factory.arrow() as *mut TestMetaFactory<U, T>, *param));
                            }
                            i = i.wrapping_add(1);
                        }
                        ParamIterator::<T>::inc::<ValuesInIteratorRangeGeneratorIterator<T>, (), (), (), ()>(
                            &raw mut begin,
                        );
                    }
                } // for param
            }
        }
        if !generated_instantiations {
            // There are no generaotrs, or they all generate nothing ...
            insert_synthetic_test_case(
                <Self as GetTestSuiteName_4>::get_test_suite_name(this),
                &mut rt::scoped(CodeLocation::new_copy(&raw const (*this).code_location)).0,
                !vector::<
                    shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorTestWithParam<T>, T>>,
                    allocator<
                        shared_ptr<
                            ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorTestWithParam<T>, T>,
                        >,
                    >,
                >::empty(&raw const (*this).tests),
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
    pub _of: std::marker::PhantomData<TestSuite>,
}

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoVtableFunctionBodyDecoderTestAtomicInvalid =
    ParameterizedTestSuiteInfoVtable<FunctionBodyDecoderTestAtomicInvalid, tuple<ValueType, bool, SharedFlag>>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoVtableFunctionBodyDecoderTestAtomicRMWInvalid =
    ParameterizedTestSuiteInfoVtable<FunctionBodyDecoderTestAtomicRMWInvalid, tuple<ValueType, bool, SharedFlag>>;

#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId> as GetTestSuiteName_5: get_test_suite_name(this: *const Self) -> *const string = ParameterizedTestSuiteInfo::<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>::get_test_suite_name);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<CommonSharedOperatorTest, SharedOperator> as GetTestSuiteName: get_test_suite_name(this: *const Self) -> *const string = ParameterizedTestSuiteInfo::<CommonSharedOperatorTest, SharedOperator>::get_test_suite_name);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator> as GetTestSuiteName: get_test_suite_name(this: *const Self) -> *const string = ParameterizedTestSuiteInfo::<JSSharedOperatorTest, js_operator_unittest::SharedOperator>::get_test_suite_name);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType> as GetTestSuiteName_2: get_test_suite_name(this: *const Self) -> *const string = ParameterizedTestSuiteInfo::<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>::get_test_suite_name);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<MachineStoreOperatorTest, TupleMachineRepresentationMachineRepresentation> as GetTestSuiteName_2: get_test_suite_name(this: *const Self) -> *const string = ParameterizedTestSuiteInfo::<MachineStoreOperatorTest, TupleMachineRepresentationMachineRepresentation>::get_test_suite_name);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<SimplifiedElementAccessOperatorTest, ElementAccess> as GetTestSuiteName: get_test_suite_name(this: *const Self) -> *const string = ParameterizedTestSuiteInfo::<SimplifiedElementAccessOperatorTest, ElementAccess>::get_test_suite_name);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<SimplifiedPureOperatorTest, PureOperator> as GetTestSuiteName: get_test_suite_name(this: *const Self) -> *const string = ParameterizedTestSuiteInfo::<SimplifiedPureOperatorTest, PureOperator>::get_test_suite_name);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop> as GetTestSuiteName: get_test_suite_name(this: *const Self) -> *const string = ParameterizedTestSuiteInfo::<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>::get_test_suite_name);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType> as GetTestSuiteName_3: get_test_suite_name(this: *const Self) -> *const string = ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType>::get_test_suite_name);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation> as GetTestSuiteName_5: get_test_suite_name(this: *const Self) -> *const string = ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>::get_test_suite_name);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorChangeInt32ToInt64Test, LoadWithToInt64Extension> as GetTestSuiteName_5: get_test_suite_name(this: *const Self) -> *const string = ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorChangeInt32ToInt64Test, LoadWithToInt64Extension>::get_test_suite_name);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2> as GetTestSuiteName_4: get_test_suite_name(this: *const Self) -> *const string = ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>::get_test_suite_name);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess> as GetTestSuiteName_3: get_test_suite_name(this: *const Self) -> *const string = ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>::get_test_suite_name);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128> as GetTestSuiteName_2: get_test_suite_name(this: *const Self) -> *const string = ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>::get_test_suite_name);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle> as GetTestSuiteName_4: get_test_suite_name(this: *const Self) -> *const string = ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>::get_test_suite_name);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp> as GetTestSuiteName: get_test_suite_name(this: *const Self) -> *const string = ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>::get_test_suite_name);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest, ShuffleWithZeroInput> as GetTestSuiteName_4: get_test_suite_name(this: *const Self) -> *const string = ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest, ShuffleWithZeroInput>::get_test_suite_name);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants> as GetTestSuiteName_4: get_test_suite_name(this: *const Self) -> *const string = ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>::get_test_suite_name);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfoFunctionBodyDecoderTestAtomicInvalid as GetTestSuiteName_2: get_test_suite_name(this: *const Self) -> *const string = Self::get_test_suite_name);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<FunctionBodyDecoderTestAtomicInvalidPacked, TupleValueTypeSharedFlagSharedFlagTag> as GetTestSuiteName_2: get_test_suite_name(this: *const Self) -> *const string = ParameterizedTestSuiteInfo::<FunctionBodyDecoderTestAtomicInvalidPacked, TupleValueTypeSharedFlagSharedFlagTag>::get_test_suite_name);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfoFunctionBodyDecoderTestAtomicRMWInvalid as GetTestSuiteName_2: get_test_suite_name(this: *const Self) -> *const string = Self::get_test_suite_name);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType> as GetTestSuiteName_3: get_test_suite_name(this: *const Self) -> *const string = ParameterizedTestSuiteInfo::<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>::get_test_suite_name);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<FunctionBodyDecoderTestTable64, AddressType> as GetTestSuiteName_3: get_test_suite_name(this: *const Self) -> *const string = ParameterizedTestSuiteInfo::<FunctionBodyDecoderTestTable64, AddressType>::get_test_suite_name);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TrapHandlerTest, TrapHandlerStyle> as GetTestSuiteName_3: get_test_suite_name(this: *const Self) -> *const string = ParameterizedTestSuiteInfo::<TrapHandlerTest, TrapHandlerStyle>::get_test_suite_name);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<WasmUseCounterTest, CompileType> as GetTestSuiteName_3: get_test_suite_name(this: *const Self) -> *const string = ParameterizedTestSuiteInfo::<WasmUseCounterTest, CompileType>::get_test_suite_name);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId> as GetTestSuiteTypeId_5: get_test_suite_type_id(this: *const Self) -> *const rt::c_void = ParameterizedTestSuiteInfo::<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<CommonSharedOperatorTest, SharedOperator> as GetTestSuiteTypeId: get_test_suite_type_id(this: *const Self) -> *const rt::c_void = ParameterizedTestSuiteInfo::<CommonSharedOperatorTest, SharedOperator>::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator> as GetTestSuiteTypeId: get_test_suite_type_id(this: *const Self) -> *const rt::c_void = ParameterizedTestSuiteInfo::<JSSharedOperatorTest, js_operator_unittest::SharedOperator>::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType> as GetTestSuiteTypeId_2: get_test_suite_type_id(this: *const Self) -> *const rt::c_void = ParameterizedTestSuiteInfo::<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<MachineStoreOperatorTest, TupleMachineRepresentationMachineRepresentation> as GetTestSuiteTypeId_2: get_test_suite_type_id(this: *const Self) -> *const rt::c_void = ParameterizedTestSuiteInfo::<MachineStoreOperatorTest, TupleMachineRepresentationMachineRepresentation>::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<SimplifiedElementAccessOperatorTest, ElementAccess> as GetTestSuiteTypeId: get_test_suite_type_id(this: *const Self) -> *const rt::c_void = ParameterizedTestSuiteInfo::<SimplifiedElementAccessOperatorTest, ElementAccess>::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<SimplifiedPureOperatorTest, PureOperator> as GetTestSuiteTypeId: get_test_suite_type_id(this: *const Self) -> *const rt::c_void = ParameterizedTestSuiteInfo::<SimplifiedPureOperatorTest, PureOperator>::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop> as GetTestSuiteTypeId: get_test_suite_type_id(this: *const Self) -> *const rt::c_void = ParameterizedTestSuiteInfo::<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType> as GetTestSuiteTypeId_3: get_test_suite_type_id(this: *const Self) -> *const rt::c_void = ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType>::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation> as GetTestSuiteTypeId_5: get_test_suite_type_id(this: *const Self) -> *const rt::c_void = ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorChangeInt32ToInt64Test, LoadWithToInt64Extension> as GetTestSuiteTypeId_5: get_test_suite_type_id(this: *const Self) -> *const rt::c_void = ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorChangeInt32ToInt64Test, LoadWithToInt64Extension>::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2> as GetTestSuiteTypeId_4: get_test_suite_type_id(this: *const Self) -> *const rt::c_void = ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess> as GetTestSuiteTypeId_3: get_test_suite_type_id(this: *const Self) -> *const rt::c_void = ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128> as GetTestSuiteTypeId_2: get_test_suite_type_id(this: *const Self) -> *const rt::c_void = ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle> as GetTestSuiteTypeId_4: get_test_suite_type_id(this: *const Self) -> *const rt::c_void = ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp> as GetTestSuiteTypeId: get_test_suite_type_id(this: *const Self) -> *const rt::c_void = ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest, ShuffleWithZeroInput> as GetTestSuiteTypeId_4: get_test_suite_type_id(this: *const Self) -> *const rt::c_void = ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest, ShuffleWithZeroInput>::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants> as GetTestSuiteTypeId_4: get_test_suite_type_id(this: *const Self) -> *const rt::c_void = ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfoFunctionBodyDecoderTestAtomicInvalid as GetTestSuiteTypeId_2: get_test_suite_type_id(this: *const Self) -> *const rt::c_void = Self::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<FunctionBodyDecoderTestAtomicInvalidPacked, TupleValueTypeSharedFlagSharedFlagTag> as GetTestSuiteTypeId_2: get_test_suite_type_id(this: *const Self) -> *const rt::c_void = ParameterizedTestSuiteInfo::<FunctionBodyDecoderTestAtomicInvalidPacked, TupleValueTypeSharedFlagSharedFlagTag>::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfoFunctionBodyDecoderTestAtomicRMWInvalid as GetTestSuiteTypeId_2: get_test_suite_type_id(this: *const Self) -> *const rt::c_void = Self::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType> as GetTestSuiteTypeId_3: get_test_suite_type_id(this: *const Self) -> *const rt::c_void = ParameterizedTestSuiteInfo::<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<FunctionBodyDecoderTestTable64, AddressType> as GetTestSuiteTypeId_3: get_test_suite_type_id(this: *const Self) -> *const rt::c_void = ParameterizedTestSuiteInfo::<FunctionBodyDecoderTestTable64, AddressType>::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<TrapHandlerTest, TrapHandlerStyle> as GetTestSuiteTypeId_3: get_test_suite_type_id(this: *const Self) -> *const rt::c_void = ParameterizedTestSuiteInfo::<TrapHandlerTest, TrapHandlerStyle>::get_test_suite_type_id);
#[cfg(feature = "unittests")]
rt::forward!(ParameterizedTestSuiteInfo<WasmUseCounterTest, CompileType> as GetTestSuiteTypeId_3: get_test_suite_type_id(this: *const Self) -> *const rt::c_void = ParameterizedTestSuiteInfo::<WasmUseCounterTest, CompileType>::get_test_suite_type_id);

pub trait CreateTestFactory<T>: Sized {
    unsafe fn create_test_factory(this: *mut Self, parameter: T) -> *mut TestFactoryBase;
}

pub trait CreateTestFactoryFunctionId<T>: Sized {
    unsafe fn create_test_factory(this: *mut Self, parameter: T) -> *mut TestFactoryBase;
}

pub trait CreateTestFactoryMachInst2<T>: Sized {
    unsafe fn create_test_factory(this: *mut Self, parameter: T) -> *mut TestFactoryBase;
}

pub trait GetTestSuiteName_5: Sized {
    unsafe fn get_test_suite_name(this: *const Self) -> *const string;
}

pub trait GetTestSuiteName: Sized {
    unsafe fn get_test_suite_name(this: *const Self) -> *const string;
}

pub trait GetTestSuiteName_2: Sized {
    unsafe fn get_test_suite_name(this: *const Self) -> *const string;
}

pub trait GetTestSuiteName_3: Sized {
    unsafe fn get_test_suite_name(this: *const Self) -> *const string;
}

pub trait GetTestSuiteName_4: Sized {
    unsafe fn get_test_suite_name(this: *const Self) -> *const string;
}

pub trait GetTestSuiteTypeId_5: Sized {
    unsafe fn get_test_suite_type_id(this: *const Self) -> *const rt::c_void;
}

pub trait GetTestSuiteTypeId: Sized {
    unsafe fn get_test_suite_type_id(this: *const Self) -> *const rt::c_void;
}

pub trait GetTestSuiteTypeId_2: Sized {
    unsafe fn get_test_suite_type_id(this: *const Self) -> *const rt::c_void;
}

pub trait GetTestSuiteTypeId_3: Sized {
    unsafe fn get_test_suite_type_id(this: *const Self) -> *const rt::c_void;
}

pub trait GetTestSuiteTypeId_4: Sized {
    unsafe fn get_test_suite_type_id(this: *const Self) -> *const rt::c_void;
}

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicInvalid =
    ParameterizedTestSuiteInfoTestInfo<FunctionBodyDecoderTestAtomicInvalid, tuple<ValueType, bool, SharedFlag>>;

#[cfg(feature = "unittests")]
pub type ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicRMWInvalid =
    ParameterizedTestSuiteInfoTestInfo<FunctionBodyDecoderTestAtomicRMWInvalid, tuple<ValueType, bool, SharedFlag>>;

impl<TestSuite: Copy, T: Copy, U: Copy> v8_maybe::Destroy<U, (), (), 0, 0, 0>
    for ParameterizedTestSuiteInfoTestInfo<TestSuite, T>
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ParameterizedTestSuiteInfoTestInfo::<TestSuite, T>::destroy::<U>(this) }
}

#[cfg(feature = "unittests")]
pub type InstantiationInfoFunctionBodyDecoderTestAtomicInvalid =
    InstantiationInfo<FunctionBodyDecoderTestAtomicInvalid, tuple<ValueType, bool, SharedFlag>>;

#[cfg(feature = "unittests")]
pub type InstantiationInfoFunctionBodyDecoderTestAtomicRMWInvalid =
    InstantiationInfo<FunctionBodyDecoderTestAtomicRMWInvalid, tuple<ValueType, bool, SharedFlag>>;

impl<TestSuite: Copy, T: Copy> NewWithZone<*mut InstantiationInfo<TestSuite, T>, (), false, (), (), false>
    for InstantiationInfo<TestSuite, T>
{
    #[inline(always)]
    unsafe fn new(other: *mut Self) -> Self { InstantiationInfo::<TestSuite, T>::new_move(other) }
}

impl<TestSuite: Copy, T: Copy> v8_maybe::Destroy<(), (), (), 0, 0, 0> for InstantiationInfo<TestSuite, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { InstantiationInfo::<TestSuite, T>::destroy(this) }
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
    pub test_suite_infos: vector<*mut ParameterizedTestSuiteInfoBase, allocator<*mut ParameterizedTestSuiteInfoBase>>,
    pub suite_name_to_info_index: UnorderedMapUsizeString,
}

impl ParameterizedTestSuiteRegistry {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            test_suite_infos: vector::<
                *mut ParameterizedTestSuiteInfoBase,
                allocator<*mut ParameterizedTestSuiteInfoBase>,
            >::new(),
            suite_name_to_info_index: UnorderedMapUsizeString::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        for test_suite_info in rt::each(
            vector::<*mut ParameterizedTestSuiteInfoBase, allocator<*mut ParameterizedTestSuiteInfoBase>>::begin_mut(
                &raw mut (*this).test_suite_infos,
            )
            .__i,
            vector::<*mut ParameterizedTestSuiteInfoBase, allocator<*mut ParameterizedTestSuiteInfoBase>>::end_mut(
                &raw mut (*this).test_suite_infos,
            )
            .__i,
        ) {
            if !(*test_suite_info).is_null() {
                ParameterizedTestSuiteInfoBase::delete(*test_suite_info);
            }
        }
        UnorderedMapUsizeString::destroy_5(&raw mut (*this).suite_name_to_info_index);
        vector::<*mut ParameterizedTestSuiteInfoBase, allocator<*mut ParameterizedTestSuiteInfoBase>>::destroy(
            &raw mut (*this).test_suite_infos,
        );
    }

    #[inline]
    pub unsafe fn register_tests(this: *mut Self) {
        for test_suite_info in rt::each(
            vector::<*mut ParameterizedTestSuiteInfoBase, allocator<*mut ParameterizedTestSuiteInfoBase>>::begin_mut(
                &raw mut (*this).test_suite_infos,
            )
            .__i,
            vector::<*mut ParameterizedTestSuiteInfoBase, allocator<*mut ParameterizedTestSuiteInfoBase>>::end_mut(
                &raw mut (*this).test_suite_infos,
            )
            .__i,
        ) {
            ParameterizedTestSuiteInfoBase::register_tests(*test_suite_info);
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
    pub unsafe fn destroy(this: *mut Self) { MapTypeParameterizedTestSuiteInfo::destroy_5(&raw mut (*this).suites); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeParameterizedTestSuiteInfo {
    pub code_location: CodeLocation,
    pub instantiated: bool,
}

impl TypeParameterizedTestSuiteInfo {
    #[inline]
    pub unsafe fn new(c: *mut CodeLocation) -> Self {
        Self { code_location: CodeLocation::new_move(c), instantiated: false }
    }
}

impl rt::Destroy for TypeParameterizedTestSuiteInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeParameterizedTestSuiteInfo) { TypeParameterizedTestSuiteInfo::destroy(this) }
}

impl TypeParameterizedTestSuiteInfo {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            code_location: CodeLocation::new_copy(&raw const (*other).code_location),
            instantiated: (*other).instantiated,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            code_location: CodeLocation::new_move(&raw mut (*other).code_location),
            instantiated: (*other).instantiated,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeLocation::destroy(&raw mut (*this).code_location); }
}

rt::forward!(TypeParameterizedTestSuiteInfo as NewWithZone<*const TypeParameterizedTestSuiteInfo, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(TypeParameterizedTestSuiteInfo as NewWithZone<*mut TypeParameterizedTestSuiteInfo, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(TypeParameterizedTestSuiteInfo as v8_maybe::Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueArray<T> {
    pub v: T,
}

impl<Ts0: Copy> ValueArray<FlatTuple<Ts0>> {
    #[inline]
    pub unsafe fn new(v: Ts0, v_2: Ts0) -> Self {
        Self { v: FlatTuple::<Ts0>::new(FlatTupleConstructTag { _empty: 0 }, v, v_2) }
    }

    #[inline]
    pub unsafe fn make_vector(ret: *mut vector<Ts0, allocator<Ts0>>, this: *const Self, p1: integer_sequence_2<usize>)
    where
        VectorConstructTransaction<Ts0, allocator<Ts0>, vector<Ts0, allocator<Ts0>>>: rt::Destroy,
    {
        *ret = vector::<Ts0, allocator<Ts0>>::from_initializer_list_initializer_list(initializer_list::of(&[
            *FlatTupleBase_2::<Ts0>::get(&raw const (*this).v.base),
            *FlatTupleBase_2::<Ts0>::get_1(&raw const (*this).v.base),
        ]));
    }
}

impl<Ts0: Copy, Ts5: Copy> ValueArray<FlatTuple9<Ts0, Ts5>> {
    #[inline]
    pub unsafe fn new(v: Ts0, v_2: Ts0, v_3: Ts0, v_4: Ts0, v_5: Ts0, v_6: Ts5, v_7: Ts5, v_8: Ts5, v_9: Ts5) -> Self {
        Self {
            v: FlatTuple9::<Ts0, Ts5>::new(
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

impl<Ts0: Copy> ValueArray<FlatTuple3<Ts0>> {
    #[inline]
    pub unsafe fn new(v: Ts0, v_2: Ts0, v_3: Ts0) -> Self {
        Self { v: FlatTuple3::<Ts0>::new(FlatTupleConstructTag { _empty: 0 }, v, v_2, v_3) }
    }

    #[inline]
    pub unsafe fn make_vector(ret: *mut vector<Ts0, allocator<Ts0>>, this: *const Self, p1: integer_sequence<usize>)
    where
        VectorConstructTransaction<Ts0, allocator<Ts0>, vector<Ts0, allocator<Ts0>>>: rt::Destroy,
    {
        *ret = vector::<Ts0, allocator<Ts0>>::from_initializer_list(initializer_list::of(&[
            *FlatTupleBase3::<Ts0>::get(&raw const (*this).v.base),
            *FlatTupleBase3::<Ts0>::get_1(&raw const (*this).v.base),
            *FlatTupleBase3::<Ts0>::get_2(&raw const (*this).v.base),
        ]));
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
            v: FlatTuple11::<Ts0, Ts5>::new(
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

impl<Ts0: Copy> ValueArray<FlatTuple4<Ts0>> {
    #[inline]
    pub unsafe fn make_vector(ret: *mut vector<Ts0, allocator<Ts0>>, this: *const Self, p1: integer_sequence_4<usize>)
    where
        VectorConstructTransaction<Ts0, allocator<Ts0>, vector<Ts0, allocator<Ts0>>>: rt::Destroy,
    {
        *ret = vector::<Ts0, allocator<Ts0>>::from_initializer_list(initializer_list::of(&[
            *FlatTupleBaseUsize_2::<Ts0>::get(&raw const (*this).v.base),
            *FlatTupleBaseUsize_2::<Ts0>::get_1(&raw const (*this).v.base),
            *FlatTupleBaseUsize_2::<Ts0>::get_2(&raw const (*this).v.base),
            *FlatTupleBaseUsize_2::<Ts0>::get_3(&raw const (*this).v.base),
        ]));
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ValueArray<FlatTuple4<FlagAndName>> as NewWithV<FlagAndName>: new(v: FlagAndName, v_2: FlagAndName, v_3: FlagAndName, v_4: FlagAndName) -> Self = ValueArray::<FlatTuple4<FlagAndName>>::new);
#[cfg(feature = "unittests")]
rt::forward!(ValueArray<FlatTuple4<MicrotaskQueueTestConfig>> as NewWithV<MicrotaskQueueTestConfig>: new(v: MicrotaskQueueTestConfig, v_2: MicrotaskQueueTestConfig, v_3: MicrotaskQueueTestConfig, v_4: MicrotaskQueueTestConfig) -> Self = ValueArray::<FlatTuple4<MicrotaskQueueTestConfig>>::new);
#[cfg(feature = "unittests")]
rt::forward!(ValueArray<FlatTuple<bool>> as ToSharedFlagParamGenerator: to_shared_flag_param_generator(ret: *mut ParamGenerator<SharedFlag>, this: *const Self) = ValueArray::<FlatTuple<bool>>::to_shared_flag_param_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValueArray<FlatTuple<SharedFlag>> as ToSharedFlagParamGenerator: to_shared_flag_param_generator(ret: *mut ParamGenerator<SharedFlag>, this: *const Self) = ValueArray::<FlatTuple<SharedFlag>>::to_shared_flag_param_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValueArray<FlatTupleIndependentValueType> as ToValueTypeParamGenerator: to_value_type_param_generator(ret: *mut ParamGenerator<ValueType>, this: *const Self) = ValueArray::<FlatTupleIndependentValueType>::to_value_type_param_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValueArray<FlatTuple11<IndependentValueType, IndependentHeapType>> as ToValueTypeParamGenerator: to_value_type_param_generator(ret: *mut ParamGenerator<ValueType>, this: *const Self) = ValueArray::<FlatTuple11<IndependentValueType, IndependentHeapType>>::to_value_type_param_generator);
#[cfg(feature = "unittests")]
rt::forward!(ValueArray<FlatTuple9<IndependentValueType, IndependentHeapType>> as ToValueTypeParamGenerator: to_value_type_param_generator(ret: *mut ParamGenerator<ValueType>, this: *const Self) = ValueArray::<FlatTuple9<IndependentValueType, IndependentHeapType>>::to_value_type_param_generator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CartesianProductGenerator<T, U> {
    pub base: ParamGeneratorInterface<T>,
    pub generators: U,
    pub _of: std::marker::PhantomData<T>,
}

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
    pub base: *const ParamGeneratorInterface<T>,
    pub begin: U,
    pub end: U,
    pub current: U,
    pub current_value: shared_ptr<T>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy, T0: Copy, T1: Copy>
    CartesianProductGeneratorIteratorImpl<T, TupleParamIterator<ParamIterator<T0>, ParamIterator<T1>>>
{
    /// Advance should not be called on beyond-of-range iterators
    /// so no component iterators must be beyond end of range, either.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn advance<U: Copy, V: Copy, W: Copy, X: Copy>(this: *mut Self)
    where
        __allocation_guard<allocator<__shared_ptr_emplace<T>>, __shared_ptr_emplace<T>>: rt::Destroy,
        U: Equals<T1, V, W, (), ()> + Clone_<T1> + Current<T1> + Advance<W, (), (), V>,
        ValuesInIteratorRangeGeneratorIterator<T0, X>:
            Equals<T0, (), (), (), ()> + Clone_<T0> + Current<T0> + Advance<(), (), (), ()>,
        __shared_ptr_emplace<T>: ConstructWithAWasmWrapperHandle<T, T0, T1, *const T0, *const T1>,
    {
        // Advance the last iterator.
        ParamIterator::<T1>::inc::<U, W, (), (), V>(get_mut_param_iterator_1::<T0, T1>(&raw mut (*this).current));
        // if that reaches end, propagate that up.
        Self::advance_if_end::<T1, U, V, W, 1, false, X>(this);
        Self::compute_current_value::<X, U, V, W>(this);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn equals<U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *const Self,
        other: *const ParamIteratorInterface<T>,
    ) -> bool
    where
        Self: BaseGenerator_2<T>,
        ValuesInIteratorRangeGeneratorIterator<T0, U>: Equals<T0, (), (), (), ()>,
        V: Equals<T1, W, X, (), ()>,
    {
        // Having the same base generator guarantees that the other
        // iterator is of the same type and we can downcast.
        if !is_true(
            <Self as BaseGenerator_2<T>>::base_generator(this)
                == <Self as BaseGenerator_2<T>>::base_generator(other as *const Self),
        ) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h".as_ptr(),
                    883,
                );
                ostream::shl(
                    print_str(
                        print_str(
                            print_str(
                                GTestLog::get_stream(t.live()),
                                c"Condition BaseGenerator() == other.BaseGenerator() failed. ".as_ptr(),
                            ),
                            c"The program attempted to compare iterators ".as_ptr(),
                        ),
                        c"from different generators.".as_ptr(),
                    ),
                    Some(endl),
                );
            }
        }
        let typed_other = checked_downcast_to_actual_type_const::<
            T,
            CartesianProductGeneratorIteratorImpl<T, TupleParamIterator<ParamIterator<T0>, ParamIterator<T1>>>,
        >(other);
        // We must report iterators equal if they both point beyond their
        // respective ranges. That can happen in a variety of fashions,
        // so we have to consult at_end().
        if Self::at_end::<U, V, W, X>(this) && Self::at_end::<U, V, W, X>(typed_other) {
            return true;
        }
        let mut same = true;
        same = same
            && ParamIterator::<T0>::eq::<ValuesInIteratorRangeGeneratorIterator<T0, U>, (), (), (), ()>(
                get_copy_param_iterator_0::<T0, T1>(&raw const (*this).current),
                get_copy_param_iterator_0::<T0, T1>(&raw const (*typed_other).current),
            );
        let dummy: [bool; 2] = [same, {
            same = same
                && ParamIterator::<T1>::eq::<V, W, X, (), ()>(
                    get_copy_param_iterator_1::<T0, T1>(&raw const (*this).current),
                    get_copy_param_iterator_1::<T0, T1>(&raw const (*typed_other).current),
                );
            same
        }];
        same
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn advance_if_end<U: Copy, V: Copy, W: Copy, X: Copy, const THIS_I: usize, const N: bool, Y: Copy>(
        this: *mut Self,
    ) where
        V: Equals<U, W, X, (), ()> + Clone_<U>,
        *mut TupleParamIterator<ParamIterator<T0>, ParamIterator<T1>>: Get<U, THIS_I>,
        ValuesInIteratorRangeGeneratorIterator<T0, Y>:
            Equals<T0, (), (), (), ()> + Clone_<T0> + Advance<(), (), (), ()>,
    {
        if ParamIterator::<U>::ne::<V, W, X, (), ()>(
            <*mut TupleParamIterator<ParamIterator<T0>, ParamIterator<T1>> as Get<U, THIS_I>>::get(
                &raw mut (*this).current,
            ),
            <*mut TupleParamIterator<ParamIterator<T0>, ParamIterator<T1>> as Get<U, THIS_I>>::get(
                &raw mut (*this).end,
            ),
        ) {
            return;
        }
        let last = N;
        if last {
            // We are done. Nothing else to propagate.
            return;
        }
        ParamIterator::<U>::assign::<V>(
            <*mut TupleParamIterator<ParamIterator<T0>, ParamIterator<T1>> as Get<U, THIS_I>>::get(
                &raw mut (*this).current,
            ),
            <*mut TupleParamIterator<ParamIterator<T0>, ParamIterator<T1>> as Get<U, THIS_I>>::get(
                &raw mut (*this).begin,
            ),
        );
        ParamIterator::<T0>::inc::<ValuesInIteratorRangeGeneratorIterator<T0, Y>, (), (), (), ()>(
            get_mut_param_iterator_0::<T0, T1>(&raw mut (*this).current),
        );
        Self::advance_if_end::<T0, ValuesInIteratorRangeGeneratorIterator<T0, Y>, (), (), 0, true, Y>(this);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn compute_current_value<U: Copy, V: Copy, W: Copy, X: Copy>(this: *mut Self)
    where
        __allocation_guard<allocator<__shared_ptr_emplace<T>>, __shared_ptr_emplace<T>>: rt::Destroy,
        ValuesInIteratorRangeGeneratorIterator<T0, U>: Equals<T0, (), (), (), ()> + Current<T0>,
        V: Equals<T1, W, X, (), ()> + Current<T1>,
        __shared_ptr_emplace<T>: ConstructWithAWasmWrapperHandle<T, T0, T1, *const T0, *const T1>,
    {
        if !Self::at_end::<U, V, W, X>(this) {
            let p = ParamIterator::<T0>::deref::<ValuesInIteratorRangeGeneratorIterator<T0, U>>(
                get_mut_param_iterator_0::<T0, T1>(&raw mut (*this).current),
            );
            let p_2 = ParamIterator::<T1>::deref::<V>(get_mut_param_iterator_1::<T0, T1>(&raw mut (*this).current));
            <shared_ptr<T>>::assign_move(
                &raw mut (*this).current_value,
                &mut rt::scoped(make_shared_0_2::<T0, T1, T, *const T0, *const T1>(*p, *p_2)).0,
            );
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn at_end<U: Copy, V: Copy, W: Copy, X: Copy>(this: *const Self) -> bool
    where
        ValuesInIteratorRangeGeneratorIterator<T0, U>: Equals<T0, (), (), (), ()>,
        V: Equals<T1, W, X, (), ()>,
    {
        let mut at_end = false;
        at_end = at_end
            || ParamIterator::<T0>::eq::<ValuesInIteratorRangeGeneratorIterator<T0, U>, (), (), (), ()>(
                get_copy_param_iterator_0::<T0, T1>(&raw const (*this).current),
                get_copy_param_iterator_0::<T0, T1>(&raw const (*this).end),
            );
        let dummy: [bool; 2] = [at_end, {
            at_end = at_end
                || ParamIterator::<T1>::eq::<V, W, X, (), ()>(
                    get_copy_param_iterator_1::<T0, T1>(&raw const (*this).current),
                    get_copy_param_iterator_1::<T0, T1>(&raw const (*this).end),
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
        ValuesInIteratorRangeGeneratorIterator<T, U>: Equals<T, (), (), (), ()> + Clone_<T>,
        *mut TupleValueTypeParamIterator: assembler::Get<
                *mut ParamIterator<T>,
                THIS_I,
                ParamIterator<ValueType>,
                ParamIterator<bool>,
                ParamIterator<SharedFlag>,
            > + assembler::Get<
                *mut ParamIterator<V>,
                M,
                ParamIterator<ValueType>,
                ParamIterator<bool>,
                ParamIterator<SharedFlag>,
            >,
        ValuesInIteratorRangeGeneratorIterator<V, W>: Equals<V, (), (), (), ()> + Clone_<V> + Advance<(), (), (), ()>,
    {
        if ParamIterator::<T>::ne::<ValuesInIteratorRangeGeneratorIterator<T, U>, (), (), (), ()>(
            <*mut TupleValueTypeParamIterator as assembler::Get<
                *mut ParamIterator<T>,
                THIS_I,
                ParamIterator<ValueType>,
                ParamIterator<bool>,
                ParamIterator<SharedFlag>,
            >>::get(&raw mut (*this).current),
            <*mut TupleValueTypeParamIterator as assembler::Get<
                *mut ParamIterator<T>,
                THIS_I,
                ParamIterator<ValueType>,
                ParamIterator<bool>,
                ParamIterator<SharedFlag>,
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
            <*mut TupleValueTypeParamIterator as assembler::Get<
                *mut ParamIterator<T>,
                THIS_I,
                ParamIterator<ValueType>,
                ParamIterator<bool>,
                ParamIterator<SharedFlag>,
            >>::get(&raw mut (*this).current),
            <*mut TupleValueTypeParamIterator as assembler::Get<
                *mut ParamIterator<T>,
                THIS_I,
                ParamIterator<ValueType>,
                ParamIterator<bool>,
                ParamIterator<SharedFlag>,
            >>::get(&raw mut (*this).begin),
        );
        ParamIterator::<V>::inc::<ValuesInIteratorRangeGeneratorIterator<V, W>, (), (), (), ()>(
            <*mut TupleValueTypeParamIterator as assembler::Get<
                *mut ParamIterator<V>,
                M,
                ParamIterator<ValueType>,
                ParamIterator<bool>,
                ParamIterator<SharedFlag>,
            >>::get(&raw mut (*this).current),
        );
        Self::advance_if_end::<V, W, M, K, ValueType, 0, __wrap_iter<*const ValueType>, true>(this);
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CartesianProductGeneratorVtable<T, U> {
    pub destroy: unsafe fn(*mut CartesianProductGenerator<T, U>),
    pub delete: unsafe fn(*mut CartesianProductGenerator<T, U>),
    pub begin: unsafe fn(*const CartesianProductGenerator<T, U>) -> *mut ParamIteratorInterface<T>,
    pub end: unsafe fn(*const CartesianProductGenerator<T, U>) -> *mut ParamIteratorInterface<T>,
    pub _of: std::marker::PhantomData<T>,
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
rt::forward!(CartesianProductGeneratorBoolBool as Begin<TupleBoolBool>: begin(this: *const Self) -> *mut ParamIteratorInterface<TupleBoolBool> = Self::begin);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorTestCaseData as Begin<TupleI32TestCaseData>: begin(this: *const Self) -> *mut ParamIteratorInterface<TupleI32TestCaseData> = Self::begin);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorMachineRepresentation as Begin<TupleMachineRepresentationMachineRepresentation>: begin(this: *const Self) -> *mut ParamIteratorInterface<TupleMachineRepresentationMachineRepresentation> = Self::begin);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorMachineType as Begin<TupleMachineRepresentationMachineType>: begin(this: *const Self) -> *mut ParamIteratorInterface<TupleMachineRepresentationMachineType> = Self::begin);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorWriteBarrierKind as Begin<TupleMachineRepresentationWriteBarrierKind>: begin(this: *const Self) -> *mut ParamIteratorInterface<TupleMachineRepresentationWriteBarrierKind> = Self::begin);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorI32 as Begin<TupleParameterType>: begin(this: *const Self) -> *mut ParamIteratorInterface<TupleParameterType> = Self::begin);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorBoolValueType as Begin<tuple<ValueType, bool, SharedFlag>>: begin(this: *const Self) -> *mut ParamIteratorInterface<tuple<ValueType, bool, SharedFlag>> = Self::begin);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorSharedFlag as Begin<TupleValueTypeSharedFlagSharedFlagTag>: begin(this: *const Self) -> *mut ParamIteratorInterface<TupleValueTypeSharedFlagSharedFlagTag> = Self::begin);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorBoolBool as End<TupleBoolBool>: end(this: *const Self) -> *mut ParamIteratorInterface<TupleBoolBool> = Self::end);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorTestCaseData as End<TupleI32TestCaseData>: end(this: *const Self) -> *mut ParamIteratorInterface<TupleI32TestCaseData> = Self::end);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorMachineRepresentation as End<TupleMachineRepresentationMachineRepresentation>: end(this: *const Self) -> *mut ParamIteratorInterface<TupleMachineRepresentationMachineRepresentation> = Self::end);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorMachineType as End<TupleMachineRepresentationMachineType>: end(this: *const Self) -> *mut ParamIteratorInterface<TupleMachineRepresentationMachineType> = Self::end);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorWriteBarrierKind as End<TupleMachineRepresentationWriteBarrierKind>: end(this: *const Self) -> *mut ParamIteratorInterface<TupleMachineRepresentationWriteBarrierKind> = Self::end);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorI32 as End<TupleParameterType>: end(this: *const Self) -> *mut ParamIteratorInterface<TupleParameterType> = Self::end);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorBoolValueType as End<tuple<ValueType, bool, SharedFlag>>: end(this: *const Self) -> *mut ParamIteratorInterface<tuple<ValueType, bool, SharedFlag>> = Self::end);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorSharedFlag as End<TupleValueTypeSharedFlagSharedFlagTag>: end(this: *const Self) -> *mut ParamIteratorInterface<TupleValueTypeSharedFlagSharedFlagTag> = Self::end);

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
rt::forward!(CartesianProductGeneratorIteratorImplBoolBool as BaseGenerator_2<TupleBoolBool>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<TupleBoolBool> = Self::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplMachineRepresentation as BaseGenerator_2<TupleMachineRepresentationMachineRepresentation>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<TupleMachineRepresentationMachineRepresentation> = Self::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplMachineType as BaseGenerator_2<TupleMachineRepresentationMachineType>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<TupleMachineRepresentationMachineType> = Self::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplWriteBarrierKind as BaseGenerator_2<TupleMachineRepresentationWriteBarrierKind>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<TupleMachineRepresentationWriteBarrierKind> = Self::base_generator);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplSharedFlag as BaseGenerator_2<TupleValueTypeSharedFlagSharedFlagTag>: base_generator(this: *const Self) -> *const ParamGeneratorInterface<TupleValueTypeSharedFlagSharedFlagTag> = Self::base_generator);

#[cfg(feature = "unittests")]
impl<T: Copy, T0: Copy, T1: Copy, U: Copy, V: Copy, W: Copy, X: Copy> Advance<U, V, W, X>
    for CartesianProductGeneratorIteratorImpl<T, TupleParamIterator<ParamIterator<T0>, ParamIterator<T1>>>
where
    __allocation_guard<allocator<__shared_ptr_emplace<T>>, __shared_ptr_emplace<T>>: rt::Destroy,
    U: Equals<T1, V, W, (), ()> + Clone_<T1> + Current<T1> + Advance<W, (), (), V>,
    ValuesInIteratorRangeGeneratorIterator<T0, X>:
        Equals<T0, (), (), (), ()> + Clone_<T0> + Current<T0> + Advance<(), (), (), ()>,
    __shared_ptr_emplace<T>: ConstructWithAWasmWrapperHandle<T, T0, T1, *const T0, *const T1>,
{
    #[inline(always)]
    unsafe fn advance(this: *mut Self) {
        CartesianProductGeneratorIteratorImpl::<T, TupleParamIterator<ParamIterator<T0>, ParamIterator<T1>>>::advance::<
            U,
            V,
            W,
            X,
        >(this)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplBoolValueType as Advance<(), (), (), ()>: advance(this: *mut Self) = Self::advance);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplWriteBarrierKind as Clone_<TupleMachineRepresentationWriteBarrierKind>: clone(this: *const Self) -> *mut ParamIteratorInterface<TupleMachineRepresentationWriteBarrierKind> = Self::clone);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplBoolBool as Current<TupleBoolBool>: current(this: *const Self) -> *const TupleBoolBool = Self::current);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplTestCaseData as Current<TupleI32TestCaseData>: current(this: *const Self) -> *const TupleI32TestCaseData = Self::current);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplMachineRepresentation as Current<TupleMachineRepresentationMachineRepresentation>: current(this: *const Self) -> *const TupleMachineRepresentationMachineRepresentation = Self::current);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplMachineType as Current<TupleMachineRepresentationMachineType>: current(this: *const Self) -> *const TupleMachineRepresentationMachineType = Self::current);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplWriteBarrierKind as Current<TupleMachineRepresentationWriteBarrierKind>: current(this: *const Self) -> *const TupleMachineRepresentationWriteBarrierKind = Self::current);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplI32 as Current<TupleParameterType>: current(this: *const Self) -> *const TupleParameterType = Self::current);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplBoolValueType as Current<tuple<ValueType, bool, SharedFlag>>: current(this: *const Self) -> *const tuple<ValueType, bool, SharedFlag> = Self::current);
#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplSharedFlag as Current<TupleValueTypeSharedFlagSharedFlagTag>: current(this: *const Self) -> *const TupleValueTypeSharedFlagSharedFlagTag = Self::current);

pub trait BaseGenerator_2<T>: Sized {
    unsafe fn base_generator(this: *const Self) -> *const ParamGeneratorInterface<T>;
}

#[cfg(feature = "unittests")]
impl<T: Copy, T0: Copy, T1: Copy, U: Copy, V: Copy, W: Copy, X: Copy> Equals<T, U, V, W, X>
    for CartesianProductGeneratorIteratorImpl<T, TupleParamIterator<ParamIterator<T0>, ParamIterator<T1>>>
where
    Self: BaseGenerator_2<T>,
    ValuesInIteratorRangeGeneratorIterator<T0, U>: Equals<T0, (), (), (), ()>,
    V: Equals<T1, W, X, (), ()>,
{
    #[inline(always)]
    unsafe fn equals(this: *const Self, other: *const ParamIteratorInterface<T>) -> bool {
        CartesianProductGeneratorIteratorImpl::<T, TupleParamIterator<ParamIterator<T0>, ParamIterator<T1>>>::equals::<
            U,
            V,
            W,
            X,
        >(this, other)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CartesianProductGeneratorIteratorImplBoolValueType as Equals<tuple<ValueType, bool, SharedFlag>, (), (), (), ()>: equals(this: *const Self, other: *const ParamIteratorInterface<tuple<ValueType, bool, SharedFlag>>) -> bool = Self::equals);

pub trait Get<T, const IP: usize>: Sized {
    unsafe fn get(__t: Self) -> *mut ParamIterator<T>;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CartesianProductHolder<T> {
    pub generators: T,
}

pub type CartesianProductHolderBool =
    CartesianProductHolder<TupleParamGeneratorParamGenerator<ParamGenerator<bool>, ParamGenerator<bool>>>;

impl<T: Copy> CartesianProductHolder<T> {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self
    where
        T: NewMove,
    {
        Self { generators: <T as NewMove>::new_move(&raw mut (*other).generators) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy,
    {
        <T as Destroy>::destroy(&raw mut (*this).generators);
    }

    #[inline]
    pub unsafe fn new<U: Copy, V: Copy>(g: U, g_2: V) -> Self
    where
        T: NewWithT<U, V>,
    {
        Self { generators: <T as NewWithT<U, V>>::new(g, g_2) }
    }
}

pub type CartesianProductHolderMachineRepresentation = CartesianProductHolder<
    TupleParamGeneratorParamGenerator<ParamGenerator<MachineRepresentation>, ParamGenerator<MachineType>>,
>;

#[cfg(feature = "unittests")]
pub type CartesianProductHolderParameterType =
    CartesianProductHolder<TupleParamGeneratorParamGenerator<ParamGenerator<ParameterType>, ParamGenerator<i32>>>;

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

pub trait NewMove: Sized {
    unsafe fn new_move(other: *mut Self) -> Self;
}

impl<T: Copy> NewWithZone<*mut CartesianProductHolder<T>, (), false, (), (), false> for CartesianProductHolder<T>
where
    T: NewMove,
{
    #[inline(always)]
    unsafe fn new(other: *mut Self) -> Self { CartesianProductHolder::<T>::new_move(other) }
}

impl<T: Copy> v8_maybe::Destroy<(), (), (), 0, 0, 0> for CartesianProductHolder<T>
where
    T: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CartesianProductHolder::<T>::destroy(this) }
}

#[cfg(feature = "unittests")]
rt::forward!(CartesianProductHolder<TupleMachineRepresentationParamGeneratorWriteBarrierKind> as NewWithZone<*const CartesianProductHolder<TupleMachineRepresentationParamGeneratorWriteBarrierKind>, (), false, (), (), false>: new(other: *const Self) -> Self = CartesianProductHolder::<TupleMachineRepresentationParamGeneratorWriteBarrierKind>::new_copy);

impl<T: Copy> CartesianProductHolder<tuple<ValueArray<T>, ValueArray<FlatTuple<bool>>, ValueArray<FlatTuple<bool>>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_independent_value_type(
        g: *const ValueArray<T>,
        g_2: ValueArray<FlatTuple<bool>>,
        g_3: ValueArray<FlatTuple<bool>>,
    ) -> Self {
        Self { generators: tuple::<ValueArray<T>, ValueArray<FlatTuple<bool>>, ValueArray<FlatTuple<bool>>>::with_3_t_independent_value_type(g, g_2, g_3) }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_value_type_tuple_param_generator(
        ret: *mut ParamGenerator<tuple<ValueType, bool, SharedFlag>>,
        this: *const Self,
    ) where
        ValueArray<T>: ToValueTypeParamGenerator,
    {
        *ret = {
            ParamGenerator::<tuple<ValueType, bool, SharedFlag>>::new(rt::new_at(
                rt::operator_new(size_of::<CartesianProductGeneratorBoolValueType>())
                    as *mut CartesianProductGeneratorBoolValueType,
                CartesianProductGeneratorBoolValueType::new(
                    &rt::scoped(TupleValueTypeParamGenerator::from_independent_value_type::<T>(
                        &raw const (*this).generators,
                    ))
                    .0,
                ),
            )
                as *mut ParamGeneratorInterface<tuple<ValueType, bool, SharedFlag>>)
        };
    }
}

impl<T: Copy> rt::Destroy for CartesianProductHolder<T>
where
    T: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut CartesianProductHolder<T>) { CartesianProductHolder::<T>::destroy(this) }
}

pub trait NewWithT<T, U>: Sized {
    unsafe fn new(__t: T, __t_2: U) -> Self;
}

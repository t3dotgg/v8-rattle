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

use crate::lib::__bit_reference::__bit_iterator;
use crate::lib::__filesystem::path::path;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{__Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3, __Cr_unique_ptr_b9cf3};
use crate::lib::__split_buffer::__Cr___split_buffer_03b59;
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector_4200};
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::map::map_string_1d64;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_tuple_5a701, __Cr_tuple_5e5fd};
use crate::lib::unordered_map::unordered_map_string_usize;
use crate::opaque::SharedFlagTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::wasm::value_type::{IndependentHeapType, IndependentValueType, ValueType};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::Test;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase, internal_FlatTuple_66f09,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::IsAlNum;
use crate::third_party::libc__::src::src::string::to_string_usize;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    tuple_016c, tuple_ParameterType_i32, tuple_ValueType_SharedFlag, tuple_ValueType_bool_SharedFlag, tuple_bool_bool,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::backend::turboshaft_instruction_selector_unittest::{
    TurboshaftInstructionSelectorPhiTest_Doubleness_Test, TurboshaftInstructionSelectorPhiTest_Referenceness_Test,
    TurboshaftInstructionSelectorPhiTest_SingleInput_Test,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::{
    ParameterType, SlotConstraintTest_SlotConstraint_Test,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, LoadWithToInt64Extension, TurboshaftInstructionSelectorAddSub128Test_Word64AddSub128Aliasing_Test,
    TurboshaftInstructionSelectorAddSub128Test_Word64AddSub128Immediate_Test,
    TurboshaftInstructionSelectorAddSub128Test_Word64AddSub128UsesSameLoadForBothHalves_Test,
    TurboshaftInstructionSelectorAddSub128Test_Word64AddSub128WithBothMemoryOperands_Test,
    TurboshaftInstructionSelectorAddSub128Test_Word64AddSub128WithMemoryOperandHigh_Test,
    TurboshaftInstructionSelectorAddSub128Test_Word64AddSub128_Test,
    TurboshaftInstructionSelectorChangeInt32ToInt64Test_ChangeInt32ToInt64WithLoad_Test,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    __tuple_impl_0ea6, __tuple_impl_18a7, __tuple_impl_1de0, __tuple_impl_2e16, __tuple_impl_3997, __tuple_impl_41a1,
    __tuple_impl_4a60, __tuple_impl_4bb0, __tuple_impl_54c6, __tuple_impl_5574, __tuple_impl_61f3, __tuple_impl_6726,
    __tuple_impl_6eff, __tuple_impl_8fc7, __tuple_impl_93ac, __tuple_impl_9678, __tuple_impl_a0af, __tuple_impl_a31b,
    __tuple_impl_a9e2, __tuple_impl_b216, __tuple_impl_ba7c, __tuple_impl_cf36, __tuple_impl_e5b3, __tuple_impl_e850,
    __tuple_impl_f856, __tuple_impl_fb7f, __tuple_impl_fff3,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    FlatTupleBase_0f0a, FlatTupleBase_15f7, FlatTupleBase_395a, FlatTupleBase_563e, FlatTupleBase_64b5,
    FlatTupleBase_888a, FlatTupleBase_a441, FlatTupleBase_a9f8, FlatTupleBase_cb6c, FlatTupleBase_f06c,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::execution::microtask_queue_unittest::{
    MicrotaskQueueTestConfig, MicrotaskQueueTest_BufferGrowth_Test, MicrotaskQueueTest_DetachGlobal_Chain_Test,
    MicrotaskQueueTest_DetachGlobal_Enqueue_Test, MicrotaskQueueTest_DetachGlobal_HandlerContext_Test,
    MicrotaskQueueTest_DetachGlobal_InactiveHandler_Test,
    MicrotaskQueueTest_DetachGlobal_PromiseResolveThenableJobTask_Test,
    MicrotaskQueueTest_DetachGlobal_ResolveThenableForeignThen_Test,
    MicrotaskQueueTest_DetachGlobal_ResolveThenableNativeThen_Test, MicrotaskQueueTest_DetachGlobal_Run_Test,
    MicrotaskQueueTest_EnqueueAndRun_Test, MicrotaskQueueTest_MicrotasksScope_Test,
    MicrotaskQueueTest_PromiseHandlerContext_Test, MicrotaskQueueTest_SetMicrotasksPolicy_Test,
    MicrotaskQueueTest_VisitRoot_Test,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::bytecode_generator_unittest::{
    BytecodeGeneratorTest_CompilationMatchesExpectation_Test, BytecodeGeneratorTest_ExpectationNonEmpty_Test,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::source_positions_unittest::TestCaseData;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::function_body_decoder_unittest::{
    FunctionBodyDecoderTestAtomicInvalidPacked_Array_Test, FunctionBodyDecoderTestAtomicInvalidPacked_Struct_Test,
    FunctionBodyDecoderTestAtomicInvalid_Array_Test, FunctionBodyDecoderTestAtomicInvalid_Struct_Test,
    FunctionBodyDecoderTestAtomicRMWInvalid_Array_Test, FunctionBodyDecoderTestAtomicRMWInvalid_Struct_Test,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::memory_protection_unittest::ParameterizedMemoryProtectionTestWithSignalHandling_TestSignalHandler_Test;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    internal_FlatTuple_38d85, internal_FlatTuple_6abb3, internal_FlatTuple_9f48f, internal_FlatTuple_d9169,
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

impl<ParamType: Copy> TestParamInfo<ParamType> {
    #[inline]
    pub unsafe fn testing_new_T_usize_592d3(a_param: ParamType, an_index: usize) -> Self {
        Self { param: a_param, index: an_index }
    }

    #[inline]
    pub unsafe fn testing_new_T_usize_cb0bb(a_param: *const ParamType, an_index: usize) -> Self {
        Self { param: *a_param, index: an_index }
    }
}

/// Interface for iterating over elements provided by an implementation
/// of ParamGeneratorInterface<T>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParamIteratorInterface_vtable<T> {
    pub destroy: unsafe fn(*mut ParamIteratorInterface<T>),
    pub delete: unsafe fn(*mut ParamIteratorInterface<T>),
    pub BaseGenerator: unsafe fn(*const ParamIteratorInterface<T>) -> *const ParamGeneratorInterface<T>,
    pub Advance: unsafe fn(*mut ParamIteratorInterface<T>),
    pub Clone_: unsafe fn(*const ParamIteratorInterface<T>) -> *mut ParamIteratorInterface<T>,
    pub Current: unsafe fn(*const ParamIteratorInterface<T>) -> *const T,
    pub Equals: unsafe fn(*const ParamIteratorInterface<T>, *const ParamIteratorInterface<T>) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParamIteratorInterface<T> {
    pub vptr: *const rt::Table,
    pub _of: std::marker::PhantomData<T>,
}

pub type ParamIteratorInterface_SharedFlag_vtable = ParamIteratorInterface_vtable<StrongAlias<SharedFlagTag, bool>>;

pub type ParamIteratorInterface_SharedFlag = ParamIteratorInterface<StrongAlias<SharedFlagTag, bool>>;

/// Class iterating over elements provided by an implementation of
/// ParamGeneratorInterface<T>. It wraps ParamIteratorInterface<T>
/// and implements the const forward iterator concept.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParamIterator<T> {
    pub impl_: __Cr_unique_ptr_3dab3<ParamIteratorInterface<T>, __Cr_default_delete_b7b17<ParamIteratorInterface<T>>>,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
impl<T: Copy> rt::Destroy for ParamIterator<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParamIterator<T>) { ParamIterator::<T>::dtor(this) }
}

impl<T: Copy> ParamIterator<T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_unique_ptr_3dab3::<ParamIteratorInterface<T>, __Cr_default_delete_b7b17<ParamIteratorInterface<T>>>::__Cr_dtor_f74c5(&raw mut (*this).impl_);
    }

    #[inline]
    pub unsafe fn new(impl_: *mut ParamIteratorInterface<T>) -> Self {
        Self {
            impl_: __Cr_unique_ptr_3dab3::<
                ParamIteratorInterface<T>,
                __Cr_default_delete_b7b17<ParamIteratorInterface<T>>,
            >::new_165(impl_),
            _of: std::marker::PhantomData,
        }
    }
}

pub type ParamIterator_SharedFlag = ParamIterator<StrongAlias<SharedFlagTag, bool>>;

/// ParamGeneratorInterface<T> is the binary interface to access generators
/// defined in other translation units.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParamGeneratorInterface_vtable<T> {
    pub destroy: unsafe fn(*mut ParamGeneratorInterface<T>),
    pub delete: unsafe fn(*mut ParamGeneratorInterface<T>),
    pub Begin: unsafe fn(*const ParamGeneratorInterface<T>) -> *mut ParamIteratorInterface<T>,
    pub End: unsafe fn(*const ParamGeneratorInterface<T>) -> *mut ParamIteratorInterface<T>,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParamGeneratorInterface<T> {
    pub vptr: *const rt::Table,
    pub _of: std::marker::PhantomData<T>,
}

pub type ParamGeneratorInterface_SharedFlag_vtable = ParamGeneratorInterface_vtable<StrongAlias<SharedFlagTag, bool>>;

pub type ParamGeneratorInterface_SharedFlag = ParamGeneratorInterface<StrongAlias<SharedFlagTag, bool>>;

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

impl<T: Copy> rt::Destroy for ParamGenerator<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParamGenerator<T>) { ParamGenerator::<T>::dtor(this) }
}

impl<T: Copy> ParamGenerator<T> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        shared_ptr::<ParamGeneratorInterface<T>, *const ParamGeneratorInterface<T>>::dtor(&raw mut (*this).impl_);
    }

    #[inline]
    pub unsafe fn new(other: *const Self) -> Self {
        Self {
            impl_: shared_ptr::<ParamGeneratorInterface<T>, *const ParamGeneratorInterface<T>>::__Cr_new_T_d58d3(
                (*other).impl_,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

pub type ParamGenerator_SharedFlag = ParamGenerator<StrongAlias<SharedFlagTag, bool>>;

/// Generates values from a pair of STL-style iterators. Used in the
/// ValuesIn() function. The elements are copied from the source range
/// since the source can be located on the stack, and the generator
/// is likely to persist beyond that stack frame.
/// class ValuesInIteratorRangeGenerator
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValuesInIteratorRangeGenerator<T, U = __Cr_vector_a38e9<T, allocator<T>>> {
    pub base: ParamGeneratorInterface<T>,
    pub container_: U,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValuesInIteratorRangeGenerator_vtable<T, U = __Cr_vector_a38e9<T, allocator<T>>> {
    pub destroy: unsafe fn(*mut ValuesInIteratorRangeGenerator<T, U>),
    pub delete: unsafe fn(*mut ValuesInIteratorRangeGenerator<T, U>),
    pub Begin: unsafe fn(*const ValuesInIteratorRangeGenerator<T, U>) -> *mut ParamIteratorInterface<T>,
    pub End: unsafe fn(*const ValuesInIteratorRangeGenerator<T, U>) -> *mut ParamIteratorInterface<T>,
    pub _of: std::marker::PhantomData<T>,
}

pub type ValuesInIteratorRangeGenerator_SharedFlag = ValuesInIteratorRangeGenerator<StrongAlias<SharedFlagTag, bool>>;

pub type ValuesInIteratorRangeGenerator_SharedFlag_vtable =
    ValuesInIteratorRangeGenerator_vtable<StrongAlias<SharedFlagTag, bool>>;

/// class ValuesInIteratorRangeGenerator::Iterator
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValuesInIteratorRangeGenerator_Iterator_<T, U = __wrap_iter<*const T>> {
    pub base: ParamIteratorInterface<T>,
    pub base_: *const ParamGeneratorInterface<T>,
    pub iterator_: U,
    /// A cached value of *iterator_. We keep it here to allow access by
    /// pointer in the wrapping iterator's operator->().
    /// value_ needs to be mutable to be accessed in Current().
    /// Use of std::unique_ptr helps manage cached value's lifetime,
    /// which is bound by the lifespan of the iterator itself.
    pub value_: __Cr_unique_ptr_b9cf3<T>,
}

pub type ValuesInIteratorRangeGenerator_bool_Iterator_ =
    ValuesInIteratorRangeGenerator_Iterator_<bool, __bit_iterator<vector_bool, true>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValuesInIteratorRangeGenerator_Iterator__vtable<T, U = __wrap_iter<*const T>> {
    pub destroy: unsafe fn(*mut ValuesInIteratorRangeGenerator_Iterator_<T, U>),
    pub delete: unsafe fn(*mut ValuesInIteratorRangeGenerator_Iterator_<T, U>),
    pub BaseGenerator:
        unsafe fn(*const ValuesInIteratorRangeGenerator_Iterator_<T, U>) -> *const ParamGeneratorInterface<T>,
    pub Advance: unsafe fn(*mut ValuesInIteratorRangeGenerator_Iterator_<T, U>),
    pub Clone_: unsafe fn(*const ValuesInIteratorRangeGenerator_Iterator_<T, U>) -> *mut ParamIteratorInterface<T>,
    pub Current: unsafe fn(*const ValuesInIteratorRangeGenerator_Iterator_<T, U>) -> *const T,
    pub Equals:
        unsafe fn(*const ValuesInIteratorRangeGenerator_Iterator_<T, U>, *const ParamIteratorInterface<T>) -> bool,
}

pub type ValuesInIteratorRangeGenerator_bool_Iterator__vtable =
    ValuesInIteratorRangeGenerator_Iterator__vtable<bool, __bit_iterator<vector_bool, true>>;

pub type ValuesInIteratorRangeGenerator_SharedFlag_Iterator_ =
    ValuesInIteratorRangeGenerator_Iterator_<StrongAlias<SharedFlagTag, bool>>;

pub type ValuesInIteratorRangeGenerator_SharedFlag_Iterator__vtable =
    ValuesInIteratorRangeGenerator_Iterator__vtable<StrongAlias<SharedFlagTag, bool>>;

pub type ValuesInIteratorRangeGenerator_MachineRepresentation_Iterator_ =
    ValuesInIteratorRangeGenerator_Iterator_<u8, __wrap_iter<*const u8>>;

pub type ValuesInIteratorRangeGenerator_MachineRepresentation_Iterator__vtable =
    ValuesInIteratorRangeGenerator_Iterator__vtable<u8, __wrap_iter<*const u8>>;

/// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
///
/// Default parameterized test name generator, returns a string containing the
/// integer test parameter index.
pub unsafe fn internal_DefaultParamName_T_384_a79d7<ParamType: Copy>(
    ret: *mut basic_string<i8>,
    info: TestParamInfo<ParamType>,
) {
    to_string_usize(ret, info.index);
}

pub unsafe fn internal_DefaultParamName_T_384_2e593<ParamType: Copy>(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfo<ParamType>,
) {
    to_string_usize(ret, (*info).index);
}

pub unsafe fn TestNotEmpty<T: Copy>(p1: *const T) {}

/// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
///
/// Stores a parameter value and later creates tests parameterized with that
/// value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedTestFactory<TestClass, T> {
    pub base: TestFactoryBase,
    pub parameter_: T,
    pub _of: std::marker::PhantomData<TestClass>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedTestFactory_vtable<TestClass, T> {
    pub destroy: unsafe fn(*mut ParameterizedTestFactory<TestClass, T>),
    pub delete: unsafe fn(*mut ParameterizedTestFactory<TestClass, T>),
    pub CreateTest: unsafe fn(*mut ParameterizedTestFactory<TestClass, T>) -> *mut Test,
    pub _of: std::marker::PhantomData<TestClass>,
}

/// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
///
/// TestMetaFactoryBase is a base class for meta-factories that create
/// test factories for passing into MakeAndRegisterTestInfo function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestMetaFactoryBase_vtable<ParamType, T = ParamType> {
    pub destroy: unsafe fn(*mut TestMetaFactoryBase<ParamType>),
    pub delete: unsafe fn(*mut TestMetaFactoryBase<ParamType>),
    pub CreateTestFactory: unsafe fn(*mut TestMetaFactoryBase<ParamType>, T) -> *mut TestFactoryBase,
    pub _of: std::marker::PhantomData<ParamType>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestMetaFactoryBase<ParamType> {
    pub vptr: *const rt::Table,
    pub _of: std::marker::PhantomData<ParamType>,
}

/// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
///
/// TestMetaFactory creates test factories for passing into
/// MakeAndRegisterTestInfo function. Since MakeAndRegisterTestInfo receives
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestMetaFactory_vtable<TestSuite, T, U = T> {
    pub destroy: unsafe fn(*mut TestMetaFactory<TestSuite, T>),
    pub delete: unsafe fn(*mut TestMetaFactory<TestSuite, T>),
    pub CreateTestFactory: unsafe fn(*mut TestMetaFactory<TestSuite, T>, U) -> *mut TestFactoryBase,
    pub _of: std::marker::PhantomData<(TestSuite, T)>,
}

#[cfg(feature = "unittests")]
pub type TestMetaFactory_224f_vtable =
    TestMetaFactory_vtable<MicrotaskQueueTest_BufferGrowth_Test, MicrotaskQueueTestConfig, u16>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_d5d0_vtable =
    TestMetaFactory_vtable<MicrotaskQueueTest_DetachGlobal_Chain_Test, MicrotaskQueueTestConfig, u16>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_d823_vtable =
    TestMetaFactory_vtable<MicrotaskQueueTest_DetachGlobal_Enqueue_Test, MicrotaskQueueTestConfig, u16>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_6641_vtable =
    TestMetaFactory_vtable<MicrotaskQueueTest_DetachGlobal_HandlerContext_Test, MicrotaskQueueTestConfig, u16>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_108e_vtable =
    TestMetaFactory_vtable<MicrotaskQueueTest_DetachGlobal_InactiveHandler_Test, MicrotaskQueueTestConfig, u16>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_2bc0_vtable = TestMetaFactory_vtable<
    MicrotaskQueueTest_DetachGlobal_PromiseResolveThenableJobTask_Test,
    MicrotaskQueueTestConfig,
    u16,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_c129_vtable = TestMetaFactory_vtable<
    MicrotaskQueueTest_DetachGlobal_ResolveThenableForeignThen_Test,
    MicrotaskQueueTestConfig,
    u16,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_17fa_vtable = TestMetaFactory_vtable<
    MicrotaskQueueTest_DetachGlobal_ResolveThenableNativeThen_Test,
    MicrotaskQueueTestConfig,
    u16,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_da35_vtable =
    TestMetaFactory_vtable<MicrotaskQueueTest_DetachGlobal_Run_Test, MicrotaskQueueTestConfig, u16>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_34b5_vtable =
    TestMetaFactory_vtable<MicrotaskQueueTest_EnqueueAndRun_Test, MicrotaskQueueTestConfig, u16>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_da60_vtable =
    TestMetaFactory_vtable<MicrotaskQueueTest_MicrotasksScope_Test, MicrotaskQueueTestConfig, u16>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_6d65_vtable =
    TestMetaFactory_vtable<MicrotaskQueueTest_PromiseHandlerContext_Test, MicrotaskQueueTestConfig, u16>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_782a_vtable =
    TestMetaFactory_vtable<MicrotaskQueueTest_SetMicrotasksPolicy_Test, MicrotaskQueueTestConfig, u16>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_55c6_vtable =
    TestMetaFactory_vtable<MicrotaskQueueTest_VisitRoot_Test, MicrotaskQueueTestConfig, u16>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_b6e3_vtable =
    TestMetaFactory_vtable<SlotConstraintTest_SlotConstraint_Test, tuple_ParameterType_i32, usize>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_4098_vtable = TestMetaFactory_vtable<
    TurboshaftInstructionSelectorChangeInt32ToInt64Test_ChangeInt32ToInt64WithLoad_Test,
    LoadWithToInt64Extension,
    usize,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_83c1_vtable =
    TestMetaFactory_vtable<TurboshaftInstructionSelectorAddSub128Test_Word64AddSub128Aliasing_Test, AddOrSub128, usize>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_aa98_vtable = TestMetaFactory_vtable<
    TurboshaftInstructionSelectorAddSub128Test_Word64AddSub128Immediate_Test,
    AddOrSub128,
    usize,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_f98c_vtable = TestMetaFactory_vtable<
    TurboshaftInstructionSelectorAddSub128Test_Word64AddSub128UsesSameLoadForBothHalves_Test,
    AddOrSub128,
    usize,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_ba2e_vtable = TestMetaFactory_vtable<
    TurboshaftInstructionSelectorAddSub128Test_Word64AddSub128WithBothMemoryOperands_Test,
    AddOrSub128,
    usize,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_e3a1_vtable = TestMetaFactory_vtable<
    TurboshaftInstructionSelectorAddSub128Test_Word64AddSub128WithMemoryOperandHigh_Test,
    AddOrSub128,
    usize,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_55ef_vtable =
    TestMetaFactory_vtable<TurboshaftInstructionSelectorAddSub128Test_Word64AddSub128_Test, AddOrSub128, usize>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_2a06_vtable =
    TestMetaFactory_vtable<TurboshaftInstructionSelectorPhiTest_Doubleness_Test, MachineType, u16>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_2c8b_vtable =
    TestMetaFactory_vtable<TurboshaftInstructionSelectorPhiTest_Referenceness_Test, MachineType, u16>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_7bef_vtable =
    TestMetaFactory_vtable<TurboshaftInstructionSelectorPhiTest_SingleInput_Test, MachineType, u16>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_d529_vtable =
    TestMetaFactory_vtable<BytecodeGeneratorTest_CompilationMatchesExpectation_Test, path, *mut path>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_29a1_vtable =
    TestMetaFactory_vtable<BytecodeGeneratorTest_ExpectationNonEmpty_Test, path, *mut path>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_defd_vtable =
    TestMetaFactory_vtable<FunctionBodyDecoderTestAtomicInvalidPacked_Array_Test, tuple_ValueType_SharedFlag, usize>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_7e7e_vtable =
    TestMetaFactory_vtable<FunctionBodyDecoderTestAtomicInvalidPacked_Struct_Test, tuple_ValueType_SharedFlag, usize>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_fb7b_vtable =
    TestMetaFactory_vtable<FunctionBodyDecoderTestAtomicInvalid_Array_Test, tuple_ValueType_bool_SharedFlag, usize>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_d563_vtable =
    TestMetaFactory_vtable<FunctionBodyDecoderTestAtomicInvalid_Struct_Test, tuple_ValueType_bool_SharedFlag, usize>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_3308_vtable =
    TestMetaFactory_vtable<FunctionBodyDecoderTestAtomicRMWInvalid_Array_Test, tuple_ValueType_bool_SharedFlag, usize>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_5427_vtable =
    TestMetaFactory_vtable<FunctionBodyDecoderTestAtomicRMWInvalid_Struct_Test, tuple_ValueType_bool_SharedFlag, usize>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_ad8d_vtable = TestMetaFactory_vtable<
    ParameterizedMemoryProtectionTestWithSignalHandling_TestSignalHandler_Test,
    tuple_bool_bool,
    u16,
>;

/// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
///
/// ParameterizedTestSuiteInfoBase is a generic interface
/// to ParameterizedTestSuiteInfo classes. ParameterizedTestSuiteInfoBase
/// accumulates test information provided by TEST_P macro invocations
/// and generators provided by INSTANTIATE_TEST_SUITE_P macro invocations
/// and uses that information to register all resulting test instances
/// in RegisterTests method. The ParameterizeTestSuiteRegistry class holds
/// a collection of pointers to the ParameterizedTestSuiteInfo objects
/// and calls RegisterTests() on each of them when asked.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedTestSuiteInfoBase_vtable {
    pub destroy: unsafe fn(*mut ParameterizedTestSuiteInfoBase),
    pub delete: unsafe fn(*mut ParameterizedTestSuiteInfoBase),
    pub GetTestSuiteName: unsafe fn(*const ParameterizedTestSuiteInfoBase) -> *const basic_string<i8>,
    pub GetTestSuiteTypeId: unsafe fn(*const ParameterizedTestSuiteInfoBase) -> *const rt::c_void,
    pub RegisterTests: unsafe fn(*mut ParameterizedTestSuiteInfoBase),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedTestSuiteInfoBase {
    pub vptr: *const rt::Table,
}

pub static ParameterizedTestSuiteInfoBase_VTABLE: rt::Const<(rt::VTable<ParameterizedTestSuiteInfoBase_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ParameterizedTestSuiteInfoBase_vtable {
            destroy: ParameterizedTestSuiteInfoBase::dtor,
            delete: |p0| unsafe {
                ParameterizedTestSuiteInfoBase::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetTestSuiteName: |p0| rt::pure_virtual(),
            GetTestSuiteTypeId: |p0| rt::pure_virtual(),
            RegisterTests: |p0| rt::pure_virtual(),
        },
    },));

impl ParameterizedTestSuiteInfoBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const ParameterizedTestSuiteInfoBase_VTABLE.0.0.slots as *const rt::Table }
    }
}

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
    pub test_suite_name_: basic_string<i8>,
    pub code_location_: CodeLocation,
    pub tests_: __Cr_vector_a38e9<
        shared_ptr<ParameterizedTestSuiteInfo_TestInfo<TestSuite, T>>,
        allocator<shared_ptr<ParameterizedTestSuiteInfo_TestInfo<TestSuite, T>>>,
    >,
    pub instantiations_: __Cr_vector_a38e9<
        ParameterizedTestSuiteInfo_InstantiationInfo<TestSuite, T>,
        allocator<ParameterizedTestSuiteInfo_InstantiationInfo<TestSuite, T>>,
    >,
    pub _of: std::marker::PhantomData<TestSuite>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedTestSuiteInfo_vtable<TestSuite, T> {
    pub destroy: unsafe fn(*mut ParameterizedTestSuiteInfo<TestSuite, T>),
    pub delete: unsafe fn(*mut ParameterizedTestSuiteInfo<TestSuite, T>),
    pub GetTestSuiteName: unsafe fn(*const ParameterizedTestSuiteInfo<TestSuite, T>) -> *const basic_string<i8>,
    pub GetTestSuiteTypeId: unsafe fn(*const ParameterizedTestSuiteInfo<TestSuite, T>) -> *const rt::c_void,
    pub RegisterTests: unsafe fn(*mut ParameterizedTestSuiteInfo<TestSuite, T>),
    pub _of: std::marker::PhantomData<TestSuite>,
}

impl<TestSuite: Copy, T: Copy> ParameterizedTestSuiteInfo<TestSuite, T> {
    /// INSTANTIATE_TEST_SUITE_P macro uses AddGenerator() to record information
    /// about a generator.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn AddTestSuiteInstantiation(
        this: *mut Self,
        instantiation_name: *mut basic_string<i8>,
        mut func: Option<unsafe fn(*mut ParamGenerator<T>)>,
        mut name_func: Option<unsafe fn(*mut basic_string<i8>, *const TestParamInfo<T>)>,
        mut file: *const i8,
        mut line: i32,
    ) -> i32
    where
        __Cr___split_buffer_03b59<ParameterizedTestSuiteInfo_InstantiationInfo<TestSuite, T>>: rt::Destroy,
    {
        __Cr_vector_a38e9::<
            ParameterizedTestSuiteInfo_InstantiationInfo<TestSuite, T>,
            allocator<ParameterizedTestSuiteInfo_InstantiationInfo<TestSuite, T>>,
        >::emplace_back_string_ref_fn_ref_fn_ref_i8_ptr_ref_i32_ref_109(
            &raw mut (*this).instantiations_,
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
    pub unsafe fn IsValidParamName(name: *const basic_string<i8>) -> bool {
        // Check for empty string
        if <basic_string<i8>>::__Cr_empty_const_672c8(name) {
            return false;
        }
        // Check for invalid characters
        for index in 0..<basic_string<i8>>::__Cr_size_const_a6eef(name) {
            if !IsAlNum(*<basic_string<i8>>::__Cr_op_index_usize_const_95e27(name, index))
                && *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(name, index) as u8 != b'_'
            {
                return false;
            }
        }
        true
    }
}

/// LocalTestInfo structure keeps information about a single test registered
/// with TEST_P macro.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedTestSuiteInfo_TestInfo<TestSuite, T> {
    pub test_base_name: basic_string<i8>,
    pub test_meta_factory:
        __Cr_unique_ptr_3dab3<TestMetaFactoryBase<T>, __Cr_default_delete_b7b17<TestMetaFactoryBase<T>>>,
    pub code_location: CodeLocation,
    pub _of: std::marker::PhantomData<(TestSuite, T)>,
}

impl<TestSuite: Copy, T: Copy> ParameterizedTestSuiteInfo_TestInfo<TestSuite, T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn dtor<U: Copy>(this: *mut Self) {
        CodeLocation::dtor(&raw mut (*this).code_location);
        __Cr_unique_ptr_3dab3::<TestMetaFactoryBase<T>, __Cr_default_delete_b7b17<TestMetaFactoryBase<T>>>::__Cr_dtor_59765::<U>(&raw mut (*this).test_meta_factory);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).test_base_name);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        a_test_base_name: *const i8,
        a_test_meta_factory: *mut TestMetaFactoryBase<T>,
        a_code_location: *mut CodeLocation,
    ) {
        <basic_string<i8>>::ctor_0(&raw mut (*this).test_base_name, a_test_base_name, rt::zeroed!(allocator<i8>));
        (*this).test_meta_factory = __Cr_unique_ptr_3dab3::<
            TestMetaFactoryBase<T>,
            __Cr_default_delete_b7b17<TestMetaFactoryBase<T>>,
        >::new_165(a_test_meta_factory);
        CodeLocation::internal_ctor_CodeLocation_ref_1344c(&raw mut (*this).code_location, a_code_location);
    }
}

/// Records data received from INSTANTIATE_TEST_SUITE_P macros:
///  <Instantiation name, Sequence generator creation function,
///     Name generator function, Source file, Source line>
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedTestSuiteInfo_InstantiationInfo<TestSuite, T> {
    pub name: basic_string<i8>,
    pub generator: Option<unsafe fn(*mut ParamGenerator<T>)>,
    pub name_func: Option<unsafe fn(*mut basic_string<i8>, *const TestParamInfo<T>)>,
    pub file: *const i8,
    pub line: i32,
    pub _of: std::marker::PhantomData<TestSuite>,
}

impl<TestSuite: Copy, T: Copy> ParameterizedTestSuiteInfo_InstantiationInfo<TestSuite, T> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).name, &raw mut (*p1).name);
        (*this).generator = (*p1).generator;
        (*this).name_func = (*p1).name_func;
        (*this).file = (*p1).file;
        (*this).line = (*p1).line;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).name); }

    #[inline]
    pub unsafe fn ctor_string(
        this: *mut Self,
        name_in: *mut basic_string<i8>,
        generator_in: Option<unsafe fn(*mut ParamGenerator<T>)>,
        name_func_in: Option<unsafe fn(*mut basic_string<i8>, *const TestParamInfo<T>)>,
        file_in: *const i8,
        line_in: i32,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).name, name_in);
        (*this).generator = generator_in;
        (*this).name_func = name_func_in;
        (*this).file = file_in;
        (*this).line = line_in;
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
    pub test_suite_infos_: vector_4200,
    pub suite_name_to_info_index_: unordered_map_string_usize,
}

impl ParameterizedTestSuiteRegistry {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { test_suite_infos_: vector_4200::new(), suite_name_to_info_index_: unordered_map_string_usize::new() }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        for test_suite_info in rt::each(
            vector_4200::begin(&raw mut (*this).test_suite_infos_).__i_,
            vector_4200::end(&raw mut (*this).test_suite_infos_).__i_,
        ) {
            if !(*test_suite_info).is_null() {
                ((**(*test_suite_info as *const *const ParameterizedTestSuiteInfoBase_vtable)).delete)(
                    *test_suite_info,
                );
            }
        }
        unordered_map_string_usize::__Cr_dtor_6a15f(&raw mut (*this).suite_name_to_info_index_);
        vector_4200::__Cr_dtor_6810b(&raw mut (*this).test_suite_infos_);
    }

    #[inline]
    pub unsafe fn RegisterTests(this: *mut Self) {
        for test_suite_info in rt::each(
            vector_4200::begin(&raw mut (*this).test_suite_infos_).__i_,
            vector_4200::end(&raw mut (*this).test_suite_infos_).__i_,
        ) {
            ((**(*test_suite_info as *const *const ParameterizedTestSuiteInfoBase_vtable)).RegisterTests)(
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
    pub suites_: map_string_1d64,
}

impl TypeParameterizedTestSuiteRegistry {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { map_string_1d64::ctor(&raw mut (*this).suites_); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { map_string_1d64::__Cr_dtor_4754d(&raw mut (*this).suites_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo {
    pub code_location: CodeLocation,
    pub instantiated: bool,
}

impl rt::Destroy for TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo) {
        TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo::dtor(this)
    }
}

impl TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo {
    #[inline]
    pub unsafe fn internal_ctor_TypeParameterizedTestSuiteInfo_ref_2f68d(this: *mut Self, p1: *const Self) {
        CodeLocation::internal_ctor_CodeLocation_ref_6ea72(
            &raw mut (*this).code_location,
            &raw const (*p1).code_location,
        );
        (*this).instantiated = (*p1).instantiated;
    }

    #[inline]
    pub unsafe fn internal_ctor_TypeParameterizedTestSuiteInfo_ref_4cca3(this: *mut Self, p1: *mut Self) {
        CodeLocation::internal_ctor_CodeLocation_ref_1344c(
            &raw mut (*this).code_location,
            &raw mut (*p1).code_location,
        );
        (*this).instantiated = (*p1).instantiated;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeLocation::dtor(&raw mut (*this).code_location); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, c: *mut CodeLocation) {
        CodeLocation::internal_ctor_CodeLocation_ref_1344c(&raw mut (*this).code_location, c);
        (*this).instantiated = false;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ValueArray_a8cdf<Ts0, T> {
    pub v_: internal_FlatTuple_66f09<Ts0, T>,
    pub _of: std::marker::PhantomData<Ts0>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ValueArray_34225<Ts0, Ts5, T = FlatTupleBase_a9f8> {
    pub v_: internal_FlatTuple_38d85<Ts0, Ts5, T>,
    pub _of: std::marker::PhantomData<(Ts0, Ts5)>,
}

#[cfg(feature = "unittests")]
pub type ValueArray_i32_i32_i32_i32_ed0c = internal_ValueArray_34225<i32, i32, FlatTupleBase_395a>;

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ValueArray_cb361<Ts0, T = FlatTupleBase_563e> {
    pub v_: internal_FlatTuple_9f48f<Ts0, T>,
    pub _of: std::marker::PhantomData<Ts0>,
}

#[cfg(feature = "unittests")]
pub type ValueArray_SharedFlag_SharedFlag =
    internal_ValueArray_a8cdf<StrongAlias<SharedFlagTag, bool>, FlatTupleBase_a441>;

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ValueArray_b7f49<Ts0, T = FlatTupleBase_f06c> {
    pub v_: internal_FlatTuple_6abb3<Ts0, T>,
    pub _of: std::marker::PhantomData<Ts0>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ValueArray_8966d<Ts0, Ts5, T = FlatTupleBase_cb6c> {
    pub v_: internal_FlatTuple_d9169<Ts0, Ts5, T>,
    pub _of: std::marker::PhantomData<(Ts0, Ts5)>,
}

#[cfg(feature = "unittests")]
pub type ValueArray_0687 = internal_ValueArray_8966d<IndependentValueType, IndependentHeapType, FlatTupleBase_0f0a>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CartesianProductGenerator<T0, T1, T, U> {
    pub base: ParamGeneratorInterface<__Cr_tuple_5a701<T0, T1, T>>,
    pub generators_: __Cr_tuple_5a701<ParamGenerator<T0>, ParamGenerator<T1>, U>,
    pub _of: std::marker::PhantomData<(T0, T1, T)>,
}

#[cfg(feature = "unittests")]
pub type CartesianProductGenerator_bool_bool =
    CartesianProductGenerator<bool, bool, __tuple_impl_6eff, __tuple_impl_b216>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CartesianProductGenerator_vtable<T0, T1, T, U> {
    pub destroy: unsafe fn(*mut CartesianProductGenerator<T0, T1, T, U>),
    pub delete: unsafe fn(*mut CartesianProductGenerator<T0, T1, T, U>),
    pub Begin: unsafe fn(
        *const CartesianProductGenerator<T0, T1, T, U>,
    ) -> *mut ParamIteratorInterface<__Cr_tuple_5a701<T0, T1, T>>,
    pub End: unsafe fn(
        *const CartesianProductGenerator<T0, T1, T, U>,
    ) -> *mut ParamIteratorInterface<__Cr_tuple_5a701<T0, T1, T>>,
    pub _of: std::marker::PhantomData<(T0, T1, T)>,
}

#[cfg(feature = "unittests")]
pub type CartesianProductGenerator_bool_bool_vtable =
    CartesianProductGenerator_vtable<bool, bool, __tuple_impl_6eff, __tuple_impl_b216>;

#[cfg(feature = "unittests")]
pub type CartesianProductGenerator_i32_TestCaseData =
    CartesianProductGenerator<i32, TestCaseData, __tuple_impl_fb7f, __tuple_impl_a9e2>;

#[cfg(feature = "unittests")]
pub type CartesianProductGenerator_i32_TestCaseData_vtable =
    CartesianProductGenerator_vtable<i32, TestCaseData, __tuple_impl_fb7f, __tuple_impl_a9e2>;

#[cfg(feature = "unittests")]
pub type CartesianProductGenerator_e4aa =
    CartesianProductGenerator<MachineRepresentation, tuple_016c, __tuple_impl_0ea6, __tuple_impl_a31b>;

#[cfg(feature = "unittests")]
pub type CartesianProductGenerator_e4aa_vtable =
    CartesianProductGenerator_vtable<MachineRepresentation, tuple_016c, __tuple_impl_0ea6, __tuple_impl_a31b>;

#[cfg(feature = "unittests")]
pub type CartesianProductGenerator_67a1 =
    CartesianProductGenerator<MachineRepresentation, MachineType, __tuple_impl_6726, __tuple_impl_2e16>;

#[cfg(feature = "unittests")]
pub type CartesianProductGenerator_67a1_vtable =
    CartesianProductGenerator_vtable<MachineRepresentation, MachineType, __tuple_impl_6726, __tuple_impl_2e16>;

#[cfg(feature = "unittests")]
pub type CartesianProductGenerator_c2f0 =
    CartesianProductGenerator<MachineRepresentation, WriteBarrierKind, __tuple_impl_e850, __tuple_impl_61f3>;

#[cfg(feature = "unittests")]
pub type CartesianProductGenerator_c2f0_vtable =
    CartesianProductGenerator_vtable<MachineRepresentation, WriteBarrierKind, __tuple_impl_e850, __tuple_impl_61f3>;

#[cfg(feature = "unittests")]
pub type CartesianProductGenerator_ParameterType_i32 =
    CartesianProductGenerator<ParameterType, i32, __tuple_impl_cf36, __tuple_impl_9678>;

#[cfg(feature = "unittests")]
pub type CartesianProductGenerator_ParameterType_i32_vtable =
    CartesianProductGenerator_vtable<ParameterType, i32, __tuple_impl_cf36, __tuple_impl_9678>;

#[cfg(feature = "unittests")]
pub type CartesianProductGenerator_ValueType_SharedFlag =
    CartesianProductGenerator<ValueType, StrongAlias<SharedFlagTag, bool>, __tuple_impl_ba7c, __tuple_impl_5574>;

#[cfg(feature = "unittests")]
pub type CartesianProductGenerator_ValueType_SharedFlag_vtable =
    CartesianProductGenerator_vtable<ValueType, StrongAlias<SharedFlagTag, bool>, __tuple_impl_ba7c, __tuple_impl_5574>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CartesianProductGenerator_IteratorImpl<T0, T1, T, U> {
    pub base: ParamIteratorInterface<__Cr_tuple_5a701<T0, T1, T>>,
    pub base_: *const ParamGeneratorInterface<__Cr_tuple_5a701<T0, T1, T>>,
    pub begin_: __Cr_tuple_5a701<ParamIterator<T0>, ParamIterator<T1>, U>,
    pub end_: __Cr_tuple_5a701<ParamIterator<T0>, ParamIterator<T1>, U>,
    pub current_: __Cr_tuple_5a701<ParamIterator<T0>, ParamIterator<T1>, U>,
    pub current_value_: shared_ptr<__Cr_tuple_5a701<T0, T1, T>>,
    pub _of: std::marker::PhantomData<(T0, T1, T)>,
}

#[cfg(feature = "unittests")]
pub type CartesianProductGenerator_bool_bool_IteratorImpl_integer_sequence_usize_0_1 =
    CartesianProductGenerator_IteratorImpl<bool, bool, __tuple_impl_6eff, __tuple_impl_93ac>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CartesianProductGenerator_IteratorImpl_vtable<T0, T1, T, U> {
    pub destroy: unsafe fn(*mut CartesianProductGenerator_IteratorImpl<T0, T1, T, U>),
    pub delete: unsafe fn(*mut CartesianProductGenerator_IteratorImpl<T0, T1, T, U>),
    pub BaseGenerator: unsafe fn(
        *const CartesianProductGenerator_IteratorImpl<T0, T1, T, U>,
    ) -> *const ParamGeneratorInterface<__Cr_tuple_5a701<T0, T1, T>>,
    pub Advance: unsafe fn(*mut CartesianProductGenerator_IteratorImpl<T0, T1, T, U>),
    pub Clone_: unsafe fn(
        *const CartesianProductGenerator_IteratorImpl<T0, T1, T, U>,
    ) -> *mut ParamIteratorInterface<__Cr_tuple_5a701<T0, T1, T>>,
    pub Current:
        unsafe fn(*const CartesianProductGenerator_IteratorImpl<T0, T1, T, U>) -> *const __Cr_tuple_5a701<T0, T1, T>,
    pub Equals: unsafe fn(
        *const CartesianProductGenerator_IteratorImpl<T0, T1, T, U>,
        *const ParamIteratorInterface<__Cr_tuple_5a701<T0, T1, T>>,
    ) -> bool,
    pub _of: std::marker::PhantomData<(T0, T1)>,
}

#[cfg(feature = "unittests")]
pub type CartesianProductGenerator_bool_bool_IteratorImpl_integer_sequence_usize_0_1_vtable =
    CartesianProductGenerator_IteratorImpl_vtable<bool, bool, __tuple_impl_6eff, __tuple_impl_93ac>;

#[cfg(feature = "unittests")]
pub type CartesianProductGenerator_i32_TestCaseData_IteratorImpl_integer_sequence_usize_0_1 =
    CartesianProductGenerator_IteratorImpl<i32, TestCaseData, __tuple_impl_fb7f, __tuple_impl_f856>;

#[cfg(feature = "unittests")]
pub type CartesianProductGenerator_i32_TestCaseData_IteratorImpl_integer_sequence_usize_0_1_vtable =
    CartesianProductGenerator_IteratorImpl_vtable<i32, TestCaseData, __tuple_impl_fb7f, __tuple_impl_f856>;

#[cfg(feature = "unittests")]
pub type CartesianProductGenerator_e4aa_IteratorImpl_integer_sequence_usize_0_1 =
    CartesianProductGenerator_IteratorImpl<MachineRepresentation, tuple_016c, __tuple_impl_0ea6, __tuple_impl_8fc7>;

#[cfg(feature = "unittests")]
pub type CartesianProductGenerator_e4aa_IteratorImpl_integer_sequence_usize_0_1_vtable =
    CartesianProductGenerator_IteratorImpl_vtable<
        MachineRepresentation,
        tuple_016c,
        __tuple_impl_0ea6,
        __tuple_impl_8fc7,
    >;

#[cfg(feature = "unittests")]
pub type CartesianProductGenerator_67a1_IteratorImpl_integer_sequence_usize_0_1 =
    CartesianProductGenerator_IteratorImpl<MachineRepresentation, MachineType, __tuple_impl_6726, __tuple_impl_4a60>;

#[cfg(feature = "unittests")]
pub type CartesianProductGenerator_67a1_IteratorImpl_integer_sequence_usize_0_1_vtable =
    CartesianProductGenerator_IteratorImpl_vtable<
        MachineRepresentation,
        MachineType,
        __tuple_impl_6726,
        __tuple_impl_4a60,
    >;

#[cfg(feature = "unittests")]
pub type CartesianProductGenerator_c2f0_IteratorImpl_integer_sequence_usize_0_1 =
    CartesianProductGenerator_IteratorImpl<
        MachineRepresentation,
        WriteBarrierKind,
        __tuple_impl_e850,
        __tuple_impl_4bb0,
    >;

#[cfg(feature = "unittests")]
pub type CartesianProductGenerator_c2f0_IteratorImpl_integer_sequence_usize_0_1_vtable =
    CartesianProductGenerator_IteratorImpl_vtable<
        MachineRepresentation,
        WriteBarrierKind,
        __tuple_impl_e850,
        __tuple_impl_4bb0,
    >;

#[cfg(feature = "unittests")]
pub type CartesianProductGenerator_ParameterType_i32_IteratorImpl_integer_sequence_usize_0_1 =
    CartesianProductGenerator_IteratorImpl<ParameterType, i32, __tuple_impl_cf36, __tuple_impl_e5b3>;

#[cfg(feature = "unittests")]
pub type CartesianProductGenerator_ParameterType_i32_IteratorImpl_integer_sequence_usize_0_1_vtable =
    CartesianProductGenerator_IteratorImpl_vtable<ParameterType, i32, __tuple_impl_cf36, __tuple_impl_e5b3>;

#[cfg(feature = "unittests")]
pub type CartesianProductGenerator_ValueType_SharedFlag_IteratorImpl_integer_sequence_usize_0_1 =
    CartesianProductGenerator_IteratorImpl<
        ValueType,
        StrongAlias<SharedFlagTag, bool>,
        __tuple_impl_ba7c,
        __tuple_impl_41a1,
    >;

#[cfg(feature = "unittests")]
pub type CartesianProductGenerator_ValueType_SharedFlag_IteratorImpl_integer_sequence_usize_0_1_vtable =
    CartesianProductGenerator_IteratorImpl_vtable<
        ValueType,
        StrongAlias<SharedFlagTag, bool>,
        __tuple_impl_ba7c,
        __tuple_impl_41a1,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_CartesianProductHolder_283b1<Gen0, Gen1, T> {
    pub generators_: __Cr_tuple_5a701<Gen0, Gen1, T>,
    pub _of: std::marker::PhantomData<(Gen0, Gen1)>,
}

#[cfg(feature = "unittests")]
pub type CartesianProductHolder_bf7d =
    internal_CartesianProductHolder_283b1<ParamGenerator<bool>, ParamGenerator<bool>, __tuple_impl_b216>;

#[cfg(feature = "unittests")]
pub type CartesianProductHolder_18ad =
    internal_CartesianProductHolder_283b1<ParamGenerator<u8>, CartesianProductHolder_7e77, __tuple_impl_a0af>;

#[cfg(feature = "unittests")]
pub type CartesianProductHolder_be97 =
    internal_CartesianProductHolder_283b1<ParamGenerator<u8>, ParamGenerator<MachineType>, __tuple_impl_2e16>;

#[cfg(feature = "unittests")]
pub type CartesianProductHolder_7e77 = internal_CartesianProductHolder_283b1<
    ParamGenerator<u8>,
    internal_ValueArray_a8cdf<WriteBarrierKind, FlatTupleBase_15f7>,
    __tuple_impl_18a7,
>;

#[cfg(feature = "unittests")]
pub type CartesianProductHolder_66c7 =
    internal_CartesianProductHolder_283b1<ParamGenerator<i32>, ParamGenerator<i32>, __tuple_impl_9678>;

#[cfg(feature = "unittests")]
pub type CartesianProductHolder_c81c = internal_CartesianProductHolder_283b1<
    internal_ValueArray_cb361<i32, FlatTupleBase_888a>,
    ParamGenerator<TestCaseData>,
    __tuple_impl_3997,
>;

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_CartesianProductHolder_9a64f<Gen0, T = __tuple_impl_fff3> {
    pub generators_: __Cr_tuple_5e5fd<
        Gen0,
        internal_ValueArray_a8cdf<bool, FlatTupleBase_64b5>,
        internal_ValueArray_a8cdf<bool, FlatTupleBase_64b5>,
        T,
    >,
    pub _of: std::marker::PhantomData<Gen0>,
}

#[cfg(feature = "unittests")]
pub type CartesianProductHolder_4bcd =
    internal_CartesianProductHolder_283b1<ValueArray_0687, ValueArray_SharedFlag_SharedFlag, __tuple_impl_54c6>;

#[cfg(feature = "unittests")]
pub type CartesianProductHolder_0963 = internal_CartesianProductHolder_9a64f<
    internal_ValueArray_34225<IndependentValueType, IndependentHeapType>,
    __tuple_impl_1de0,
>;

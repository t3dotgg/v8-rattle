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

use crate::lib::__filesystem::path::path;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{__Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3, __Cr_unique_ptr_b9cf3};
use crate::lib::__split_buffer::__Cr___split_buffer_03b59;
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector_4200};
use crate::lib::map::map_string_1d64;
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_273e7, __Cr_tuple_5e5fd};
use crate::lib::unordered_map::unordered_map_string_usize;
use crate::opaque::SharedFlagTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::compiler::simplified_operator::ElementAccess;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::runtime::runtime::Runtime_FunctionId;
use crate::src::wasm::value_type::{IndependentHeapType, IndependentValueType, ValueType};
use crate::src::wasm::wasm_module::AddressType;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::Test;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase, internal_FlatTuple_38d85, internal_FlatTuple_66f09, internal_FlatTuple_6abb3,
    internal_FlatTuple_9f48f, internal_FlatTuple_d9169,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::IsAlNum;
use crate::third_party::libc__::src::src::string::to_string_usize;
#[cfg(feature = "unittests")]
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_SharedFlag_ptr;
#[cfg(feature = "unittests")]
use crate::lib::__vector::vector::vector_SharedFlag;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    tuple_016c, tuple_ParameterType_i32, tuple_ValueType_SharedFlag, tuple_ValueType_bool_SharedFlag, tuple_bool_bool,
    tuple_ce01, tuple_d5eb, tuple_i32_TestCaseData,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::utils::random_number_generator_unittest::{
    RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test,
    RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test,
    RandomNumberGeneratorTest_NextIntWithMaxValue_Test, RandomNumberGeneratorTest_NextSample0_Test,
    RandomNumberGeneratorTest_NextSample1_Test, RandomNumberGeneratorTest_NextSampleHalf_Test,
    RandomNumberGeneratorTest_NextSampleLessThanHalf_Test, RandomNumberGeneratorTest_NextSampleMax_Test,
    RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test, RandomNumberGeneratorTest_NextSampleSlow0_Test,
    RandomNumberGeneratorTest_NextSampleSlow1_Test, RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test,
    RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test, RandomNumberGeneratorTest_NextSampleSlowExcluded_Test,
    RandomNumberGeneratorTest_NextSampleSlowHalf_Test, RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test,
    RandomNumberGeneratorTest_NextSampleSlowMax_Test, RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::backend::turboshaft_instruction_selector_unittest::{
    TurboshaftInstructionSelectorPhiTest_Doubleness_Test, TurboshaftInstructionSelectorPhiTest_Referenceness_Test,
    TurboshaftInstructionSelectorPhiTest_SingleInput_Test,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::common_operator_unittest::{
    CommonSharedOperatorTest_InstancesAreGloballyShared_Test, CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test,
    CommonSharedOperatorTest_OpcodeIsCorrect_Test, CommonSharedOperatorTest_Properties_Test, SharedOperator,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::js_operator_unittest::{
    JSSharedOperatorTest_InstancesAreGloballyShared_Test, JSSharedOperatorTest_NumberOfInputsAndOutputs_Test,
    JSSharedOperatorTest_OpcodeIsCorrect_Test, JSSharedOperatorTest_Properties_Test,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::machine_operator_unittest::{
    MachineLoadOperatorTest_InstancesAreGloballyShared_Test, MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test,
    MachineLoadOperatorTest_OpcodeIsCorrect_Test, MachineLoadOperatorTest_ParameterIsCorrect_Test,
    MachineStoreOperatorTest_InstancesAreGloballyShared_Test, MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test,
    MachineStoreOperatorTest_OpcodeIsCorrect_Test, MachineStoreOperatorTest_ParameterIsCorrect_Test,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::{
    ParameterType, SlotConstraintTest_SlotConstraint_Test,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::simplified_operator_unittest::{
    PureOperator, SimplifiedElementAccessOperatorTest_LoadElement_Test,
    SimplifiedElementAccessOperatorTest_StoreElement_Test, SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test,
    SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test, SimplifiedPureOperatorTest_OpcodeIsCorrect_Test,
    SimplifiedPureOperatorTest_Properties_Test,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{
    BoundedLoop, BoundedPartialLoop, LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test,
    LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test,
    LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test,
    LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants, TurboshaftInstructionSelectorAddSub128Test_Word64AddSub128Aliasing_Test,
    TurboshaftInstructionSelectorAddSub128Test_Word64AddSub128Immediate_Test,
    TurboshaftInstructionSelectorAddSub128Test_Word64AddSub128UsesSameLoadForBothHalves_Test,
    TurboshaftInstructionSelectorAddSub128Test_Word64AddSub128WithBothMemoryOperands_Test,
    TurboshaftInstructionSelectorAddSub128Test_Word64AddSub128WithMemoryOperandHigh_Test,
    TurboshaftInstructionSelectorAddSub128Test_Word64AddSub128_Test,
    TurboshaftInstructionSelectorBranchIfOverflowTest_BranchIfNotZeroWithParameters_Test,
    TurboshaftInstructionSelectorBranchIfOverflowTest_BranchIfOverflowWithLoop_Test,
    TurboshaftInstructionSelectorBranchIfOverflowTest_BranchIfZeroWithParameters_Test,
    TurboshaftInstructionSelectorChangeInt32ToInt64Test_ChangeInt32ToInt64WithLoad_Test,
    TurboshaftInstructionSelectorChangeUint32ToUint64Test_ChangeUint32ToUint64_Test,
    TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test_Parameter_Test,
    TurboshaftInstructionSelectorMemoryAccessTest_LoadWithParameters_Test,
    TurboshaftInstructionSelectorMemoryAccessTest_StoreWithParameters_Test,
    TurboshaftInstructionSelectorSIMDArchShuffleTest_SIMDArchShuffle_Test,
    TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest_SIMDShuffleWithZeroInputTest_Test,
    TurboshaftInstructionSelectorSIMDSwizzleConstantTest_SimdSwizzleConstant_Test,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    __tuple_impl_0ea6, __tuple_impl_18a7, __tuple_impl_2e16, __tuple_impl_3997, __tuple_impl_41a1, __tuple_impl_4a60,
    __tuple_impl_4bb0, __tuple_impl_54c6, __tuple_impl_5574, __tuple_impl_61f3, __tuple_impl_6726, __tuple_impl_6eff,
    __tuple_impl_8fc7, __tuple_impl_93ac, __tuple_impl_9678, __tuple_impl_a0af, __tuple_impl_a31b, __tuple_impl_a9e2,
    __tuple_impl_b216, __tuple_impl_ba7c, __tuple_impl_cf36, __tuple_impl_e5b3, __tuple_impl_e850, __tuple_impl_f856,
    __tuple_impl_fb7f,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    FlatTupleBase_0f0a, FlatTupleBase_15f7, FlatTupleBase_395a, FlatTupleBase_64b5, FlatTupleBase_888a,
    FlatTupleBase_a441, FlatTupleBase_a9f8, FlatTupleBase_cb6c,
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
use crate::test_::unittests::flags::flag_definitions_unittest::{
    ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test,
    ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test, FlagAndName,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::bytecode_generator_unittest::{
    BytecodeGeneratorTest_CompilationMatchesExpectation_Test, BytecodeGeneratorTest_ExpectationNonEmpty_Test,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::source_positions_unittest::{
    SourcePositionTest_SourcePositionsEquivalent_Test, TestCaseData,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::sandbox::bytecode_verifier_unittest::BytecodeVerifierForbiddenRuntimeFunctionTest_Basic_Test;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::function_body_decoder_unittest::{
    FunctionBodyDecoderTestAtomicInvalidPacked_Array_Test, FunctionBodyDecoderTestAtomicInvalidPacked_Struct_Test,
    FunctionBodyDecoderTestAtomicInvalid_Array_Test, FunctionBodyDecoderTestAtomicInvalid_Struct_Test,
    FunctionBodyDecoderTestAtomicRMWInvalid_Array_Test, FunctionBodyDecoderTestAtomicRMWInvalid_Struct_Test,
    FunctionBodyDecoderTestOnBothMemoryTypes_64BitOffsetOnMemory32_Test,
    FunctionBodyDecoderTestOnBothMemoryTypes_64BitOffsetOnMemory64_Test,
    FunctionBodyDecoderTestOnBothMemoryTypes_AddressTypes_Test,
    FunctionBodyDecoderTestOnBothMemoryTypes_CopyDifferentMemTypes_Test,
    FunctionBodyDecoderTestOnBothMemoryTypes_MemoryGrow_Test, FunctionBodyDecoderTestOnBothMemoryTypes_MemorySize_Test,
    FunctionBodyDecoderTestTable64_Table64CallIndirect_Test,
    FunctionBodyDecoderTestTable64_Table64CopyDifferentTypes_Test, FunctionBodyDecoderTestTable64_Table64Copy_Test,
    FunctionBodyDecoderTestTable64_Table64Fill_Test, FunctionBodyDecoderTestTable64_Table64Get_Test,
    FunctionBodyDecoderTestTable64_Table64Grow_Test, FunctionBodyDecoderTestTable64_Table64Init_Test,
    FunctionBodyDecoderTestTable64_Table64ReturnCallIndirect_Test, FunctionBodyDecoderTestTable64_Table64Set_Test,
    FunctionBodyDecoderTestTable64_Table64Size_Test,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::memory_protection_unittest::ParameterizedMemoryProtectionTestWithSignalHandling_TestSignalHandler_Test;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::trap_handler_native_unittest::{
    TrapHandlerStyle, TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test,
    TrapHandlerTest_TestCrashInWasmWrongCrashType_Test, TrapHandlerTest_TestReleaseHandlerData_Test,
    TrapHandlerTest_TestTrapHandlerRecovery_Test,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_usecounters::{
    CompileType, WasmUseCounterTest_Memory64AndRefTypes_Test, WasmUseCounterTest_Memory64_Test,
    WasmUseCounterTest_Memory64_Twice_Test, WasmUseCounterTest_RefTest_Test, WasmUseCounterTest_SimpleModule_Test,
    WasmUseCounterTest_StructNew_Test,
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
pub struct ValuesInIteratorRangeGenerator<T, U> {
    pub base: ParamGeneratorInterface<T>,
    pub container_: U,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValuesInIteratorRangeGenerator_vtable<T, U> {
    pub destroy: unsafe fn(*mut ValuesInIteratorRangeGenerator<T, U>),
    pub delete: unsafe fn(*mut ValuesInIteratorRangeGenerator<T, U>),
    pub Begin: unsafe fn(*const ValuesInIteratorRangeGenerator<T, U>) -> *mut ParamIteratorInterface<T>,
    pub End: unsafe fn(*const ValuesInIteratorRangeGenerator<T, U>) -> *mut ParamIteratorInterface<T>,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_SharedFlag =
    ValuesInIteratorRangeGenerator<StrongAlias<SharedFlagTag, bool>, vector_SharedFlag>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_SharedFlag_vtable =
    ValuesInIteratorRangeGenerator_vtable<StrongAlias<SharedFlagTag, bool>, vector_SharedFlag>;

/// class ValuesInIteratorRangeGenerator::Iterator
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValuesInIteratorRangeGenerator_Iterator_<T, U> {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValuesInIteratorRangeGenerator_Iterator__vtable<T, U> {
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

pub type ValuesInIteratorRangeGenerator_i32_Iterator_ =
    ValuesInIteratorRangeGenerator_Iterator_<i32, __wrap_iter<*const i32>>;

pub type ValuesInIteratorRangeGenerator_i32_Iterator__vtable =
    ValuesInIteratorRangeGenerator_Iterator__vtable<i32, __wrap_iter<*const i32>>;

pub type ValuesInIteratorRangeGenerator_path_Iterator_ =
    ValuesInIteratorRangeGenerator_Iterator_<path, __wrap_iter<*const path>>;

pub type ValuesInIteratorRangeGenerator_path_Iterator__vtable =
    ValuesInIteratorRangeGenerator_Iterator__vtable<path, __wrap_iter<*const path>>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_SharedFlag_Iterator_ =
    ValuesInIteratorRangeGenerator_Iterator_<StrongAlias<SharedFlagTag, bool>, __wrap_iter_const_SharedFlag_ptr>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_SharedFlag_Iterator__vtable =
    ValuesInIteratorRangeGenerator_Iterator__vtable<StrongAlias<SharedFlagTag, bool>, __wrap_iter_const_SharedFlag_ptr>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_FlagAndName_Iterator_ =
    ValuesInIteratorRangeGenerator_Iterator_<FlagAndName, __wrap_iter<*const FlagAndName>>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_FlagAndName_Iterator__vtable =
    ValuesInIteratorRangeGenerator_Iterator__vtable<FlagAndName, __wrap_iter<*const FlagAndName>>;

pub type ValuesInIteratorRangeGenerator_MachineRepresentation_Iterator_ =
    ValuesInIteratorRangeGenerator_Iterator_<u8, __wrap_iter<*const u8>>;

pub type ValuesInIteratorRangeGenerator_MachineRepresentation_Iterator__vtable =
    ValuesInIteratorRangeGenerator_Iterator__vtable<u8, __wrap_iter<*const u8>>;

pub type ValuesInIteratorRangeGenerator_MachineType_Iterator_ =
    ValuesInIteratorRangeGenerator_Iterator_<MachineType, __wrap_iter<*const MachineType>>;

pub type ValuesInIteratorRangeGenerator_MachineType_Iterator__vtable =
    ValuesInIteratorRangeGenerator_Iterator__vtable<MachineType, __wrap_iter<*const MachineType>>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_MicrotaskQueueTestConfig_Iterator_ =
    ValuesInIteratorRangeGenerator_Iterator_<MicrotaskQueueTestConfig, __wrap_iter<*const MicrotaskQueueTestConfig>>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_MicrotaskQueueTestConfig_Iterator__vtable =
    ValuesInIteratorRangeGenerator_Iterator__vtable<
        MicrotaskQueueTestConfig,
        __wrap_iter<*const MicrotaskQueueTestConfig>,
    >;

pub type ValuesInIteratorRangeGenerator_ElementAccess_Iterator_ =
    ValuesInIteratorRangeGenerator_Iterator_<ElementAccess, __wrap_iter<*const ElementAccess>>;

pub type ValuesInIteratorRangeGenerator_ElementAccess_Iterator__vtable =
    ValuesInIteratorRangeGenerator_Iterator__vtable<ElementAccess, __wrap_iter<*const ElementAccess>>;

#[cfg(feature = "unittests")]
pub type internal_ValuesInIteratorRangeGenerator_SharedOperator_Iterator__9349c =
    ValuesInIteratorRangeGenerator_Iterator_<SharedOperator, __wrap_iter<*const SharedOperator>>;

#[cfg(feature = "unittests")]
pub type internal_ValuesInIteratorRangeGenerator_SharedOperator_Iterator__vtable_c4368 =
    ValuesInIteratorRangeGenerator_Iterator__vtable<SharedOperator, __wrap_iter<*const SharedOperator>>;

#[cfg(feature = "unittests")]
pub type internal_ValuesInIteratorRangeGenerator_SharedOperator_Iterator__5fc5a =
    ValuesInIteratorRangeGenerator_Iterator_<
        crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
        __wrap_iter<*const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>,
    >;

#[cfg(feature = "unittests")]
pub type internal_ValuesInIteratorRangeGenerator_SharedOperator_Iterator__vtable_bdb3d =
    ValuesInIteratorRangeGenerator_Iterator__vtable<
        crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
        __wrap_iter<*const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>,
    >;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_PureOperator_Iterator_ =
    ValuesInIteratorRangeGenerator_Iterator_<PureOperator, __wrap_iter<*const PureOperator>>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_PureOperator_Iterator__vtable =
    ValuesInIteratorRangeGenerator_Iterator__vtable<PureOperator, __wrap_iter<*const PureOperator>>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_BinaryOperation_Iterator_ =
    ValuesInIteratorRangeGenerator_Iterator_<BinaryOperation, __wrap_iter<*const BinaryOperation>>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_BinaryOperation_Iterator__vtable =
    ValuesInIteratorRangeGenerator_Iterator__vtable<BinaryOperation, __wrap_iter<*const BinaryOperation>>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_LoadWithToInt64Extension_Iterator_ =
    ValuesInIteratorRangeGenerator_Iterator_<LoadWithToInt64Extension, __wrap_iter<*const LoadWithToInt64Extension>>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_LoadWithToInt64Extension_Iterator__vtable =
    ValuesInIteratorRangeGenerator_Iterator__vtable<
        LoadWithToInt64Extension,
        __wrap_iter<*const LoadWithToInt64Extension>,
    >;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_MachInst2_Iterator_ =
    ValuesInIteratorRangeGenerator_Iterator_<MachInst2, __wrap_iter<*const MachInst2>>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_MachInst2_Iterator__vtable =
    ValuesInIteratorRangeGenerator_Iterator__vtable<MachInst2, __wrap_iter<*const MachInst2>>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_MemoryAccess_Iterator_ =
    ValuesInIteratorRangeGenerator_Iterator_<MemoryAccess, __wrap_iter<*const MemoryAccess>>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_MemoryAccess_Iterator__vtable =
    ValuesInIteratorRangeGenerator_Iterator__vtable<MemoryAccess, __wrap_iter<*const MemoryAccess>>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_AddOrSub128_Iterator_ =
    ValuesInIteratorRangeGenerator_Iterator_<AddOrSub128, __wrap_iter<*const AddOrSub128>>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_AddOrSub128_Iterator__vtable =
    ValuesInIteratorRangeGenerator_Iterator__vtable<AddOrSub128, __wrap_iter<*const AddOrSub128>>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_ArchShuffle_Iterator_ =
    ValuesInIteratorRangeGenerator_Iterator_<ArchShuffle, __wrap_iter<*const ArchShuffle>>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_ArchShuffle_Iterator__vtable =
    ValuesInIteratorRangeGenerator_Iterator__vtable<ArchShuffle, __wrap_iter<*const ArchShuffle>>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_BoundedLoop_Iterator_ =
    ValuesInIteratorRangeGenerator_Iterator_<BoundedLoop, __wrap_iter<*const BoundedLoop>>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_BoundedLoop_Iterator__vtable =
    ValuesInIteratorRangeGenerator_Iterator__vtable<BoundedLoop, __wrap_iter<*const BoundedLoop>>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_BoundedPartialLoop_Iterator_ =
    ValuesInIteratorRangeGenerator_Iterator_<BoundedPartialLoop, __wrap_iter<*const BoundedPartialLoop>>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_BoundedPartialLoop_Iterator__vtable =
    ValuesInIteratorRangeGenerator_Iterator__vtable<BoundedPartialLoop, __wrap_iter<*const BoundedPartialLoop>>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_OverflowBinopOp_Iterator_ =
    ValuesInIteratorRangeGenerator_Iterator_<OverflowBinopOp, __wrap_iter<*const OverflowBinopOp>>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_OverflowBinopOp_Iterator__vtable =
    ValuesInIteratorRangeGenerator_Iterator__vtable<OverflowBinopOp, __wrap_iter<*const OverflowBinopOp>>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_ShuffleWithZeroInput_Iterator_ =
    ValuesInIteratorRangeGenerator_Iterator_<ShuffleWithZeroInput, __wrap_iter<*const ShuffleWithZeroInput>>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_ShuffleWithZeroInput_Iterator__vtable =
    ValuesInIteratorRangeGenerator_Iterator__vtable<ShuffleWithZeroInput, __wrap_iter<*const ShuffleWithZeroInput>>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_SwizzleConstants_Iterator_ =
    ValuesInIteratorRangeGenerator_Iterator_<SwizzleConstants, __wrap_iter<*const SwizzleConstants>>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_SwizzleConstants_Iterator__vtable =
    ValuesInIteratorRangeGenerator_Iterator__vtable<SwizzleConstants, __wrap_iter<*const SwizzleConstants>>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_TestCaseData_Iterator_ =
    ValuesInIteratorRangeGenerator_Iterator_<TestCaseData, __wrap_iter<*const TestCaseData>>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_TestCaseData_Iterator__vtable =
    ValuesInIteratorRangeGenerator_Iterator__vtable<TestCaseData, __wrap_iter<*const TestCaseData>>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_CompileType_Iterator_ =
    ValuesInIteratorRangeGenerator_Iterator_<CompileType, __wrap_iter<*const u32>>;

#[cfg(feature = "unittests")]
pub type ValuesInIteratorRangeGenerator_CompileType_Iterator__vtable =
    ValuesInIteratorRangeGenerator_Iterator__vtable<CompileType, __wrap_iter<*const u32>>;

pub type ValuesInIteratorRangeGenerator_ValueType_Iterator_ =
    ValuesInIteratorRangeGenerator_Iterator_<ValueType, __wrap_iter<*const ValueType>>;

pub type ValuesInIteratorRangeGenerator_ValueType_Iterator__vtable =
    ValuesInIteratorRangeGenerator_Iterator__vtable<ValueType, __wrap_iter<*const ValueType>>;

/// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
///
/// Default parameterized test name generator, returns a string containing the
/// integer test parameter index.
pub unsafe fn internal_DefaultParamName_T_384_a79d7<ParamType: Copy>(ret: *mut string, info: TestParamInfo<ParamType>) {
    to_string_usize(ret, info.index);
}

pub unsafe fn internal_DefaultParamName_T_384_2e593<ParamType: Copy>(
    ret: *mut string,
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
pub struct TestMetaFactoryBase_vtable<ParamType, T> {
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
pub struct TestMetaFactory_vtable<TestSuite, T, U> {
    pub destroy: unsafe fn(*mut TestMetaFactory<TestSuite, T>),
    pub delete: unsafe fn(*mut TestMetaFactory<TestSuite, T>),
    pub CreateTestFactory: unsafe fn(*mut TestMetaFactory<TestSuite, T>, U) -> *mut TestFactoryBase,
    pub _of: std::marker::PhantomData<(TestSuite, T)>,
}

#[cfg(feature = "unittests")]
pub type TestMetaFactory_6466_vtable =
    TestMetaFactory_vtable<RandomNumberGeneratorTest_NextBooleanReturnsFalseOrTrue_Test, i32, i32>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_2044_vtable =
    TestMetaFactory_vtable<RandomNumberGeneratorTest_NextDoubleReturnsValueBetween0And1_Test, i32, i32>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_f60b_vtable =
    TestMetaFactory_vtable<RandomNumberGeneratorTest_NextIntWithMaxValue_Test, i32, i32>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_db47_vtable = TestMetaFactory_vtable<RandomNumberGeneratorTest_NextSample0_Test, i32, i32>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_ca2f_vtable = TestMetaFactory_vtable<RandomNumberGeneratorTest_NextSample1_Test, i32, i32>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_4be5_vtable = TestMetaFactory_vtable<RandomNumberGeneratorTest_NextSampleHalf_Test, i32, i32>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_bdf4_vtable =
    TestMetaFactory_vtable<RandomNumberGeneratorTest_NextSampleLessThanHalf_Test, i32, i32>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_667e_vtable = TestMetaFactory_vtable<RandomNumberGeneratorTest_NextSampleMax_Test, i32, i32>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_082d_vtable =
    TestMetaFactory_vtable<RandomNumberGeneratorTest_NextSampleMoreThanHalf_Test, i32, i32>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_30ca_vtable = TestMetaFactory_vtable<RandomNumberGeneratorTest_NextSampleSlow0_Test, i32, i32>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_43c1_vtable = TestMetaFactory_vtable<RandomNumberGeneratorTest_NextSampleSlow1_Test, i32, i32>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_aa83_vtable =
    TestMetaFactory_vtable<RandomNumberGeneratorTest_NextSampleSlowExcludedMax1_Test, i32, i32>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_218e_vtable =
    TestMetaFactory_vtable<RandomNumberGeneratorTest_NextSampleSlowExcludedMax2_Test, i32, i32>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_ba26_vtable =
    TestMetaFactory_vtable<RandomNumberGeneratorTest_NextSampleSlowExcluded_Test, i32, i32>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_7c15_vtable =
    TestMetaFactory_vtable<RandomNumberGeneratorTest_NextSampleSlowHalf_Test, i32, i32>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_2898_vtable =
    TestMetaFactory_vtable<RandomNumberGeneratorTest_NextSampleSlowLessThanHalf_Test, i32, i32>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_e590_vtable =
    TestMetaFactory_vtable<RandomNumberGeneratorTest_NextSampleSlowMax_Test, i32, i32>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_c12d_vtable =
    TestMetaFactory_vtable<RandomNumberGeneratorTest_NextSampleSlowMoreThanHalf_Test, i32, i32>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_2a39_vtable = TestMetaFactory_vtable<
    BytecodeVerifierForbiddenRuntimeFunctionTest_Basic_Test,
    Runtime_FunctionId,
    Runtime_FunctionId,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_4de5_vtable =
    TestMetaFactory_vtable<ExperimentalFlagImplicationTest_TestExperimentalNotEnabled_Test, FlagAndName, FlagAndName>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_8842_vtable =
    TestMetaFactory_vtable<ExperimentalFlagImplicationTest_TestUnsafeNotEnabled_Test, FlagAndName, FlagAndName>;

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
pub type TestMetaFactory_8c94_vtable =
    TestMetaFactory_vtable<CommonSharedOperatorTest_InstancesAreGloballyShared_Test, SharedOperator, SharedOperator>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_ff07_vtable =
    TestMetaFactory_vtable<CommonSharedOperatorTest_NumberOfInputsAndOutputs_Test, SharedOperator, SharedOperator>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_75d9_vtable =
    TestMetaFactory_vtable<CommonSharedOperatorTest_OpcodeIsCorrect_Test, SharedOperator, SharedOperator>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_0225_vtable =
    TestMetaFactory_vtable<CommonSharedOperatorTest_Properties_Test, SharedOperator, SharedOperator>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_608e_vtable = TestMetaFactory_vtable<
    JSSharedOperatorTest_InstancesAreGloballyShared_Test,
    crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_39f8_vtable = TestMetaFactory_vtable<
    JSSharedOperatorTest_NumberOfInputsAndOutputs_Test,
    crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_76d7_vtable = TestMetaFactory_vtable<
    JSSharedOperatorTest_OpcodeIsCorrect_Test,
    crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_065e_vtable = TestMetaFactory_vtable<
    JSSharedOperatorTest_Properties_Test,
    crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_d2c1_vtable =
    TestMetaFactory_vtable<MachineLoadOperatorTest_InstancesAreGloballyShared_Test, tuple_ce01, tuple_ce01>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_e2d4_vtable =
    TestMetaFactory_vtable<MachineLoadOperatorTest_NumberOfInputsAndOutputs_Test, tuple_ce01, tuple_ce01>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_79d6_vtable =
    TestMetaFactory_vtable<MachineLoadOperatorTest_OpcodeIsCorrect_Test, tuple_ce01, tuple_ce01>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_29b2_vtable =
    TestMetaFactory_vtable<MachineLoadOperatorTest_ParameterIsCorrect_Test, tuple_ce01, tuple_ce01>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_a70f_vtable =
    TestMetaFactory_vtable<MachineStoreOperatorTest_InstancesAreGloballyShared_Test, tuple_d5eb, tuple_d5eb>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_b1d1_vtable =
    TestMetaFactory_vtable<MachineStoreOperatorTest_NumberOfInputsAndOutputs_Test, tuple_d5eb, tuple_d5eb>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_d645_vtable =
    TestMetaFactory_vtable<MachineStoreOperatorTest_OpcodeIsCorrect_Test, tuple_d5eb, tuple_d5eb>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_55f3_vtable =
    TestMetaFactory_vtable<MachineStoreOperatorTest_ParameterIsCorrect_Test, tuple_d5eb, tuple_d5eb>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_725e_vtable =
    TestMetaFactory_vtable<SimplifiedElementAccessOperatorTest_LoadElement_Test, ElementAccess, ElementAccess>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_8e10_vtable =
    TestMetaFactory_vtable<SimplifiedElementAccessOperatorTest_StoreElement_Test, ElementAccess, ElementAccess>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_f7bf_vtable =
    TestMetaFactory_vtable<SimplifiedPureOperatorTest_InstancesAreGloballyShared_Test, PureOperator, PureOperator>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_76eb_vtable =
    TestMetaFactory_vtable<SimplifiedPureOperatorTest_NumberOfInputsAndOutputs_Test, PureOperator, PureOperator>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_698b_vtable =
    TestMetaFactory_vtable<SimplifiedPureOperatorTest_OpcodeIsCorrect_Test, PureOperator, PureOperator>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_c8aa_vtable =
    TestMetaFactory_vtable<SimplifiedPureOperatorTest_Properties_Test, PureOperator, PureOperator>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_4098_vtable = TestMetaFactory_vtable<
    TurboshaftInstructionSelectorChangeInt32ToInt64Test_ChangeInt32ToInt64WithLoad_Test,
    LoadWithToInt64Extension,
    usize,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_c753_vtable = TestMetaFactory_vtable<
    TurboshaftInstructionSelectorChangeUint32ToUint64Test_ChangeUint32ToUint64_Test,
    BinaryOperation,
    BinaryOperation,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_da59_vtable = TestMetaFactory_vtable<
    TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test_Parameter_Test,
    MachInst2,
    MachInst2,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_1c21_vtable = TestMetaFactory_vtable<
    TurboshaftInstructionSelectorMemoryAccessTest_LoadWithParameters_Test,
    MemoryAccess,
    MemoryAccess,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_c755_vtable = TestMetaFactory_vtable<
    TurboshaftInstructionSelectorMemoryAccessTest_StoreWithParameters_Test,
    MemoryAccess,
    MemoryAccess,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_3731_vtable =
    TestMetaFactory_vtable<LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test, BoundedLoop, BoundedLoop>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_e6b8_vtable =
    TestMetaFactory_vtable<LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test, BoundedLoop, BoundedLoop>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_f026_vtable = TestMetaFactory_vtable<
    LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test,
    BoundedPartialLoop,
    BoundedPartialLoop,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_a017_vtable =
    TestMetaFactory_vtable<LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test, BoundedLoop, BoundedLoop>;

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
pub type TestMetaFactory_8813_vtable = TestMetaFactory_vtable<
    TurboshaftInstructionSelectorBranchIfOverflowTest_BranchIfNotZeroWithParameters_Test,
    OverflowBinopOp,
    OverflowBinopOp,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_5434_vtable = TestMetaFactory_vtable<
    TurboshaftInstructionSelectorBranchIfOverflowTest_BranchIfOverflowWithLoop_Test,
    OverflowBinopOp,
    OverflowBinopOp,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_be27_vtable = TestMetaFactory_vtable<
    TurboshaftInstructionSelectorBranchIfOverflowTest_BranchIfZeroWithParameters_Test,
    OverflowBinopOp,
    OverflowBinopOp,
>;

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
pub type TestMetaFactory_8eb0_vtable = TestMetaFactory_vtable<
    TurboshaftInstructionSelectorSIMDArchShuffleTest_SIMDArchShuffle_Test,
    ArchShuffle,
    ArchShuffle,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_89b4_vtable = TestMetaFactory_vtable<
    TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest_SIMDShuffleWithZeroInputTest_Test,
    ShuffleWithZeroInput,
    ShuffleWithZeroInput,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_46f5_vtable = TestMetaFactory_vtable<
    TurboshaftInstructionSelectorSIMDSwizzleConstantTest_SimdSwizzleConstant_Test,
    SwizzleConstants,
    SwizzleConstants,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_d529_vtable =
    TestMetaFactory_vtable<BytecodeGeneratorTest_CompilationMatchesExpectation_Test, path, *mut path>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_29a1_vtable =
    TestMetaFactory_vtable<BytecodeGeneratorTest_ExpectationNonEmpty_Test, path, *mut path>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_0772_vtable = TestMetaFactory_vtable<
    SourcePositionTest_SourcePositionsEquivalent_Test,
    tuple_i32_TestCaseData,
    tuple_i32_TestCaseData,
>;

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
pub type TestMetaFactory_9afe_vtable = TestMetaFactory_vtable<
    FunctionBodyDecoderTestOnBothMemoryTypes_64BitOffsetOnMemory32_Test,
    AddressType,
    AddressType,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_6601_vtable = TestMetaFactory_vtable<
    FunctionBodyDecoderTestOnBothMemoryTypes_64BitOffsetOnMemory64_Test,
    AddressType,
    AddressType,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_75b2_vtable =
    TestMetaFactory_vtable<FunctionBodyDecoderTestOnBothMemoryTypes_AddressTypes_Test, AddressType, AddressType>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_9d68_vtable = TestMetaFactory_vtable<
    FunctionBodyDecoderTestOnBothMemoryTypes_CopyDifferentMemTypes_Test,
    AddressType,
    AddressType,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_9c3a_vtable =
    TestMetaFactory_vtable<FunctionBodyDecoderTestOnBothMemoryTypes_MemoryGrow_Test, AddressType, AddressType>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_2f51_vtable =
    TestMetaFactory_vtable<FunctionBodyDecoderTestOnBothMemoryTypes_MemorySize_Test, AddressType, AddressType>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_2be2_vtable =
    TestMetaFactory_vtable<FunctionBodyDecoderTestTable64_Table64CallIndirect_Test, AddressType, AddressType>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_b40f_vtable =
    TestMetaFactory_vtable<FunctionBodyDecoderTestTable64_Table64CopyDifferentTypes_Test, AddressType, AddressType>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_32d5_vtable =
    TestMetaFactory_vtable<FunctionBodyDecoderTestTable64_Table64Copy_Test, AddressType, AddressType>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_9eff_vtable =
    TestMetaFactory_vtable<FunctionBodyDecoderTestTable64_Table64Fill_Test, AddressType, AddressType>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_2317_vtable =
    TestMetaFactory_vtable<FunctionBodyDecoderTestTable64_Table64Get_Test, AddressType, AddressType>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_37c8_vtable =
    TestMetaFactory_vtable<FunctionBodyDecoderTestTable64_Table64Grow_Test, AddressType, AddressType>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_a696_vtable =
    TestMetaFactory_vtable<FunctionBodyDecoderTestTable64_Table64Init_Test, AddressType, AddressType>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_9ac9_vtable =
    TestMetaFactory_vtable<FunctionBodyDecoderTestTable64_Table64ReturnCallIndirect_Test, AddressType, AddressType>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_4f25_vtable =
    TestMetaFactory_vtable<FunctionBodyDecoderTestTable64_Table64Set_Test, AddressType, AddressType>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_66a8_vtable =
    TestMetaFactory_vtable<FunctionBodyDecoderTestTable64_Table64Size_Test, AddressType, AddressType>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_ad8d_vtable = TestMetaFactory_vtable<
    ParameterizedMemoryProtectionTestWithSignalHandling_TestSignalHandler_Test,
    tuple_bool_bool,
    u16,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_5024_vtable = TestMetaFactory_vtable<
    TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test,
    TrapHandlerStyle,
    TrapHandlerStyle,
>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_acab_vtable =
    TestMetaFactory_vtable<TrapHandlerTest_TestCrashInWasmWrongCrashType_Test, TrapHandlerStyle, TrapHandlerStyle>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_ee49_vtable =
    TestMetaFactory_vtable<TrapHandlerTest_TestReleaseHandlerData_Test, TrapHandlerStyle, TrapHandlerStyle>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_5bb7_vtable =
    TestMetaFactory_vtable<TrapHandlerTest_TestTrapHandlerRecovery_Test, TrapHandlerStyle, TrapHandlerStyle>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_793b_vtable =
    TestMetaFactory_vtable<WasmUseCounterTest_Memory64AndRefTypes_Test, CompileType, CompileType>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_WasmUseCounterTest_Memory64_Test_vtable =
    TestMetaFactory_vtable<WasmUseCounterTest_Memory64_Test, CompileType, CompileType>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_4d20_vtable =
    TestMetaFactory_vtable<WasmUseCounterTest_Memory64_Twice_Test, CompileType, CompileType>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_WasmUseCounterTest_RefTest_Test_vtable =
    TestMetaFactory_vtable<WasmUseCounterTest_RefTest_Test, CompileType, CompileType>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_23bd_vtable =
    TestMetaFactory_vtable<WasmUseCounterTest_SimpleModule_Test, CompileType, CompileType>;

#[cfg(feature = "unittests")]
pub type TestMetaFactory_7c0a_vtable =
    TestMetaFactory_vtable<WasmUseCounterTest_StructNew_Test, CompileType, CompileType>;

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
    pub GetTestSuiteName: unsafe fn(*const ParameterizedTestSuiteInfoBase) -> *const string,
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
    pub test_suite_name_: string,
    pub code_location_: CodeLocation,
    pub tests_: __Cr_vector_a38e9<
        shared_ptr<
            ParameterizedTestSuiteInfo_TestInfo<TestSuite, T>,
            *mut ParameterizedTestSuiteInfo_TestInfo<TestSuite, T>,
        >,
        allocator<
            shared_ptr<
                ParameterizedTestSuiteInfo_TestInfo<TestSuite, T>,
                *mut ParameterizedTestSuiteInfo_TestInfo<TestSuite, T>,
            >,
        >,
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
    pub GetTestSuiteName: unsafe fn(*const ParameterizedTestSuiteInfo<TestSuite, T>) -> *const string,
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
        instantiation_name: *mut string,
        mut func: Option<unsafe fn(*mut ParamGenerator<T>)>,
        mut name_func: Option<unsafe fn(*mut string, *const TestParamInfo<T>)>,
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
    pub unsafe fn IsValidParamName(name: *const string) -> bool {
        // Check for empty string
        if string::__Cr_empty_const_672c8(name) {
            return false;
        }
        // Check for invalid characters
        for index in 0..string::__Cr_size_const_a6eef(name) {
            if !IsAlNum(*string::__Cr_op_index_usize_const_95e27(name, index))
                && *string::__Cr_op_index_usize_const_95e27(name, index) as u8 != b'_'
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
    pub test_base_name: string,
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
        string::__Cr_dtor_8796b(&raw mut (*this).test_base_name);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        a_test_base_name: *const i8,
        a_test_meta_factory: *mut TestMetaFactoryBase<T>,
        a_code_location: *mut CodeLocation,
    ) {
        string::ctor_0(&raw mut (*this).test_base_name, a_test_base_name, rt::zeroed!(allocator<i8>));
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
    pub name: string,
    pub generator: Option<unsafe fn(*mut ParamGenerator<T>)>,
    pub name_func: Option<unsafe fn(*mut string, *const TestParamInfo<T>)>,
    pub file: *const i8,
    pub line: i32,
    pub _of: std::marker::PhantomData<TestSuite>,
}

impl<TestSuite: Copy, T: Copy> ParameterizedTestSuiteInfo_InstantiationInfo<TestSuite, T> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).name, &raw mut (*p1).name);
        (*this).generator = (*p1).generator;
        (*this).name_func = (*p1).name_func;
        (*this).file = (*p1).file;
        (*this).line = (*p1).line;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::__Cr_dtor_8796b(&raw mut (*this).name); }

    #[inline]
    pub unsafe fn ctor_string(
        this: *mut Self,
        name_in: *mut string,
        generator_in: Option<unsafe fn(*mut ParamGenerator<T>)>,
        name_func_in: Option<unsafe fn(*mut string, *const TestParamInfo<T>)>,
        file_in: *const i8,
        line_in: i32,
    ) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).name, name_in);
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ValueArray_34225<Ts0, Ts5, T> {
    pub v_: internal_FlatTuple_38d85<Ts0, Ts5, T>,
    pub _of: std::marker::PhantomData<(Ts0, Ts5)>,
}

#[cfg(feature = "unittests")]
pub type ValueArray_i32_i32_i32_i32_ed0c = internal_ValueArray_34225<i32, i32, FlatTupleBase_395a>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ValueArray_cb361<Ts0, T> {
    pub v_: internal_FlatTuple_9f48f<Ts0, T>,
    pub _of: std::marker::PhantomData<Ts0>,
}

#[cfg(feature = "unittests")]
pub type ValueArray_SharedFlag_SharedFlag =
    internal_ValueArray_a8cdf<StrongAlias<SharedFlagTag, bool>, FlatTupleBase_a441>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ValueArray_b7f49<Ts0, T> {
    pub v_: internal_FlatTuple_6abb3<Ts0, T>,
    pub _of: std::marker::PhantomData<Ts0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ValueArray_8966d<Ts0, Ts5, T> {
    pub v_: internal_FlatTuple_d9169<Ts0, Ts5, T>,
    pub _of: std::marker::PhantomData<(Ts0, Ts5)>,
}

#[cfg(feature = "unittests")]
pub type ValueArray_MachineType_7d2b = internal_ValueArray_8966d<MachineType, MachineType, FlatTupleBase_cb6c>;

#[cfg(feature = "unittests")]
pub type ValueArray_0687 = internal_ValueArray_8966d<IndependentValueType, IndependentHeapType, FlatTupleBase_0f0a>;

#[cfg(feature = "unittests")]
pub type ValueArray_1235 = internal_ValueArray_34225<IndependentValueType, IndependentHeapType, FlatTupleBase_a9f8>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CartesianProductGenerator<T0, T1, T, U> {
    pub base: ParamGeneratorInterface<__Cr_tuple_273e7<T0, T1, T>>,
    pub generators_: __Cr_tuple_273e7<ParamGenerator<T0>, ParamGenerator<T1>, U>,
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
    ) -> *mut ParamIteratorInterface<__Cr_tuple_273e7<T0, T1, T>>,
    pub End: unsafe fn(
        *const CartesianProductGenerator<T0, T1, T, U>,
    ) -> *mut ParamIteratorInterface<__Cr_tuple_273e7<T0, T1, T>>,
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
    pub base: ParamIteratorInterface<__Cr_tuple_273e7<T0, T1, T>>,
    pub base_: *const ParamGeneratorInterface<__Cr_tuple_273e7<T0, T1, T>>,
    pub begin_: __Cr_tuple_273e7<ParamIterator<T0>, ParamIterator<T1>, U>,
    pub end_: __Cr_tuple_273e7<ParamIterator<T0>, ParamIterator<T1>, U>,
    pub current_: __Cr_tuple_273e7<ParamIterator<T0>, ParamIterator<T1>, U>,
    pub current_value_: shared_ptr<__Cr_tuple_273e7<T0, T1, T>, *mut __Cr_tuple_273e7<T0, T1, T>>,
    pub _of: std::marker::PhantomData<(T0, T1)>,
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
    ) -> *const ParamGeneratorInterface<__Cr_tuple_273e7<T0, T1, T>>,
    pub Advance: unsafe fn(*mut CartesianProductGenerator_IteratorImpl<T0, T1, T, U>),
    pub Clone_: unsafe fn(
        *const CartesianProductGenerator_IteratorImpl<T0, T1, T, U>,
    ) -> *mut ParamIteratorInterface<__Cr_tuple_273e7<T0, T1, T>>,
    pub Current:
        unsafe fn(*const CartesianProductGenerator_IteratorImpl<T0, T1, T, U>) -> *const __Cr_tuple_273e7<T0, T1, T>,
    pub Equals: unsafe fn(
        *const CartesianProductGenerator_IteratorImpl<T0, T1, T, U>,
        *const ParamIteratorInterface<__Cr_tuple_273e7<T0, T1, T>>,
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
    pub generators_: __Cr_tuple_273e7<Gen0, Gen1, T>,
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
pub struct internal_CartesianProductHolder_9a64f<Gen0, T> {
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

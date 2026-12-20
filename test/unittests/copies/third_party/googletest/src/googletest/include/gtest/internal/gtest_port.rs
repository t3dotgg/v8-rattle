// Copyright 2005, Google Inc.
// All rights reserved.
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
// From third_party/googletest/src/googletest/include/gtest/internal/gtest-port.h

use crate::include::v8_local_handle::MaybeLocal_SharedArrayBuffer;
use crate::include::v8_maybe::Maybe_u32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{CartesianProductGenerator_67a1_IteratorImpl_integer_sequence_usize_0_1,
    CartesianProductGenerator_ParameterType_i32_IteratorImpl_integer_sequence_usize_0_1, CartesianProductGenerator_ValueType_SharedFlag_IteratorImpl_integer_sequence_usize_0_1,
    CartesianProductGenerator_ValueType_bool_SharedFlag_IteratorImpl_integer_sequence_usize_0_1_2, CartesianProductGenerator_bool_bool_IteratorImpl_integer_sequence_usize_0_1,
    CartesianProductGenerator_c2f0_IteratorImpl_integer_sequence_usize_0_1, CartesianProductGenerator_e4aa_IteratorImpl_integer_sequence_usize_0_1,
    CartesianProductGenerator_i32_TestCaseData_IteratorImpl_integer_sequence_usize_0_1, ParamIteratorInterface_2a90, ParamIteratorInterface_729b,
    ParamIteratorInterface_AddOrSub128, ParamIteratorInterface_AddressType, ParamIteratorInterface_ArchShuffle, ParamIteratorInterface_BinaryOperation,
    ParamIteratorInterface_BoundedLoop, ParamIteratorInterface_BoundedPartialLoop, ParamIteratorInterface_CompileType, ParamIteratorInterface_ElementAccess,
    ParamIteratorInterface_FlagAndName, ParamIteratorInterface_FunctionId, ParamIteratorInterface_LoadWithToInt64Extension, ParamIteratorInterface_MachInst2,
    ParamIteratorInterface_MachineRepresentation, ParamIteratorInterface_MachineType, ParamIteratorInterface_MemoryAccess, ParamIteratorInterface_MicrotaskQueueTestConfig,
    ParamIteratorInterface_OverflowBinopOp, ParamIteratorInterface_ParameterType, ParamIteratorInterface_PureOperator, ParamIteratorInterface_SharedFlag,
    ParamIteratorInterface_ShuffleWithZeroInput, ParamIteratorInterface_SwizzleConstants, ParamIteratorInterface_TestCaseData,
    ParamIteratorInterface_TrapHandlerStyle, ParamIteratorInterface_ValueType, ParamIteratorInterface_WriteBarrierKind, ParamIteratorInterface_afd8,
    ParamIteratorInterface_bool, ParamIteratorInterface_i32, ParamIteratorInterface_path, ParamIteratorInterface_tuple_ParameterType_i32,
    ParamIteratorInterface_tuple_ValueType_SharedFlag, ParamIteratorInterface_tuple_ValueType_bool_SharedFlag, ParamIteratorInterface_tuple_bool_bool,
    ParamIteratorInterface_tuple_i32_TestCaseData, ParameterizedTestSuiteInfo_03b1, ParameterizedTestSuiteInfo_1ec9, ParameterizedTestSuiteInfo_35d5,
    ParameterizedTestSuiteInfo_6818, ParameterizedTestSuiteInfo_6b70, ParameterizedTestSuiteInfo_86e2, ParameterizedTestSuiteInfo_8d2e,
    ParameterizedTestSuiteInfo_9090, ParameterizedTestSuiteInfo_9591, ParameterizedTestSuiteInfo_BytecodeGeneratorTest, ParameterizedTestSuiteInfo_CommonSharedOperatorTest,
    ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest, ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64, ParameterizedTestSuiteInfo_JSSharedOperatorTest,
    ParameterizedTestSuiteInfo_MachineLoadOperatorTest, ParameterizedTestSuiteInfo_MachineStoreOperatorTest, ParameterizedTestSuiteInfo_MicrotaskQueueTest,
    ParameterizedTestSuiteInfo_RandomNumberGeneratorTest, ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest, ParameterizedTestSuiteInfo_SlotConstraintTest,
    ParameterizedTestSuiteInfo_SourcePositionTest, ParameterizedTestSuiteInfo_TrapHandlerTest, ParameterizedTestSuiteInfo_WasmUseCounterTest,
    ParameterizedTestSuiteInfo_a031, ParameterizedTestSuiteInfo_ab71, ParameterizedTestSuiteInfo_b4c7, ParameterizedTestSuiteInfo_cc61,
    ParameterizedTestSuiteInfo_d072, ParameterizedTestSuiteInfo_d5b8, ParameterizedTestSuiteInfo_e22d, ParameterizedTestSuiteInfo_e542,
    ParameterizedTestSuiteInfo_ee71, ParameterizedTestSuiteInfo_f291, RangeGenerator_i32_i32_Iterator_, ValuesInIteratorRangeGenerator_AddOrSub128_Iterator_,
    ValuesInIteratorRangeGenerator_AddressType_Iterator_, ValuesInIteratorRangeGenerator_ArchShuffle_Iterator_, ValuesInIteratorRangeGenerator_BinaryOperation_Iterator_,
    ValuesInIteratorRangeGenerator_BoundedLoop_Iterator_, ValuesInIteratorRangeGenerator_BoundedPartialLoop_Iterator_, ValuesInIteratorRangeGenerator_CompileType_Iterator_,
    ValuesInIteratorRangeGenerator_ElementAccess_Iterator_, ValuesInIteratorRangeGenerator_FlagAndName_Iterator_, ValuesInIteratorRangeGenerator_FunctionId_Iterator_,
    ValuesInIteratorRangeGenerator_LoadWithToInt64Extension_Iterator_, ValuesInIteratorRangeGenerator_MachInst2_Iterator_, ValuesInIteratorRangeGenerator_MachineRepresentation_Iterator_,
    ValuesInIteratorRangeGenerator_MachineType_Iterator_, ValuesInIteratorRangeGenerator_MemoryAccess_Iterator_, ValuesInIteratorRangeGenerator_MicrotaskQueueTestConfig_Iterator_,
    ValuesInIteratorRangeGenerator_OverflowBinopOp_Iterator_, ValuesInIteratorRangeGenerator_ParameterType_Iterator_, ValuesInIteratorRangeGenerator_PureOperator_Iterator_,
    ValuesInIteratorRangeGenerator_SharedFlag_Iterator_, ValuesInIteratorRangeGenerator_ShuffleWithZeroInput_Iterator_, ValuesInIteratorRangeGenerator_SwizzleConstants_Iterator_,
    ValuesInIteratorRangeGenerator_TestCaseData_Iterator_, ValuesInIteratorRangeGenerator_TrapHandlerStyle_Iterator_, ValuesInIteratorRangeGenerator_ValueType_Iterator_,
    ValuesInIteratorRangeGenerator_WriteBarrierKind_Iterator_, ValuesInIteratorRangeGenerator_bool_Iterator_, ValuesInIteratorRangeGenerator_i32_Iterator_,
    ValuesInIteratorRangeGenerator_path_Iterator_, internal_ParamIteratorInterface_SharedOperator_3feca, internal_ParamIteratorInterface_SharedOperator_cd2df,
internal_ValuesInIteratorRangeGenerator_SharedOperator_Iterator__5fc5a, internal_ValuesInIteratorRangeGenerator_SharedOperator_Iterator__9349c};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::ParameterizedTestSuiteInfoBase;

// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
//
// Use ImplicitCast_ as a safe version of static_cast for upcasting in
// the type hierarchy (e.g. casting a Foo* to a SuperclassOfFoo* or a
// const Foo*).  When you use ImplicitCast_, the compiler checks that
// the cast is safe.  Such explicit ImplicitCast_s are necessary in
// surprisingly many situations where C++ demands an exact type match
// instead of an argument type convertible to a target type.
//
// The syntax for using ImplicitCast_ is the same as for static_cast:
//
//   ImplicitCast_<ToType>(expr)
//
// ImplicitCast_ would have been part of the C++ standard library,
// but the proposal was submitted too late.  It will probably make
// its way into the language in the future.
//
// This relatively ugly name is intentional. It prevents clashes with
// similar functions users may have (e.g., implicit_cast). The internal
// namespace alone is not enough because the function can be found by ADL.
#[inline]
pub unsafe fn ImplicitCast__const_i8_ptr(x: *const i8) -> *const i8 { x }

#[inline]
pub unsafe fn ImplicitCast__usize(x: usize) -> usize { x }

#[inline]
pub unsafe fn ImplicitCast__Maybe_u32(x: Maybe_u32) -> Maybe_u32 { x }

#[inline]
pub unsafe fn ImplicitCast__MaybeLocal_SharedArrayBuffer(
    x: MaybeLocal_SharedArrayBuffer,
) -> MaybeLocal_SharedArrayBuffer {
    x
}

// Downcasts the pointer of type Base to Derived.
// Derived must be a subclass of Base. The parameter MUST
// point to a class of type Derived, not any subclass of it.
// When RTTI is available, the function performs a runtime
// check to enforce this.
pub unsafe fn CheckedDowncastToActualType_342b(
    base: *const ParamIteratorInterface_tuple_bool_bool,
) -> *const CartesianProductGenerator_bool_bool_IteratorImpl_integer_sequence_usize_0_1 {
    base as *const CartesianProductGenerator_bool_bool_IteratorImpl_integer_sequence_usize_0_1
}

pub unsafe fn CheckedDowncastToActualType_78a6(
    base: *const ParamIteratorInterface_tuple_i32_TestCaseData,
) -> *const CartesianProductGenerator_i32_TestCaseData_IteratorImpl_integer_sequence_usize_0_1 {
    base as *const CartesianProductGenerator_i32_TestCaseData_IteratorImpl_integer_sequence_usize_0_1
}

pub unsafe fn CheckedDowncastToActualType_e244(
    base: *const ParamIteratorInterface_2a90,
) -> *const CartesianProductGenerator_e4aa_IteratorImpl_integer_sequence_usize_0_1 {
    base as *const CartesianProductGenerator_e4aa_IteratorImpl_integer_sequence_usize_0_1
}

pub unsafe fn CheckedDowncastToActualType_59d6(
    base: *const ParamIteratorInterface_729b,
) -> *const CartesianProductGenerator_67a1_IteratorImpl_integer_sequence_usize_0_1 {
    base as *const CartesianProductGenerator_67a1_IteratorImpl_integer_sequence_usize_0_1
}

pub unsafe fn CheckedDowncastToActualType_e078(
    base: *const ParamIteratorInterface_afd8,
) -> *const CartesianProductGenerator_c2f0_IteratorImpl_integer_sequence_usize_0_1 {
    base as *const CartesianProductGenerator_c2f0_IteratorImpl_integer_sequence_usize_0_1
}

pub unsafe fn CheckedDowncastToActualType_98ab(
    base: *const ParamIteratorInterface_tuple_ParameterType_i32,
) -> *const CartesianProductGenerator_ParameterType_i32_IteratorImpl_integer_sequence_usize_0_1 {
    base as *const CartesianProductGenerator_ParameterType_i32_IteratorImpl_integer_sequence_usize_0_1
}

pub unsafe fn CheckedDowncastToActualType_8f12(
    base: *const ParamIteratorInterface_tuple_ValueType_bool_SharedFlag,
) -> *const CartesianProductGenerator_ValueType_bool_SharedFlag_IteratorImpl_integer_sequence_usize_0_1_2 {
    base as *const CartesianProductGenerator_ValueType_bool_SharedFlag_IteratorImpl_integer_sequence_usize_0_1_2
}

pub unsafe fn CheckedDowncastToActualType_2e48(
    base: *const ParamIteratorInterface_tuple_ValueType_SharedFlag,
) -> *const CartesianProductGenerator_ValueType_SharedFlag_IteratorImpl_integer_sequence_usize_0_1 {
    base as *const CartesianProductGenerator_ValueType_SharedFlag_IteratorImpl_integer_sequence_usize_0_1
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__8f23(
    base: *const ParamIteratorInterface_i32,
) -> *const RangeGenerator_i32_i32_Iterator_ {
    base as *const RangeGenerator_i32_i32_Iterator_
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__c96d(
    base: *const ParamIteratorInterface_bool,
) -> *const ValuesInIteratorRangeGenerator_bool_Iterator_ {
    base as *const ValuesInIteratorRangeGenerator_bool_Iterator_
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__6120(
    base: *const ParamIteratorInterface_i32,
) -> *const ValuesInIteratorRangeGenerator_i32_Iterator_ {
    base as *const ValuesInIteratorRangeGenerator_i32_Iterator_
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__e515(
    base: *const ParamIteratorInterface_path,
) -> *const ValuesInIteratorRangeGenerator_path_Iterator_ {
    base as *const ValuesInIteratorRangeGenerator_path_Iterator_
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__c7f1(
    base: *const ParamIteratorInterface_SharedFlag,
) -> *const ValuesInIteratorRangeGenerator_SharedFlag_Iterator_ {
    base as *const ValuesInIteratorRangeGenerator_SharedFlag_Iterator_
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__94bb(
    base: *const ParamIteratorInterface_FlagAndName,
) -> *const ValuesInIteratorRangeGenerator_FlagAndName_Iterator_ {
    base as *const ValuesInIteratorRangeGenerator_FlagAndName_Iterator_
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__42c5(
    base: *const ParamIteratorInterface_MachineRepresentation,
) -> *const ValuesInIteratorRangeGenerator_MachineRepresentation_Iterator_ {
    base as *const ValuesInIteratorRangeGenerator_MachineRepresentation_Iterator_
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__f882(
    base: *const ParamIteratorInterface_MachineType,
) -> *const ValuesInIteratorRangeGenerator_MachineType_Iterator_ {
    base as *const ValuesInIteratorRangeGenerator_MachineType_Iterator_
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__3cbb(
    base: *const ParamIteratorInterface_MicrotaskQueueTestConfig,
) -> *const ValuesInIteratorRangeGenerator_MicrotaskQueueTestConfig_Iterator_ {
    base as *const ValuesInIteratorRangeGenerator_MicrotaskQueueTestConfig_Iterator_
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__b074(
    base: *const ParamIteratorInterface_FunctionId,
) -> *const ValuesInIteratorRangeGenerator_FunctionId_Iterator_ {
    base as *const ValuesInIteratorRangeGenerator_FunctionId_Iterator_
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__2dab(
    base: *const ParamIteratorInterface_ParameterType,
) -> *const ValuesInIteratorRangeGenerator_ParameterType_Iterator_ {
    base as *const ValuesInIteratorRangeGenerator_ParameterType_Iterator_
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__163d(
    base: *const ParamIteratorInterface_ElementAccess,
) -> *const ValuesInIteratorRangeGenerator_ElementAccess_Iterator_ {
    base as *const ValuesInIteratorRangeGenerator_ElementAccess_Iterator_
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__cd32(
    base: *const ParamIteratorInterface_WriteBarrierKind,
) -> *const ValuesInIteratorRangeGenerator_WriteBarrierKind_Iterator_ {
    base as *const ValuesInIteratorRangeGenerator_WriteBarrierKind_Iterator_
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__bf09(
    base: *const internal_ParamIteratorInterface_SharedOperator_3feca,
) -> *const internal_ValuesInIteratorRangeGenerator_SharedOperator_Iterator__9349c {
    base as *const internal_ValuesInIteratorRangeGenerator_SharedOperator_Iterator__9349c
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__3cb5(
    base: *const internal_ParamIteratorInterface_SharedOperator_cd2df,
) -> *const internal_ValuesInIteratorRangeGenerator_SharedOperator_Iterator__5fc5a {
    base as *const internal_ValuesInIteratorRangeGenerator_SharedOperator_Iterator__5fc5a
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__d94c(
    base: *const ParamIteratorInterface_PureOperator,
) -> *const ValuesInIteratorRangeGenerator_PureOperator_Iterator_ {
    base as *const ValuesInIteratorRangeGenerator_PureOperator_Iterator_
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__856b(
    base: *const ParamIteratorInterface_BinaryOperation,
) -> *const ValuesInIteratorRangeGenerator_BinaryOperation_Iterator_ {
    base as *const ValuesInIteratorRangeGenerator_BinaryOperation_Iterator_
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__afee(
    base: *const ParamIteratorInterface_LoadWithToInt64Extension,
) -> *const ValuesInIteratorRangeGenerator_LoadWithToInt64Extension_Iterator_ {
    base as *const ValuesInIteratorRangeGenerator_LoadWithToInt64Extension_Iterator_
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__771f(
    base: *const ParamIteratorInterface_MachInst2,
) -> *const ValuesInIteratorRangeGenerator_MachInst2_Iterator_ {
    base as *const ValuesInIteratorRangeGenerator_MachInst2_Iterator_
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__202e(
    base: *const ParamIteratorInterface_MemoryAccess,
) -> *const ValuesInIteratorRangeGenerator_MemoryAccess_Iterator_ {
    base as *const ValuesInIteratorRangeGenerator_MemoryAccess_Iterator_
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__9f31(
    base: *const ParamIteratorInterface_AddOrSub128,
) -> *const ValuesInIteratorRangeGenerator_AddOrSub128_Iterator_ {
    base as *const ValuesInIteratorRangeGenerator_AddOrSub128_Iterator_
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__a539(
    base: *const ParamIteratorInterface_ArchShuffle,
) -> *const ValuesInIteratorRangeGenerator_ArchShuffle_Iterator_ {
    base as *const ValuesInIteratorRangeGenerator_ArchShuffle_Iterator_
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__0eeb(
    base: *const ParamIteratorInterface_BoundedLoop,
) -> *const ValuesInIteratorRangeGenerator_BoundedLoop_Iterator_ {
    base as *const ValuesInIteratorRangeGenerator_BoundedLoop_Iterator_
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__9aad(
    base: *const ParamIteratorInterface_BoundedPartialLoop,
) -> *const ValuesInIteratorRangeGenerator_BoundedPartialLoop_Iterator_ {
    base as *const ValuesInIteratorRangeGenerator_BoundedPartialLoop_Iterator_
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__8bc6(
    base: *const ParamIteratorInterface_OverflowBinopOp,
) -> *const ValuesInIteratorRangeGenerator_OverflowBinopOp_Iterator_ {
    base as *const ValuesInIteratorRangeGenerator_OverflowBinopOp_Iterator_
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__32b7(
    base: *const ParamIteratorInterface_ShuffleWithZeroInput,
) -> *const ValuesInIteratorRangeGenerator_ShuffleWithZeroInput_Iterator_ {
    base as *const ValuesInIteratorRangeGenerator_ShuffleWithZeroInput_Iterator_
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__619b(
    base: *const ParamIteratorInterface_SwizzleConstants,
) -> *const ValuesInIteratorRangeGenerator_SwizzleConstants_Iterator_ {
    base as *const ValuesInIteratorRangeGenerator_SwizzleConstants_Iterator_
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__6bad(
    base: *const ParamIteratorInterface_TestCaseData,
) -> *const ValuesInIteratorRangeGenerator_TestCaseData_Iterator_ {
    base as *const ValuesInIteratorRangeGenerator_TestCaseData_Iterator_
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__13dd(
    base: *const ParamIteratorInterface_AddressType,
) -> *const ValuesInIteratorRangeGenerator_AddressType_Iterator_ {
    base as *const ValuesInIteratorRangeGenerator_AddressType_Iterator_
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__bb6c(
    base: *const ParamIteratorInterface_CompileType,
) -> *const ValuesInIteratorRangeGenerator_CompileType_Iterator_ {
    base as *const ValuesInIteratorRangeGenerator_CompileType_Iterator_
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__9052(
    base: *const ParamIteratorInterface_TrapHandlerStyle,
) -> *const ValuesInIteratorRangeGenerator_TrapHandlerStyle_Iterator_ {
    base as *const ValuesInIteratorRangeGenerator_TrapHandlerStyle_Iterator_
}

pub unsafe fn CheckedDowncastToActualType_const_Iterator__cf8a(
    base: *const ParamIteratorInterface_ValueType,
) -> *const ValuesInIteratorRangeGenerator_ValueType_Iterator_ {
    base as *const ValuesInIteratorRangeGenerator_ValueType_Iterator_
}

pub unsafe fn CheckedDowncastToActualType_9e4a(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest {
    base as *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest
}

pub unsafe fn CheckedDowncastToActualType_2718(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_d072 {
    base as *mut ParameterizedTestSuiteInfo_d072
}

pub unsafe fn CheckedDowncastToActualType_74dd(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest {
    base as *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest
}

pub unsafe fn CheckedDowncastToActualType_e8cb(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest {
    base as *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest
}

pub unsafe fn CheckedDowncastToActualType_e5a6(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_SlotConstraintTest {
    base as *mut ParameterizedTestSuiteInfo_SlotConstraintTest
}

pub unsafe fn CheckedDowncastToActualType_08c7(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest {
    base as *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest
}

pub unsafe fn CheckedDowncastToActualType_bf05(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest {
    base as *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest
}

pub unsafe fn CheckedDowncastToActualType_d56a(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest {
    base as *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest
}

pub unsafe fn CheckedDowncastToActualType_572a(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest {
    base as *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest
}

pub unsafe fn CheckedDowncastToActualType_e8be(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_9591 {
    base as *mut ParameterizedTestSuiteInfo_9591
}

pub unsafe fn CheckedDowncastToActualType_bf82(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest {
    base as *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest
}

pub unsafe fn CheckedDowncastToActualType_721a(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_cc61 {
    base as *mut ParameterizedTestSuiteInfo_cc61
}

pub unsafe fn CheckedDowncastToActualType_76ed(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_1ec9 {
    base as *mut ParameterizedTestSuiteInfo_1ec9
}

pub unsafe fn CheckedDowncastToActualType_4f60(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_f291 {
    base as *mut ParameterizedTestSuiteInfo_f291
}

pub unsafe fn CheckedDowncastToActualType_1af0(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_d5b8 {
    base as *mut ParameterizedTestSuiteInfo_d5b8
}

pub unsafe fn CheckedDowncastToActualType_a0f9(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_e542 {
    base as *mut ParameterizedTestSuiteInfo_e542
}

pub unsafe fn CheckedDowncastToActualType_a36c(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_6b70 {
    base as *mut ParameterizedTestSuiteInfo_6b70
}

pub unsafe fn CheckedDowncastToActualType_8458(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_a031 {
    base as *mut ParameterizedTestSuiteInfo_a031
}

pub unsafe fn CheckedDowncastToActualType_f5d7(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_35d5 {
    base as *mut ParameterizedTestSuiteInfo_35d5
}

pub unsafe fn CheckedDowncastToActualType_8660(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_86e2 {
    base as *mut ParameterizedTestSuiteInfo_86e2
}

pub unsafe fn CheckedDowncastToActualType_6dde(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_ab71 {
    base as *mut ParameterizedTestSuiteInfo_ab71
}

pub unsafe fn CheckedDowncastToActualType_fa0b(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_6818 {
    base as *mut ParameterizedTestSuiteInfo_6818
}

pub unsafe fn CheckedDowncastToActualType_53a8(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_ee71 {
    base as *mut ParameterizedTestSuiteInfo_ee71
}

pub unsafe fn CheckedDowncastToActualType_dc9a(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest {
    base as *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest
}

pub unsafe fn CheckedDowncastToActualType_85db(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_SourcePositionTest {
    base as *mut ParameterizedTestSuiteInfo_SourcePositionTest
}

pub unsafe fn CheckedDowncastToActualType_58bf(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_9090 {
    base as *mut ParameterizedTestSuiteInfo_9090
}

pub unsafe fn CheckedDowncastToActualType_923e(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_e22d {
    base as *mut ParameterizedTestSuiteInfo_e22d
}

pub unsafe fn CheckedDowncastToActualType_5a68(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_8d2e {
    base as *mut ParameterizedTestSuiteInfo_8d2e
}

pub unsafe fn CheckedDowncastToActualType_754d(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_03b1 {
    base as *mut ParameterizedTestSuiteInfo_03b1
}

pub unsafe fn CheckedDowncastToActualType_6d54(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64 {
    base as *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64
}

pub unsafe fn CheckedDowncastToActualType_63ab(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_b4c7 {
    base as *mut ParameterizedTestSuiteInfo_b4c7
}

pub unsafe fn CheckedDowncastToActualType_2c27(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_TrapHandlerTest {
    base as *mut ParameterizedTestSuiteInfo_TrapHandlerTest
}

pub unsafe fn CheckedDowncastToActualType_a73b(
    base: *mut ParameterizedTestSuiteInfoBase,
) -> *mut ParameterizedTestSuiteInfo_WasmUseCounterTest {
    base as *mut ParameterizedTestSuiteInfo_WasmUseCounterTest
}

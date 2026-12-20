// Copyright 2008, Google Inc.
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
// From third_party/googletest/src/googletest/include/gtest/gtest-param-test.h

use crate::lib::__vector::vector_bool::vector_bool;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::compiler::simplified_operator::ElementAccess;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_const_ValueType_ptr, __wrap_iter_const_i32_ptr};
use crate::src::copies::lib::__vector::vector::{vector_MachineType, vector_ValueType, vector_i32};
use crate::src::runtime::runtime::Runtime_FunctionId;
use crate::src::wasm::value_type::{IndependentHeapType, IndependentValueType};
use crate::src::wasm::wasm_module::AddressType;
use crate::test_::common::copies::lib::__vector::vector::vector_path;
use crate::test_::unittests::compiler::common_operator_unittest::SharedOperator;
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::ParameterType;
use crate::test_::unittests::compiler::simplified_operator_unittest::PureOperator;
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{BoundedLoop, BoundedPartialLoop};
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
use crate::test_::unittests::copies::lib::__bit_reference::__bit_iterator_vector_bool_1;
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_36f7, __wrap_iter_const_AddressType_ptr, __wrap_iter_const_CompileType_ptr,
    __wrap_iter_const_FlagAndName_ptr, __wrap_iter_const_FunctionId_ptr, __wrap_iter_const_MachineType_ptr,
    __wrap_iter_const_SharedFlag_ptr, __wrap_iter_const_TrapHandlerStyle_ptr, __wrap_iter_const_WriteBarrierKind_ptr,
    __wrap_iter_const_path_ptr,
};
use crate::test_::unittests::copies::lib::__vector::vector::{
    vector_AddressType, vector_CompileType, vector_FlagAndName, vector_FunctionId, vector_MicrotaskQueueTestConfig,
    vector_SharedFlag, vector_TrapHandlerStyle, vector_WriteBarrierKind,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{CartesianProductHolder_0963,
    CartesianProductHolder_18ad, CartesianProductHolder_4bcd, CartesianProductHolder_66c7, CartesianProductHolder_7e77, CartesianProductHolder_b160,
    CartesianProductHolder_be97, CartesianProductHolder_bf7d, CartesianProductHolder_c81c, ParamGeneratorInterface_AddOrSub128,
    ParamGeneratorInterface_AddressType, ParamGeneratorInterface_ArchShuffle, ParamGeneratorInterface_BinaryOperation, ParamGeneratorInterface_BoundedLoop,
    ParamGeneratorInterface_BoundedPartialLoop, ParamGeneratorInterface_CompileType, ParamGeneratorInterface_ElementAccess, ParamGeneratorInterface_FlagAndName,
    ParamGeneratorInterface_FunctionId, ParamGeneratorInterface_LoadWithToInt64Extension, ParamGeneratorInterface_MachInst2, ParamGeneratorInterface_MachineRepresentation,
    ParamGeneratorInterface_MachineType, ParamGeneratorInterface_MemoryAccess, ParamGeneratorInterface_MicrotaskQueueTestConfig,
    ParamGeneratorInterface_OverflowBinopOp, ParamGeneratorInterface_ParameterType, ParamGeneratorInterface_PureOperator, ParamGeneratorInterface_SharedFlag,
    ParamGeneratorInterface_ShuffleWithZeroInput, ParamGeneratorInterface_SwizzleConstants, ParamGeneratorInterface_TestCaseData,
    ParamGeneratorInterface_TrapHandlerStyle, ParamGeneratorInterface_ValueType, ParamGeneratorInterface_WriteBarrierKind, ParamGeneratorInterface_bool,
    ParamGeneratorInterface_i32, ParamGeneratorInterface_path, ParamGenerator_AddOrSub128, ParamGenerator_AddressType, ParamGenerator_ArchShuffle,
    ParamGenerator_BinaryOperation, ParamGenerator_BoundedLoop, ParamGenerator_BoundedPartialLoop, ParamGenerator_CompileType,
    ParamGenerator_ElementAccess, ParamGenerator_FlagAndName, ParamGenerator_FunctionId, ParamGenerator_LoadWithToInt64Extension,
    ParamGenerator_MachInst2, ParamGenerator_MachineRepresentation, ParamGenerator_MachineType, ParamGenerator_MemoryAccess, ParamGenerator_MicrotaskQueueTestConfig,
    ParamGenerator_OverflowBinopOp, ParamGenerator_ParameterType, ParamGenerator_PureOperator, ParamGenerator_SharedFlag, ParamGenerator_ShuffleWithZeroInput,
    ParamGenerator_SwizzleConstants, ParamGenerator_TestCaseData, ParamGenerator_TrapHandlerStyle, ParamGenerator_ValueType, ParamGenerator_WriteBarrierKind,
    ParamGenerator_bool, ParamGenerator_i32, ParamGenerator_path, RangeGenerator_i32_i32, ValueArray_0687, ValueArray_1235, ValueArray_2dd0,
    ValueArray_AddressType_AddressType, ValueArray_CompileType_0198, ValueArray_FlagAndName_bebd, ValueArray_FunctionId_FunctionId_FunctionId,
    ValueArray_MachineType_7d2b, ValueArray_SharedFlag_SharedFlag, ValueArray_TrapHandlerStyle_adef, ValueArray_WriteBarrierKind_2bb7,
    ValueArray_bool_bool, ValueArray_fb8a, ValueArray_i32_i32_i32, ValueArray_i32_i32_i32_i32_ed0c, ValuesInIteratorRangeGenerator_AddOrSub128,
    ValuesInIteratorRangeGenerator_AddressType, ValuesInIteratorRangeGenerator_ArchShuffle, ValuesInIteratorRangeGenerator_BinaryOperation,
    ValuesInIteratorRangeGenerator_BoundedLoop, ValuesInIteratorRangeGenerator_BoundedPartialLoop, ValuesInIteratorRangeGenerator_CompileType,
    ValuesInIteratorRangeGenerator_ElementAccess, ValuesInIteratorRangeGenerator_FlagAndName, ValuesInIteratorRangeGenerator_FunctionId,
    ValuesInIteratorRangeGenerator_LoadWithToInt64Extension, ValuesInIteratorRangeGenerator_MachInst2, ValuesInIteratorRangeGenerator_MachineRepresentation,
    ValuesInIteratorRangeGenerator_MachineType, ValuesInIteratorRangeGenerator_MemoryAccess, ValuesInIteratorRangeGenerator_MicrotaskQueueTestConfig,
    ValuesInIteratorRangeGenerator_OverflowBinopOp, ValuesInIteratorRangeGenerator_ParameterType, ValuesInIteratorRangeGenerator_PureOperator,
    ValuesInIteratorRangeGenerator_SharedFlag, ValuesInIteratorRangeGenerator_ShuffleWithZeroInput, ValuesInIteratorRangeGenerator_SwizzleConstants,
    ValuesInIteratorRangeGenerator_TestCaseData, ValuesInIteratorRangeGenerator_TrapHandlerStyle, ValuesInIteratorRangeGenerator_ValueType,
    ValuesInIteratorRangeGenerator_WriteBarrierKind, ValuesInIteratorRangeGenerator_bool, ValuesInIteratorRangeGenerator_i32, ValuesInIteratorRangeGenerator_path,
    internal_ParamGeneratorInterface_SharedOperator_26c33, internal_ParamGeneratorInterface_SharedOperator_799fb, internal_ParamGenerator_SharedOperator_752f5,
internal_ParamGenerator_SharedOperator_b0a6e, internal_ValuesInIteratorRangeGenerator_SharedOperator_0ab6f, internal_ValuesInIteratorRangeGenerator_SharedOperator_f95ed};
use crate::test_::unittests::execution::microtask_queue_unittest::MicrotaskQueueTestConfig;
use crate::test_::unittests::flags::flag_definitions_unittest::FlagAndName;
use crate::test_::unittests::interpreter::source_positions_unittest::TestCaseData;
use crate::test_::unittests::wasm::trap_handler_native_unittest::TrapHandlerStyle;
use crate::test_::unittests::wasm::wasm_usecounters::CompileType;

// Range() returns generators providing sequences of values in a range.
//
// Synopsis:
// Range(start, end)
//   - returns a generator producing a sequence of values {start, start+1,
//     start+2, ..., }.
// Range(start, end, step)
//   - returns a generator producing a sequence of values {start, start+step,
//     start+step+step, ..., }.
// Notes:
//   * The generated sequences never include end. For example, Range(1, 5)
//     returns a generator producing a sequence {1, 2, 3, 4}. Range(1, 9, 2)
//     returns a generator producing {1, 3, 5, 7}.
//   * start and end must have the same type. That type may be any integral or
//     floating-point type or a user defined type satisfying these conditions:
//     * It must be assignable (have operator=() defined).
//     * It must have operator+() (operator+(int-compatible type) for
//       two-operand version).
//     * It must have operator<() defined.
//     Elements in the resulting sequences will also have that type.
//   * Condition start < end must be satisfied in order for resulting sequences
//     to contain any elements.
//
pub unsafe fn Range_i32_i32(ret: *mut ParamGenerator_i32, start: i32, end: i32, step: i32) {
    *ret = ParamGenerator_i32::new_ParamGeneratorInterface_i32_ptr(rt::new_at(
        rt::operator_new(size_of::<RangeGenerator_i32_i32>()) as *mut RangeGenerator_i32_i32,
        RangeGenerator_i32_i32::new(start, end, step),
    ) as *mut ParamGeneratorInterface_i32);
}

pub unsafe fn Range_i32(ret: *mut ParamGenerator_i32, start: i32, end: i32) { Range_i32_i32(ret, start, end, 1); }

// ValuesIn() function allows generation of tests with parameters coming from
// a container.
//
// Synopsis:
// ValuesIn(const T (&array)[N])
//   - returns a generator producing sequences with elements from
//     a C-style array.
// ValuesIn(const Container& container)
//   - returns a generator producing sequences with elements from
//     an STL-style container.
// ValuesIn(Iterator begin, Iterator end)
//   - returns a generator producing sequences with elements from
//     a range [begin, end) defined by a pair of STL-style iterators. These
//     iterators can also be plain C pointers.
//
// Please note that ValuesIn copies the values from the containers
// passed in and keeps them to generate tests in RUN_ALL_TESTS().
//
// Examples:
//
// This instantiates tests from test suite StringTest
// each with C-string values of "foo", "bar", and "baz":
//
// const char* strings[] = {"foo", "bar", "baz"};
// INSTANTIATE_TEST_SUITE_P(StringSequence, StringTest, ValuesIn(strings));
//
// This instantiates tests from test suite StlStringTest
// each with STL strings with values "a" and "b":
//
// ::std::vector< ::std::string> GetParameterStrings() {
//   ::std::vector< ::std::string> v;
//   v.push_back("a");
//   v.push_back("b");
//   return v;
// }
//
// INSTANTIATE_TEST_SUITE_P(CharSequence,
//                          StlStringTest,
//                          ValuesIn(GetParameterStrings()));
//
//
// This will also instantiate tests from CharTest
// each with parameter values 'a' and 'b':
//
// ::std::list<char> GetParameterChars() {
//   ::std::list<char> list;
//   list.push_back('a');
//   list.push_back('b');
//   return list;
// }
// ::std::list<char> l = GetParameterChars();
// INSTANTIATE_TEST_SUITE_P(CharSequence2,
//                          CharTest,
//                          ValuesIn(l.begin(), l.end()));
//
pub unsafe fn ValuesIn_const_MachineRepresentation_ptr(
    ret: *mut ParamGenerator_MachineRepresentation,
    begin: *const MachineRepresentation,
    end: *const MachineRepresentation,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator_MachineRepresentation>())
        as *mut ValuesInIteratorRangeGenerator_MachineRepresentation;
    ValuesInIteratorRangeGenerator_MachineRepresentation::ctor_const_MachineRepresentation_ptr(p_1, begin, end);
    *ret = ParamGenerator_MachineRepresentation::new_ParamGeneratorInterface_MachineRepresentation_ptr(
        p_1 as *mut ParamGeneratorInterface_MachineRepresentation,
    );
}

pub unsafe fn ValuesIn_const_MachineType_ptr(
    ret: *mut ParamGenerator_MachineType,
    begin: *const MachineType,
    end: *const MachineType,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator_MachineType>())
        as *mut ValuesInIteratorRangeGenerator_MachineType;
    ValuesInIteratorRangeGenerator_MachineType::ctor_const_MachineType_ptr(p_1, begin, end);
    *ret = ParamGenerator_MachineType::new_ParamGeneratorInterface_MachineType_ptr(
        p_1 as *mut ParamGeneratorInterface_MachineType,
    );
}

pub unsafe fn ValuesIn_const_ParameterType_ptr(
    ret: *mut ParamGenerator_ParameterType,
    begin: *const ParameterType,
    end: *const ParameterType,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator_ParameterType>())
        as *mut ValuesInIteratorRangeGenerator_ParameterType;
    ValuesInIteratorRangeGenerator_ParameterType::ctor_const_ParameterType_ptr(p_1, begin, end);
    *ret = ParamGenerator_ParameterType::new_ParamGeneratorInterface_ParameterType_ptr(
        p_1 as *mut ParamGeneratorInterface_ParameterType,
    );
}

pub unsafe fn ValuesIn_const_ElementAccess_ptr(
    ret: *mut ParamGenerator_ElementAccess,
    begin: *const ElementAccess,
    end: *const ElementAccess,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator_ElementAccess>())
        as *mut ValuesInIteratorRangeGenerator_ElementAccess;
    ValuesInIteratorRangeGenerator_ElementAccess::ctor_const_ElementAccess_ptr(p_1, begin, end);
    *ret = ParamGenerator_ElementAccess::new_ParamGeneratorInterface_ElementAccess_ptr(
        p_1 as *mut ParamGeneratorInterface_ElementAccess,
    );
}

pub unsafe fn testing_ValuesIn_const_SharedOperator_ptr_SharedOperator_ptr_SharedOperator_ptr_298_e4d11(
    ret: *mut internal_ParamGenerator_SharedOperator_b0a6e,
    begin: *const SharedOperator,
    end: *const SharedOperator,
) {
    let p_1 = rt::operator_new(size_of::<internal_ValuesInIteratorRangeGenerator_SharedOperator_f95ed>())
        as *mut internal_ValuesInIteratorRangeGenerator_SharedOperator_f95ed;
    internal_ValuesInIteratorRangeGenerator_SharedOperator_f95ed::ctor_const_SharedOperator_ptr(p_1, begin, end);
    *ret = internal_ParamGenerator_SharedOperator_b0a6e::new_ParamGeneratorInterface_SharedOperator_ptr(
        p_1 as *mut internal_ParamGeneratorInterface_SharedOperator_26c33,
    );
}

pub unsafe fn testing_ValuesIn_const_SharedOperator_ptr_SharedOperator_ptr_SharedOperator_ptr_298_18b74(
    ret: *mut internal_ParamGenerator_SharedOperator_752f5,
    begin: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    end: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
) {
    let p_1 = rt::operator_new(size_of::<internal_ValuesInIteratorRangeGenerator_SharedOperator_0ab6f>())
        as *mut internal_ValuesInIteratorRangeGenerator_SharedOperator_0ab6f;
    internal_ValuesInIteratorRangeGenerator_SharedOperator_0ab6f::ctor_const_SharedOperator_ptr(p_1, begin, end);
    *ret = internal_ParamGenerator_SharedOperator_752f5::new_ParamGeneratorInterface_SharedOperator_ptr(
        p_1 as *mut internal_ParamGeneratorInterface_SharedOperator_799fb,
    );
}

pub unsafe fn ValuesIn_const_PureOperator_ptr(
    ret: *mut ParamGenerator_PureOperator,
    begin: *const PureOperator,
    end: *const PureOperator,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator_PureOperator>())
        as *mut ValuesInIteratorRangeGenerator_PureOperator;
    ValuesInIteratorRangeGenerator_PureOperator::ctor_const_PureOperator_ptr(p_1, begin, end);
    *ret = ParamGenerator_PureOperator::new_ParamGeneratorInterface_PureOperator_ptr(
        p_1 as *mut ParamGeneratorInterface_PureOperator,
    );
}

pub unsafe fn ValuesIn_const_BinaryOperation_ptr(
    ret: *mut ParamGenerator_BinaryOperation,
    begin: *const BinaryOperation,
    end: *const BinaryOperation,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator_BinaryOperation>())
        as *mut ValuesInIteratorRangeGenerator_BinaryOperation;
    ValuesInIteratorRangeGenerator_BinaryOperation::ctor_const_BinaryOperation_ptr(p_1, begin, end);
    *ret = ParamGenerator_BinaryOperation::new_ParamGeneratorInterface_BinaryOperation_ptr(
        p_1 as *mut ParamGeneratorInterface_BinaryOperation,
    );
}

pub unsafe fn ValuesIn_18bc(
    ret: *mut ParamGenerator_LoadWithToInt64Extension,
    begin: *const LoadWithToInt64Extension,
    end: *const LoadWithToInt64Extension,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator_LoadWithToInt64Extension>())
        as *mut ValuesInIteratorRangeGenerator_LoadWithToInt64Extension;
    ValuesInIteratorRangeGenerator_LoadWithToInt64Extension::ctor_f609(p_1, begin, end);
    *ret = ParamGenerator_LoadWithToInt64Extension::new_ParamGeneratorInterface_LoadWithToInt64Extension_ptr(
        p_1 as *mut ParamGeneratorInterface_LoadWithToInt64Extension,
    );
}

pub unsafe fn ValuesIn_const_MachInst2_ptr(
    ret: *mut ParamGenerator_MachInst2,
    begin: *const MachInst2,
    end: *const MachInst2,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator_MachInst2>())
        as *mut ValuesInIteratorRangeGenerator_MachInst2;
    ValuesInIteratorRangeGenerator_MachInst2::ctor_const_MachInst2_ptr(p_1, begin, end);
    *ret = ParamGenerator_MachInst2::new_ParamGeneratorInterface_MachInst2_ptr(
        p_1 as *mut ParamGeneratorInterface_MachInst2,
    );
}

pub unsafe fn ValuesIn_const_MemoryAccess_ptr(
    ret: *mut ParamGenerator_MemoryAccess,
    begin: *const MemoryAccess,
    end: *const MemoryAccess,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator_MemoryAccess>())
        as *mut ValuesInIteratorRangeGenerator_MemoryAccess;
    ValuesInIteratorRangeGenerator_MemoryAccess::ctor_const_MemoryAccess_ptr(p_1, begin, end);
    *ret = ParamGenerator_MemoryAccess::new_ParamGeneratorInterface_MemoryAccess_ptr(
        p_1 as *mut ParamGeneratorInterface_MemoryAccess,
    );
}

pub unsafe fn ValuesIn_const_AddOrSub128_ptr(
    ret: *mut ParamGenerator_AddOrSub128,
    begin: *const AddOrSub128,
    end: *const AddOrSub128,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator_AddOrSub128>())
        as *mut ValuesInIteratorRangeGenerator_AddOrSub128;
    ValuesInIteratorRangeGenerator_AddOrSub128::ctor_const_AddOrSub128_ptr(p_1, begin, end);
    *ret = ParamGenerator_AddOrSub128::new_ParamGeneratorInterface_AddOrSub128_ptr(
        p_1 as *mut ParamGeneratorInterface_AddOrSub128,
    );
}

pub unsafe fn ValuesIn_const_ArchShuffle_ptr(
    ret: *mut ParamGenerator_ArchShuffle,
    begin: *const ArchShuffle,
    end: *const ArchShuffle,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator_ArchShuffle>())
        as *mut ValuesInIteratorRangeGenerator_ArchShuffle;
    ValuesInIteratorRangeGenerator_ArchShuffle::ctor_const_ArchShuffle_ptr(p_1, begin, end);
    *ret = ParamGenerator_ArchShuffle::new_ParamGeneratorInterface_ArchShuffle_ptr(
        p_1 as *mut ParamGeneratorInterface_ArchShuffle,
    );
}

pub unsafe fn ValuesIn_const_BoundedLoop_ptr(
    ret: *mut ParamGenerator_BoundedLoop,
    begin: *const BoundedLoop,
    end: *const BoundedLoop,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator_BoundedLoop>())
        as *mut ValuesInIteratorRangeGenerator_BoundedLoop;
    ValuesInIteratorRangeGenerator_BoundedLoop::ctor_const_BoundedLoop_ptr(p_1, begin, end);
    *ret = ParamGenerator_BoundedLoop::new_ParamGeneratorInterface_BoundedLoop_ptr(
        p_1 as *mut ParamGeneratorInterface_BoundedLoop,
    );
}

pub unsafe fn ValuesIn_const_BoundedPartialLoop_ptr(
    ret: *mut ParamGenerator_BoundedPartialLoop,
    begin: *const BoundedPartialLoop,
    end: *const BoundedPartialLoop,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator_BoundedPartialLoop>())
        as *mut ValuesInIteratorRangeGenerator_BoundedPartialLoop;
    ValuesInIteratorRangeGenerator_BoundedPartialLoop::ctor_const_BoundedPartialLoop_ptr(p_1, begin, end);
    *ret = ParamGenerator_BoundedPartialLoop::new_ParamGeneratorInterface_BoundedPartialLoop_ptr(
        p_1 as *mut ParamGeneratorInterface_BoundedPartialLoop,
    );
}

pub unsafe fn ValuesIn_const_OverflowBinopOp_ptr(
    ret: *mut ParamGenerator_OverflowBinopOp,
    begin: *const OverflowBinopOp,
    end: *const OverflowBinopOp,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator_OverflowBinopOp>())
        as *mut ValuesInIteratorRangeGenerator_OverflowBinopOp;
    ValuesInIteratorRangeGenerator_OverflowBinopOp::ctor_const_OverflowBinopOp_ptr(p_1, begin, end);
    *ret = ParamGenerator_OverflowBinopOp::new_ParamGeneratorInterface_OverflowBinopOp_ptr(
        p_1 as *mut ParamGeneratorInterface_OverflowBinopOp,
    );
}

pub unsafe fn ValuesIn_const_ShuffleWithZeroInput_ptr(
    ret: *mut ParamGenerator_ShuffleWithZeroInput,
    begin: *const ShuffleWithZeroInput,
    end: *const ShuffleWithZeroInput,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator_ShuffleWithZeroInput>())
        as *mut ValuesInIteratorRangeGenerator_ShuffleWithZeroInput;
    ValuesInIteratorRangeGenerator_ShuffleWithZeroInput::ctor_const_ShuffleWithZeroInput_ptr(p_1, begin, end);
    *ret = ParamGenerator_ShuffleWithZeroInput::new_ParamGeneratorInterface_ShuffleWithZeroInput_ptr(
        p_1 as *mut ParamGeneratorInterface_ShuffleWithZeroInput,
    );
}

pub unsafe fn ValuesIn_const_SwizzleConstants_ptr(
    ret: *mut ParamGenerator_SwizzleConstants,
    begin: *const SwizzleConstants,
    end: *const SwizzleConstants,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator_SwizzleConstants>())
        as *mut ValuesInIteratorRangeGenerator_SwizzleConstants;
    ValuesInIteratorRangeGenerator_SwizzleConstants::ctor_const_SwizzleConstants_ptr(p_1, begin, end);
    *ret = ParamGenerator_SwizzleConstants::new_ParamGeneratorInterface_SwizzleConstants_ptr(
        p_1 as *mut ParamGeneratorInterface_SwizzleConstants,
    );
}

pub unsafe fn ValuesIn_const_TestCaseData_ptr(
    ret: *mut ParamGenerator_TestCaseData,
    begin: *const TestCaseData,
    end: *const TestCaseData,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator_TestCaseData>())
        as *mut ValuesInIteratorRangeGenerator_TestCaseData;
    ValuesInIteratorRangeGenerator_TestCaseData::ctor_const_TestCaseData_ptr(p_1, begin, end);
    *ret = ParamGenerator_TestCaseData::new_ParamGeneratorInterface_TestCaseData_ptr(
        p_1 as *mut ParamGeneratorInterface_TestCaseData,
    );
}

pub unsafe fn ValuesIn___bit_iterator_vector_bool_1(
    ret: *mut ParamGenerator_bool,
    begin: __bit_iterator_vector_bool_1,
    end: __bit_iterator_vector_bool_1,
) {
    let p_1 =
        rt::operator_new(size_of::<ValuesInIteratorRangeGenerator_bool>()) as *mut ValuesInIteratorRangeGenerator_bool;
    ValuesInIteratorRangeGenerator_bool::ctor___bit_iterator_vector_bool_1(p_1, begin, end);
    *ret = ParamGenerator_bool::new_ParamGeneratorInterface_bool_ptr(p_1 as *mut ParamGeneratorInterface_bool);
}

pub unsafe fn ValuesIn___wrap_iter_const_i32_ptr(
    ret: *mut ParamGenerator_i32,
    begin: __wrap_iter_const_i32_ptr,
    end: __wrap_iter_const_i32_ptr,
) {
    let p_1 =
        rt::operator_new(size_of::<ValuesInIteratorRangeGenerator_i32>()) as *mut ValuesInIteratorRangeGenerator_i32;
    ValuesInIteratorRangeGenerator_i32::ctor___wrap_iter_const_i32_ptr(p_1, begin, end);
    *ret = ParamGenerator_i32::new_ParamGeneratorInterface_i32_ptr(p_1 as *mut ParamGeneratorInterface_i32);
}

pub unsafe fn ValuesIn___wrap_iter_const_path_ptr(
    ret: *mut ParamGenerator_path,
    begin: __wrap_iter_const_path_ptr,
    end: __wrap_iter_const_path_ptr,
) {
    let p_1 =
        rt::operator_new(size_of::<ValuesInIteratorRangeGenerator_path>()) as *mut ValuesInIteratorRangeGenerator_path;
    ValuesInIteratorRangeGenerator_path::ctor___wrap_iter_const_path_ptr(p_1, begin, end);
    *ret = ParamGenerator_path::new_ParamGeneratorInterface_path_ptr(p_1 as *mut ParamGeneratorInterface_path);
}

pub unsafe fn ValuesIn___wrap_iter_const_SharedFlag_ptr(
    ret: *mut ParamGenerator_SharedFlag,
    begin: __wrap_iter_const_SharedFlag_ptr,
    end: __wrap_iter_const_SharedFlag_ptr,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator_SharedFlag>())
        as *mut ValuesInIteratorRangeGenerator_SharedFlag;
    ValuesInIteratorRangeGenerator_SharedFlag::ctor___wrap_iter_const_SharedFlag_ptr(p_1, begin, end);
    *ret = ParamGenerator_SharedFlag::new_ParamGeneratorInterface_SharedFlag_ptr(
        p_1 as *mut ParamGeneratorInterface_SharedFlag,
    );
}

pub unsafe fn ValuesIn_b87b(
    ret: *mut ParamGenerator_FlagAndName,
    begin: __wrap_iter_const_FlagAndName_ptr,
    end: __wrap_iter_const_FlagAndName_ptr,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator_FlagAndName>())
        as *mut ValuesInIteratorRangeGenerator_FlagAndName;
    ValuesInIteratorRangeGenerator_FlagAndName::ctor_1e1e(p_1, begin, end);
    *ret = ParamGenerator_FlagAndName::new(p_1 as *mut ParamGeneratorInterface_FlagAndName);
}

pub unsafe fn ValuesIn_ace2(
    ret: *mut ParamGenerator_MachineType,
    begin: __wrap_iter_const_MachineType_ptr,
    end: __wrap_iter_const_MachineType_ptr,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator_MachineType>())
        as *mut ValuesInIteratorRangeGenerator_MachineType;
    ValuesInIteratorRangeGenerator_MachineType::ctor_cae3(p_1, begin, end);
    *ret = ParamGenerator_MachineType::new_ParamGeneratorInterface_MachineType_ptr(
        p_1 as *mut ParamGeneratorInterface_MachineType,
    );
}

pub unsafe fn ValuesIn_b8f5(
    ret: *mut ParamGenerator_MicrotaskQueueTestConfig,
    begin: __wrap_iter_36f7,
    end: __wrap_iter_36f7,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator_MicrotaskQueueTestConfig>())
        as *mut ValuesInIteratorRangeGenerator_MicrotaskQueueTestConfig;
    ValuesInIteratorRangeGenerator_MicrotaskQueueTestConfig::ctor_5c09(p_1, begin, end);
    *ret = ParamGenerator_MicrotaskQueueTestConfig::new(p_1 as *mut ParamGeneratorInterface_MicrotaskQueueTestConfig);
}

pub unsafe fn ValuesIn___wrap_iter_const_FunctionId_ptr(
    ret: *mut ParamGenerator_FunctionId,
    begin: __wrap_iter_const_FunctionId_ptr,
    end: __wrap_iter_const_FunctionId_ptr,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator_FunctionId>())
        as *mut ValuesInIteratorRangeGenerator_FunctionId;
    ValuesInIteratorRangeGenerator_FunctionId::ctor___wrap_iter_const_FunctionId_ptr(p_1, begin, end);
    *ret = ParamGenerator_FunctionId::new(p_1 as *mut ParamGeneratorInterface_FunctionId);
}

pub unsafe fn ValuesIn_9cf3(
    ret: *mut ParamGenerator_WriteBarrierKind,
    begin: __wrap_iter_const_WriteBarrierKind_ptr,
    end: __wrap_iter_const_WriteBarrierKind_ptr,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator_WriteBarrierKind>())
        as *mut ValuesInIteratorRangeGenerator_WriteBarrierKind;
    ValuesInIteratorRangeGenerator_WriteBarrierKind::ctor_c8ec(p_1, begin, end);
    *ret = ParamGenerator_WriteBarrierKind::new_ParamGeneratorInterface_WriteBarrierKind_ptr(
        p_1 as *mut ParamGeneratorInterface_WriteBarrierKind,
    );
}

pub unsafe fn ValuesIn_5749(
    ret: *mut ParamGenerator_AddressType,
    begin: __wrap_iter_const_AddressType_ptr,
    end: __wrap_iter_const_AddressType_ptr,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator_AddressType>())
        as *mut ValuesInIteratorRangeGenerator_AddressType;
    ValuesInIteratorRangeGenerator_AddressType::ctor_c7a8(p_1, begin, end);
    *ret = ParamGenerator_AddressType::new(p_1 as *mut ParamGeneratorInterface_AddressType);
}

pub unsafe fn ValuesIn_1c47(
    ret: *mut ParamGenerator_CompileType,
    begin: __wrap_iter_const_CompileType_ptr,
    end: __wrap_iter_const_CompileType_ptr,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator_CompileType>())
        as *mut ValuesInIteratorRangeGenerator_CompileType;
    ValuesInIteratorRangeGenerator_CompileType::ctor_826f(p_1, begin, end);
    *ret = ParamGenerator_CompileType::new(p_1 as *mut ParamGeneratorInterface_CompileType);
}

pub unsafe fn ValuesIn_f06f(
    ret: *mut ParamGenerator_TrapHandlerStyle,
    begin: __wrap_iter_const_TrapHandlerStyle_ptr,
    end: __wrap_iter_const_TrapHandlerStyle_ptr,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator_TrapHandlerStyle>())
        as *mut ValuesInIteratorRangeGenerator_TrapHandlerStyle;
    ValuesInIteratorRangeGenerator_TrapHandlerStyle::ctor_2a94(p_1, begin, end);
    *ret = ParamGenerator_TrapHandlerStyle::new(p_1 as *mut ParamGeneratorInterface_TrapHandlerStyle);
}

pub unsafe fn ValuesIn___wrap_iter_const_ValueType_ptr(
    ret: *mut ParamGenerator_ValueType,
    begin: __wrap_iter_const_ValueType_ptr,
    end: __wrap_iter_const_ValueType_ptr,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator_ValueType>())
        as *mut ValuesInIteratorRangeGenerator_ValueType;
    ValuesInIteratorRangeGenerator_ValueType::ctor___wrap_iter_const_ValueType_ptr(p_1, begin, end);
    *ret = ParamGenerator_ValueType::new_ParamGeneratorInterface_ValueType_ptr(
        p_1 as *mut ParamGeneratorInterface_ValueType,
    );
}

pub unsafe fn ValuesIn_MachineRepresentation_2(
    ret: *mut ParamGenerator_MachineRepresentation,
    array: *const [MachineRepresentation; 2],
) {
    ValuesIn_const_MachineRepresentation_ptr(
        ret,
        array as *const MachineRepresentation,
        (array as *const MachineRepresentation).add(2),
    );
}

pub unsafe fn ValuesIn_MachineRepresentation_7(
    ret: *mut ParamGenerator_MachineRepresentation,
    array: *const [MachineRepresentation; 7],
) {
    ValuesIn_const_MachineRepresentation_ptr(
        ret,
        array as *const MachineRepresentation,
        (array as *const MachineRepresentation).add(7),
    );
}

pub unsafe fn ValuesIn_MachineType_11(ret: *mut ParamGenerator_MachineType, array: *const [MachineType; 11]) {
    ValuesIn_const_MachineType_ptr(ret, array as *const MachineType, (array as *const MachineType).add(11));
}

pub unsafe fn ValuesIn_ParameterType_4(ret: *mut ParamGenerator_ParameterType, array: *const [ParameterType; 4]) {
    ValuesIn_const_ParameterType_ptr(ret, array as *const ParameterType, (array as *const ParameterType).add(4));
}

pub unsafe fn ValuesIn_ElementAccess_23(ret: *mut ParamGenerator_ElementAccess, array: *const [ElementAccess; 23]) {
    ValuesIn_const_ElementAccess_ptr(ret, array as *const ElementAccess, (array as *const ElementAccess).add(23));
}

pub unsafe fn ValuesIn_SharedOperator_7(
    ret: *mut internal_ParamGenerator_SharedOperator_b0a6e,
    array: *const [SharedOperator; 7],
) {
    testing_ValuesIn_const_SharedOperator_ptr_SharedOperator_ptr_SharedOperator_ptr_298_e4d11(
        ret,
        array as *const SharedOperator,
        (array as *const SharedOperator).add(7),
    );
}

pub unsafe fn ValuesIn_SharedOperator_5(
    ret: *mut internal_ParamGenerator_SharedOperator_752f5,
    array: *const [crate::test_::unittests::compiler::js_operator_unittest::SharedOperator; 5],
) {
    testing_ValuesIn_const_SharedOperator_ptr_SharedOperator_ptr_SharedOperator_ptr_298_18b74(
        ret,
        array as *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
        (array as *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator).add(5),
    );
}

pub unsafe fn ValuesIn_PureOperator_32(ret: *mut ParamGenerator_PureOperator, array: *const [PureOperator; 32]) {
    ValuesIn_const_PureOperator_ptr(ret, array as *const PureOperator, (array as *const PureOperator).add(32));
}

pub unsafe fn ValuesIn_BinaryOperation_20(
    ret: *mut ParamGenerator_BinaryOperation,
    array: *const [BinaryOperation; 20],
) {
    ValuesIn_const_BinaryOperation_ptr(ret, array as *const BinaryOperation, (array as *const BinaryOperation).add(20));
}

pub unsafe fn ValuesIn_LoadWithToInt64Extension_5(
    ret: *mut ParamGenerator_LoadWithToInt64Extension,
    array: *const [LoadWithToInt64Extension; 5],
) {
    ValuesIn_18bc(ret, array as *const LoadWithToInt64Extension, (array as *const LoadWithToInt64Extension).add(5));
}

pub unsafe fn ValuesIn_MachInst2_20(ret: *mut ParamGenerator_MachInst2, array: *const [MachInst2; 20]) {
    ValuesIn_const_MachInst2_ptr(ret, array as *const MachInst2, (array as *const MachInst2).add(20));
}

pub unsafe fn ValuesIn_MemoryAccess_10(ret: *mut ParamGenerator_MemoryAccess, array: *const [MemoryAccess; 10]) {
    ValuesIn_const_MemoryAccess_ptr(ret, array as *const MemoryAccess, (array as *const MemoryAccess).add(10));
}

pub unsafe fn ValuesIn_AddOrSub128_2(ret: *mut ParamGenerator_AddOrSub128, array: *const [AddOrSub128; 2]) {
    ValuesIn_const_AddOrSub128_ptr(ret, array as *const AddOrSub128, (array as *const AddOrSub128).add(2));
}

pub unsafe fn ValuesIn_ArchShuffle_37(ret: *mut ParamGenerator_ArchShuffle, array: *const [ArchShuffle; 37]) {
    ValuesIn_const_ArchShuffle_ptr(ret, array as *const ArchShuffle, (array as *const ArchShuffle).add(37));
}

pub unsafe fn ValuesIn_BoundedLoop_10(ret: *mut ParamGenerator_BoundedLoop, array: *const [BoundedLoop; 10]) {
    ValuesIn_const_BoundedLoop_ptr(ret, array as *const BoundedLoop, (array as *const BoundedLoop).add(10));
}

pub unsafe fn ValuesIn_BoundedLoop_12(ret: *mut ParamGenerator_BoundedLoop, array: *const [BoundedLoop; 12]) {
    ValuesIn_const_BoundedLoop_ptr(ret, array as *const BoundedLoop, (array as *const BoundedLoop).add(12));
}

pub unsafe fn ValuesIn_BoundedLoop_6(ret: *mut ParamGenerator_BoundedLoop, array: *const [BoundedLoop; 6]) {
    ValuesIn_const_BoundedLoop_ptr(ret, array as *const BoundedLoop, (array as *const BoundedLoop).add(6));
}

pub unsafe fn ValuesIn_BoundedPartialLoop_5(
    ret: *mut ParamGenerator_BoundedPartialLoop,
    array: *const [BoundedPartialLoop; 5],
) {
    ValuesIn_const_BoundedPartialLoop_ptr(
        ret,
        array as *const BoundedPartialLoop,
        (array as *const BoundedPartialLoop).add(5),
    );
}

pub unsafe fn ValuesIn_OverflowBinopOp_6(ret: *mut ParamGenerator_OverflowBinopOp, array: *const [OverflowBinopOp; 6]) {
    ValuesIn_const_OverflowBinopOp_ptr(ret, array as *const OverflowBinopOp, (array as *const OverflowBinopOp).add(6));
}

pub unsafe fn ValuesIn_ShuffleWithZeroInput_2(
    ret: *mut ParamGenerator_ShuffleWithZeroInput,
    array: *const [ShuffleWithZeroInput; 2],
) {
    ValuesIn_const_ShuffleWithZeroInput_ptr(
        ret,
        array as *const ShuffleWithZeroInput,
        (array as *const ShuffleWithZeroInput).add(2),
    );
}

pub unsafe fn ValuesIn_SwizzleConstants_3(
    ret: *mut ParamGenerator_SwizzleConstants,
    array: *const [SwizzleConstants; 3],
) {
    ValuesIn_const_SwizzleConstants_ptr(
        ret,
        array as *const SwizzleConstants,
        (array as *const SwizzleConstants).add(3),
    );
}

pub unsafe fn ValuesIn_TestCaseData_16(ret: *mut ParamGenerator_TestCaseData, array: *const [TestCaseData; 16]) {
    ValuesIn_const_TestCaseData_ptr(ret, array as *const TestCaseData, (array as *const TestCaseData).add(16));
}

pub unsafe fn ValuesIn_vector_bool(ret: *mut ParamGenerator_bool, container: *const vector_bool) {
    ValuesIn___bit_iterator_vector_bool_1(ret, vector_bool::begin_const(container), vector_bool::end_const(container));
}

pub unsafe fn ValuesIn_vector_i32(ret: *mut ParamGenerator_i32, container: *const vector_i32) {
    ValuesIn___wrap_iter_const_i32_ptr(ret, vector_i32::begin_const(container), vector_i32::end_const(container));
}

pub unsafe fn ValuesIn_vector_path(ret: *mut ParamGenerator_path, container: *const vector_path) {
    ValuesIn___wrap_iter_const_path_ptr(ret, vector_path::begin_const(container), vector_path::end_const(container));
}

pub unsafe fn ValuesIn_vector_SharedFlag(ret: *mut ParamGenerator_SharedFlag, container: *const vector_SharedFlag) {
    ValuesIn___wrap_iter_const_SharedFlag_ptr(
        ret,
        vector_SharedFlag::begin(container),
        vector_SharedFlag::end(container),
    );
}

pub unsafe fn ValuesIn_vector_FlagAndName(ret: *mut ParamGenerator_FlagAndName, container: *const vector_FlagAndName) {
    ValuesIn_b87b(ret, vector_FlagAndName::begin(container), vector_FlagAndName::end(container));
}

pub unsafe fn ValuesIn_vector_MachineType(ret: *mut ParamGenerator_MachineType, container: *const vector_MachineType) {
    ValuesIn_ace2(ret, vector_MachineType::begin(container), vector_MachineType::end_const(container));
}

pub unsafe fn ValuesIn_vector_MicrotaskQueueTestConfig(
    ret: *mut ParamGenerator_MicrotaskQueueTestConfig,
    container: *const vector_MicrotaskQueueTestConfig,
) {
    ValuesIn_b8f5(
        ret,
        vector_MicrotaskQueueTestConfig::begin(container),
        vector_MicrotaskQueueTestConfig::end(container),
    );
}

pub unsafe fn ValuesIn_vector_FunctionId(ret: *mut ParamGenerator_FunctionId, container: *const vector_FunctionId) {
    ValuesIn___wrap_iter_const_FunctionId_ptr(
        ret,
        vector_FunctionId::begin(container),
        vector_FunctionId::end(container),
    );
}

pub unsafe fn ValuesIn_vector_WriteBarrierKind(
    ret: *mut ParamGenerator_WriteBarrierKind,
    container: *const vector_WriteBarrierKind,
) {
    ValuesIn_9cf3(ret, vector_WriteBarrierKind::begin(container), vector_WriteBarrierKind::end(container));
}

pub unsafe fn ValuesIn_vector_AddressType(ret: *mut ParamGenerator_AddressType, container: *const vector_AddressType) {
    ValuesIn_5749(ret, vector_AddressType::begin(container), vector_AddressType::end(container));
}

pub unsafe fn ValuesIn_vector_CompileType(ret: *mut ParamGenerator_CompileType, container: *const vector_CompileType) {
    ValuesIn_1c47(ret, vector_CompileType::begin(container), vector_CompileType::end(container));
}

pub unsafe fn ValuesIn_vector_TrapHandlerStyle(
    ret: *mut ParamGenerator_TrapHandlerStyle,
    container: *const vector_TrapHandlerStyle,
) {
    ValuesIn_f06f(ret, vector_TrapHandlerStyle::begin(container), vector_TrapHandlerStyle::end(container));
}

pub unsafe fn ValuesIn_vector_ValueType(ret: *mut ParamGenerator_ValueType, container: *const vector_ValueType) {
    ValuesIn___wrap_iter_const_ValueType_ptr(
        ret,
        vector_ValueType::begin_const(container),
        vector_ValueType::end_const(container),
    );
}

// Values() allows generating tests from explicitly specified list of
// parameters.
//
// Synopsis:
// Values(T v1, T v2, ..., T vN)
//   - returns a generator producing sequences with elements v1, v2, ..., vN.
//
// For example, this instantiates tests from test suite BarTest each
// with values "one", "two", and "three":
//
// INSTANTIATE_TEST_SUITE_P(NumSequence,
//                          BarTest,
//                          Values("one", "two", "three"));
//
// This instantiates tests from test suite BazTest each with values 1, 2, 3.5.
// The exact type of values will depend on the type of parameter in BazTest.
//
// INSTANTIATE_TEST_SUITE_P(FloatingNumbers, BazTest, Values(1, 2, 3.5));
//
//
pub unsafe fn Values_bool_bool(v: bool, v_2: bool) -> ValueArray_bool_bool { ValueArray_bool_bool::new(v, v_2) }

pub unsafe fn Values_i32_i32_i32_i32_aead(
    v: i32,
    v_2: i32,
    v_3: i32,
    v_4: i32,
    v_5: i32,
    v_6: i32,
    v_7: i32,
    v_8: i32,
    v_9: i32,
) -> ValueArray_i32_i32_i32_i32_ed0c {
    ValueArray_i32_i32_i32_i32_ed0c::new(v, v_2, v_3, v_4, v_5, v_6, v_7, v_8, v_9)
}

pub unsafe fn Values_i32_i32_i32(v: i32, v_2: i32, v_3: i32) -> ValueArray_i32_i32_i32 {
    ValueArray_i32_i32_i32::new(v, v_2, v_3)
}

pub unsafe fn Values_SharedFlag_SharedFlag(v: SharedFlag, v_2: SharedFlag) -> ValueArray_SharedFlag_SharedFlag {
    ValueArray_SharedFlag_SharedFlag::new(v, v_2)
}

pub unsafe fn Values_FlagAndName_81f8(
    v: FlagAndName,
    v_2: FlagAndName,
    v_3: FlagAndName,
    v_4: FlagAndName,
) -> ValueArray_FlagAndName_bebd {
    ValueArray_FlagAndName_bebd::new(v, v_2, v_3, v_4)
}

pub unsafe fn Values_MachineType_57f7(
    v: MachineType,
    v_2: MachineType,
    v_3: MachineType,
    v_4: MachineType,
    v_5: MachineType,
    v_6: MachineType,
    v_7: MachineType,
    v_8: MachineType,
    v_9: MachineType,
    v_10: MachineType,
    v_11: MachineType,
) -> ValueArray_MachineType_7d2b {
    ValueArray_MachineType_7d2b::new(v, v_2, v_3, v_4, v_5, v_6, v_7, v_8, v_9, v_10, v_11)
}

pub unsafe fn Values_e1a6(
    v: MicrotaskQueueTestConfig,
    v_2: MicrotaskQueueTestConfig,
    v_3: MicrotaskQueueTestConfig,
    v_4: MicrotaskQueueTestConfig,
) -> ValueArray_2dd0 {
    ValueArray_2dd0::new(v, v_2, v_3, v_4)
}

pub unsafe fn Values_FunctionId_FunctionId_FunctionId(
    v: Runtime_FunctionId,
    v_2: Runtime_FunctionId,
    v_3: Runtime_FunctionId,
) -> ValueArray_FunctionId_FunctionId_FunctionId {
    ValueArray_FunctionId_FunctionId_FunctionId::new(v, v_2, v_3)
}

pub unsafe fn Values_WriteBarrierKind_0c2f(
    v: WriteBarrierKind,
    v_2: WriteBarrierKind,
) -> ValueArray_WriteBarrierKind_2bb7 {
    ValueArray_WriteBarrierKind_2bb7::new(v, v_2)
}

pub unsafe fn Values_AddressType_AddressType(v: AddressType, v_2: AddressType) -> ValueArray_AddressType_AddressType {
    ValueArray_AddressType_AddressType::new(v, v_2)
}

pub unsafe fn Values_CompileType_130d(
    v: CompileType,
    v_2: CompileType,
    v_3: CompileType,
) -> ValueArray_CompileType_0198 {
    ValueArray_CompileType_0198::new(v, v_2, v_3)
}

pub unsafe fn Values_f850(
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
) -> ValueArray_fb8a {
    ValueArray_fb8a::new(v, v_2, v_3, v_4, v_5, v_6, v_7, v_8, v_9, v_10, v_11, v_12)
}

pub unsafe fn Values_4ec6(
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
) -> ValueArray_0687 {
    ValueArray_0687::new(v, v_2, v_3, v_4, v_5, v_6, v_7, v_8, v_9, v_10, v_11)
}

pub unsafe fn Values_bc6a(
    v: IndependentValueType,
    v_2: IndependentValueType,
    v_3: IndependentValueType,
    v_4: IndependentValueType,
    v_5: IndependentValueType,
    v_6: IndependentHeapType,
    v_7: IndependentHeapType,
    v_8: IndependentHeapType,
    v_9: IndependentHeapType,
) -> ValueArray_1235 {
    ValueArray_1235::new(v, v_2, v_3, v_4, v_5, v_6, v_7, v_8, v_9)
}

pub unsafe fn Values_TrapHandlerStyle_6bf4(
    v: TrapHandlerStyle,
    v_2: TrapHandlerStyle,
) -> ValueArray_TrapHandlerStyle_adef {
    ValueArray_TrapHandlerStyle_adef::new(v, v_2)
}

// Bool() allows generating tests with parameters in a set of (false, true).
//
// Synopsis:
// Bool()
//   - returns a generator producing sequences with elements {false, true}.
//
// It is useful when testing code that depends on Boolean flags. Combinations
// of multiple flags can be tested when several Bool()'s are combined using
// Combine() function.
//
// In the following example all tests in the test suite FlagDependentTest
// will be instantiated twice with parameters false and true.
//
// class FlagDependentTest : public testing::TestWithParam<bool> {
//   virtual void SetUp() {
//     external_flag = GetParam();
//   }
// }
// INSTANTIATE_TEST_SUITE_P(BoolSequence, FlagDependentTest, Bool());
//
#[inline]
pub unsafe fn Bool(ret: *mut ParamGenerator_bool) {
    ValueArray_bool_bool::to_ParamGenerator_bool_bool(ret, &Values_bool_bool(false, true));
}

// Combine() allows the user to combine two or more sequences to produce
// values of a Cartesian product of those sequences' elements.
//
// Synopsis:
// Combine(gen1, gen2, ..., genN)
//   - returns a generator producing sequences with elements coming from
//     the Cartesian product of elements from the sequences generated by
//     gen1, gen2, ..., genN. The sequence elements will have a type of
//     std::tuple<T1, T2, ..., TN> where T1, T2, ..., TN are the types
//     of elements from sequences produces by gen1, gen2, ..., genN.
//
// Example:
//
// This will instantiate tests in test suite AnimalTest each one with
// the parameter values tuple("cat", BLACK), tuple("cat", WHITE),
// tuple("dog", BLACK), and tuple("dog", WHITE):
//
// enum Color { BLACK, GRAY, WHITE };
// class AnimalTest
//     : public testing::TestWithParam<std::tuple<const char*, Color> > {...};
//
// TEST_P(AnimalTest, AnimalLooksNice) {...}
//
// INSTANTIATE_TEST_SUITE_P(AnimalVariations, AnimalTest,
//                          Combine(Values("cat", "dog"),
//                                  Values(BLACK, WHITE)));
//
// This will instantiate tests in FlagDependentTest with all variations of two
// Boolean flags:
//
// class FlagDependentTest
//     : public testing::TestWithParam<std::tuple<bool, bool> > {
//   virtual void SetUp() {
//     // Assigns external_flag_1 and external_flag_2 values from the tuple.
//     std::tie(external_flag_1, external_flag_2) = GetParam();
//   }
// };
//
// TEST_P(FlagDependentTest, TestFeature1) {
//   // Test your code using external_flag_1 and external_flag_2 here.
// }
// INSTANTIATE_TEST_SUITE_P(TwoBoolSequence, FlagDependentTest,
//                          Combine(Bool(), Bool()));
//
pub unsafe fn Combine_b8b1(
    ret: *mut CartesianProductHolder_bf7d,
    g: *const ParamGenerator_bool,
    g_2: *const ParamGenerator_bool,
) {
    *ret = CartesianProductHolder_bf7d::new_ParamGenerator_bool_ref(g, g_2);
}

pub unsafe fn Combine_8b8e(
    ret: *mut CartesianProductHolder_18ad,
    g: *const ParamGenerator_MachineRepresentation,
    g_2: *const CartesianProductHolder_7e77,
) {
    *ret = CartesianProductHolder_18ad::new_ParamGenerator_MachineRepresentation_ref(g, g_2);
}

pub unsafe fn Combine_ba4a(
    ret: *mut CartesianProductHolder_be97,
    g: *const ParamGenerator_MachineRepresentation,
    g_2: *const ParamGenerator_MachineType,
) {
    *ret = CartesianProductHolder_be97::new_ParamGenerator_MachineRepresentation_ref(g, g_2);
}

pub unsafe fn Combine_a2e9(
    ret: *mut CartesianProductHolder_7e77,
    g: *const ParamGenerator_MachineRepresentation,
    g_2: *const ValueArray_WriteBarrierKind_2bb7,
) {
    *ret = CartesianProductHolder_7e77::new_ParamGenerator_MachineRepresentation_ref(g, g_2);
}

pub unsafe fn Combine_b8bc(
    ret: *mut CartesianProductHolder_66c7,
    g: *const ParamGenerator_ParameterType,
    g_2: *const ParamGenerator_i32,
) {
    *ret = CartesianProductHolder_66c7::new_ParamGenerator_ParameterType_ref(g, g_2);
}

pub unsafe fn Combine_ee55(
    ret: *mut CartesianProductHolder_c81c,
    g: ValueArray_i32_i32_i32,
    g_2: *const ParamGenerator_TestCaseData,
) {
    *ret = CartesianProductHolder_c81c::new_ValueArray_i32_i32_i32_ref(g, g_2);
}

pub unsafe fn Combine_a77a(
    g: *const ValueArray_fb8a,
    g_2: ValueArray_bool_bool,
    g_3: ValueArray_bool_bool,
) -> CartesianProductHolder_b160 {
    CartesianProductHolder_b160::new(g, g_2, g_3)
}

pub unsafe fn Combine_6e2b(
    g: *const ValueArray_0687,
    g_2: ValueArray_SharedFlag_SharedFlag,
) -> CartesianProductHolder_4bcd {
    CartesianProductHolder_4bcd::new(g, g_2)
}

pub unsafe fn Combine_301a(
    g: *const ValueArray_1235,
    g_2: ValueArray_bool_bool,
    g_3: ValueArray_bool_bool,
) -> CartesianProductHolder_0963 {
    CartesianProductHolder_0963::new(g, g_2, g_3)
}

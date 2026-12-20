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

use crate::lib::__bit_reference::__bit_iterator_vector_bool_1;
use crate::lib::__filesystem::path::path;
use crate::lib::__iterator::wrap_iter::{__wrap_iter, __wrap_iter_const_SharedFlag_ptr};
use crate::lib::__vector::vector::{
    __Cr_vector_SharedOperator_8ccd9, __Cr_vector_SharedOperator_f8759, vector_AddOrSub128, vector_ArchShuffle,
    vector_BigO, vector_BinaryOperation, vector_BoundedLoop, vector_BoundedPartialLoop, vector_ElementAccess,
    vector_FlagAndName, vector_JsType, vector_LoadWithToInt64Extension, vector_MachInst2, vector_MachineType,
    vector_MemoryAccess, vector_MicrotaskQueueTestConfig, vector_OverflowBinopOp, vector_PureOperator,
    vector_SharedFlag, vector_ShuffleWithZeroInput, vector_SwizzleConstants, vector_TestCaseData, vector_ValueType,
    vector_i32, vector_path,
};
use crate::lib::__vector::vector_bool::vector_bool;
use crate::opaque::SharedFlagTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::compiler::simplified_operator::ElementAccess;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::runtime::runtime::Runtime_FunctionId;
use crate::src::wasm::value_type::{IndependentHeapType, IndependentValueType, ValueType};
use crate::src::wasm::wasm_module::AddressType;
use crate::test_::unittests::compiler::common_operator_unittest::SharedOperator;
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::ParameterType;
use crate::test_::unittests::compiler::simplified_operator_unittest::PureOperator;
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{BoundedLoop, BoundedPartialLoop};
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
use crate::test_::unittests::copies::lib::tuple::{__tuple_impl_1de0, __tuple_impl_fff3};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    FlatTupleBase_15f7, FlatTupleBase_563e, FlatTupleBase_64b5, FlatTupleBase_7021, FlatTupleBase_888a,
    FlatTupleBase_a171, FlatTupleBase_ac4b, FlatTupleBase_f06c, FlatTupleBase_f6db,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{RangeGenerator_i32_i32,
ValueArray_fb8a};
use crate::test_::unittests::execution::microtask_queue_unittest::MicrotaskQueueTestConfig;
use crate::test_::unittests::flags::flag_definitions_unittest::FlagAndName;
use crate::test_::unittests::interpreter::source_positions_unittest::TestCaseData;
use crate::test_::unittests::wasm::trap_handler_native_unittest::TrapHandlerStyle;
use crate::test_::unittests::wasm::wasm_usecounters::CompileType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    CartesianProductHolder_18ad, CartesianProductHolder_4bcd, CartesianProductHolder_66c7, CartesianProductHolder_7e77,
    CartesianProductHolder_be97, CartesianProductHolder_bf7d, CartesianProductHolder_c81c, ParamGenerator,
    ParamGeneratorInterface, ParamGeneratorInterface_SharedFlag, ParamGenerator_SharedFlag, ValueArray_0687,
    ValueArray_1235, ValueArray_MachineType_7d2b, ValueArray_SharedFlag_SharedFlag, ValueArray_i32_i32_i32_i32_ed0c,
    ValuesInIteratorRangeGenerator, ValuesInIteratorRangeGenerator_SharedFlag, internal_CartesianProductHolder_9a64f,
    internal_ValueArray_a8cdf, internal_ValueArray_b7f49, internal_ValueArray_cb361,
};

// Functions producing parameter generators.
//
// Google Test uses these generators to produce parameters for value-
// parameterized tests. When a parameterized test suite is instantiated
// with a particular generator, Google Test creates and runs tests
// for each element in the sequence produced by the generator.
//
// In the following sample, tests from test suite FooTest are instantiated
// each three times with parameter values 3, 5, and 8:
//
// class FooTest : public TestWithParam<int> { ... };
//
// TEST_P(FooTest, TestThis) {
// }
// TEST_P(FooTest, TestThat) {
// }
// INSTANTIATE_TEST_SUITE_P(TestSequence, FooTest, Values(3, 5, 8));
//

/// Range() returns generators providing sequences of values in a range.
///
/// Synopsis:
/// Range(start, end)
///   - returns a generator producing a sequence of values {start, start+1,
///     start+2, ..., }.
/// Range(start, end, step)
///   - returns a generator producing a sequence of values {start, start+step,
///     start+step+step, ..., }.
/// Notes:
///   * The generated sequences never include end. For example, Range(1, 5)
///     returns a generator producing a sequence {1, 2, 3, 4}. Range(1, 9, 2)
///     returns a generator producing {1, 3, 5, 7}.
///   * start and end must have the same type. That type may be any integral or
///     floating-point type or a user defined type satisfying these conditions:
///     * It must be assignable (have operator=() defined).
///     * It must have operator+() (operator+(int-compatible type) for
///       two-operand version).
///     * It must have operator<() defined.
///     Elements in the resulting sequences will also have that type.
///   * Condition start < end must be satisfied in order for resulting sequences
///     to contain any elements.
///
pub unsafe fn Range_i32_i32(ret: *mut ParamGenerator<i32>, start: i32, end: i32, step: i32) {
    *ret = ParamGenerator::<i32>::new_ParamGeneratorInterface_i32_ptr(rt::new_at(
        rt::operator_new(size_of::<RangeGenerator_i32_i32>()) as *mut RangeGenerator_i32_i32,
        RangeGenerator_i32_i32::new(start, end, step),
    ) as *mut ParamGeneratorInterface<i32>);
}

pub unsafe fn Range_i32(ret: *mut ParamGenerator<i32>, start: i32, end: i32) { Range_i32_i32(ret, start, end, 1); }

/// ValuesIn() function allows generation of tests with parameters coming from
/// a container.
///
/// Synopsis:
/// ValuesIn(const T (&array)[N])
///   - returns a generator producing sequences with elements from
///     a C-style array.
/// ValuesIn(const Container& container)
///   - returns a generator producing sequences with elements from
///     an STL-style container.
/// ValuesIn(Iterator begin, Iterator end)
///   - returns a generator producing sequences with elements from
///     a range [begin, end) defined by a pair of STL-style iterators. These
///     iterators can also be plain C pointers.
///
/// Please note that ValuesIn copies the values from the containers
/// passed in and keeps them to generate tests in RUN_ALL_TESTS().
///
/// Examples:
///
/// This instantiates tests from test suite StringTest
/// each with C-string values of "foo", "bar", and "baz":
///
/// const char* strings[] = {"foo", "bar", "baz"};
/// INSTANTIATE_TEST_SUITE_P(StringSequence, StringTest, ValuesIn(strings));
///
/// This instantiates tests from test suite StlStringTest
/// each with STL strings with values "a" and "b":
///
/// ::std::vector< ::std::string> GetParameterStrings() {
///   ::std::vector< ::std::string> v;
///   v.push_back("a");
///   v.push_back("b");
///   return v;
/// }
///
/// INSTANTIATE_TEST_SUITE_P(CharSequence,
///                          StlStringTest,
///                          ValuesIn(GetParameterStrings()));
///
///
/// This will also instantiate tests from CharTest
/// each with parameter values 'a' and 'b':
///
/// ::std::list<char> GetParameterChars() {
///   ::std::list<char> list;
///   list.push_back('a');
///   list.push_back('b');
///   return list;
/// }
/// ::std::list<char> l = GetParameterChars();
/// INSTANTIATE_TEST_SUITE_P(CharSequence2,
///                          CharTest,
///                          ValuesIn(l.begin(), l.end()));
///
pub unsafe fn ValuesIn_const_MachineRepresentation_ptr(
    ret: *mut ParamGenerator<u8>,
    begin: *const MachineRepresentation,
    end: *const MachineRepresentation,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator<u8, vector_JsType>>())
        as *mut ValuesInIteratorRangeGenerator<u8, vector_JsType>;
    ValuesInIteratorRangeGenerator::<u8, vector_JsType>::ctor_const_MachineRepresentation_ptr(p_1, begin, end);
    *ret = ParamGenerator::<u8>::new_ParamGeneratorInterface_MachineRepresentation_ptr(
        p_1 as *mut ParamGeneratorInterface<u8>,
    );
}

pub unsafe fn ValuesIn_const_MachineType_ptr(
    ret: *mut ParamGenerator<MachineType>,
    begin: *const MachineType,
    end: *const MachineType,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator<MachineType, vector_MachineType>>())
        as *mut ValuesInIteratorRangeGenerator<MachineType, vector_MachineType>;
    ValuesInIteratorRangeGenerator::<MachineType, vector_MachineType>::ctor_const_MachineType_ptr(p_1, begin, end);
    *ret = ParamGenerator::<MachineType>::new_ParamGeneratorInterface_MachineType_ptr(
        p_1 as *mut ParamGeneratorInterface<MachineType>,
    );
}

pub unsafe fn ValuesIn_const_ParameterType_ptr(
    ret: *mut ParamGenerator<i32>,
    begin: *const ParameterType,
    end: *const ParameterType,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator<i32, vector_i32>>())
        as *mut ValuesInIteratorRangeGenerator<i32, vector_i32>;
    ValuesInIteratorRangeGenerator::<i32, vector_i32>::ctor_const_ParameterType_ptr(p_1, begin, end);
    *ret =
        ParamGenerator::<i32>::new_ParamGeneratorInterface_ParameterType_ptr(p_1 as *mut ParamGeneratorInterface<i32>);
}

pub unsafe fn ValuesIn_const_ElementAccess_ptr(
    ret: *mut ParamGenerator<ElementAccess>,
    begin: *const ElementAccess,
    end: *const ElementAccess,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator<ElementAccess, vector_ElementAccess>>())
        as *mut ValuesInIteratorRangeGenerator<ElementAccess, vector_ElementAccess>;
    ValuesInIteratorRangeGenerator::<ElementAccess, vector_ElementAccess>::ctor_const_ElementAccess_ptr(
        p_1, begin, end,
    );
    *ret = ParamGenerator::<ElementAccess>::new_ParamGeneratorInterface_ElementAccess_ptr(
        p_1 as *mut ParamGeneratorInterface<ElementAccess>,
    );
}

pub unsafe fn testing_ValuesIn_const_SharedOperator_ptr_SharedOperator_ptr_SharedOperator_ptr_298_e4d11(
    ret: *mut ParamGenerator<SharedOperator>,
    begin: *const SharedOperator,
    end: *const SharedOperator,
) {
    let p_1 = rt::operator_new(size_of::<
        ValuesInIteratorRangeGenerator<SharedOperator, __Cr_vector_SharedOperator_8ccd9>,
    >()) as *mut ValuesInIteratorRangeGenerator<SharedOperator, __Cr_vector_SharedOperator_8ccd9>;
    ValuesInIteratorRangeGenerator::<SharedOperator, __Cr_vector_SharedOperator_8ccd9>::internal_ctor_const_SharedOperator_ptr_SharedOperator_ptr_SharedOperator_ptr_303_3348e(p_1, begin, end);
    *ret = ParamGenerator::<SharedOperator>::internal_new_ParamGeneratorInterface_SharedOperator_ptr_c46f1(
        p_1 as *mut ParamGeneratorInterface<SharedOperator>,
    );
}

pub unsafe fn testing_ValuesIn_const_SharedOperator_ptr_SharedOperator_ptr_SharedOperator_ptr_298_18b74(
    ret: *mut ParamGenerator<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>,
    begin: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    end: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
) {
    let p_1 = rt::operator_new(size_of::<
        ValuesInIteratorRangeGenerator<
            crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
            __Cr_vector_SharedOperator_f8759,
        >,
    >())
        as *mut ValuesInIteratorRangeGenerator<
            crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
            __Cr_vector_SharedOperator_f8759,
        >;
    ValuesInIteratorRangeGenerator::<
        crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
        __Cr_vector_SharedOperator_f8759,
    >::internal_ctor_const_SharedOperator_ptr_SharedOperator_ptr_SharedOperator_ptr_303_e6ec5(p_1, begin, end);
    *ret = ParamGenerator::<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>::internal_new_ParamGeneratorInterface_SharedOperator_ptr_ea10c(p_1 as *mut ParamGeneratorInterface<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>);
}

pub unsafe fn ValuesIn_const_PureOperator_ptr(
    ret: *mut ParamGenerator<PureOperator>,
    begin: *const PureOperator,
    end: *const PureOperator,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator<PureOperator, vector_PureOperator>>())
        as *mut ValuesInIteratorRangeGenerator<PureOperator, vector_PureOperator>;
    ValuesInIteratorRangeGenerator::<PureOperator, vector_PureOperator>::ctor_const_PureOperator_ptr(p_1, begin, end);
    *ret = ParamGenerator::<PureOperator>::new_ParamGeneratorInterface_PureOperator_ptr(
        p_1 as *mut ParamGeneratorInterface<PureOperator>,
    );
}

pub unsafe fn ValuesIn_const_BinaryOperation_ptr(
    ret: *mut ParamGenerator<BinaryOperation>,
    begin: *const BinaryOperation,
    end: *const BinaryOperation,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator<BinaryOperation, vector_BinaryOperation>>())
        as *mut ValuesInIteratorRangeGenerator<BinaryOperation, vector_BinaryOperation>;
    ValuesInIteratorRangeGenerator::<BinaryOperation, vector_BinaryOperation>::ctor_const_BinaryOperation_ptr(
        p_1, begin, end,
    );
    *ret = ParamGenerator::<BinaryOperation>::new_ParamGeneratorInterface_BinaryOperation_ptr(
        p_1 as *mut ParamGeneratorInterface<BinaryOperation>,
    );
}

pub unsafe fn ValuesIn_18bc(
    ret: *mut ParamGenerator<LoadWithToInt64Extension>,
    begin: *const LoadWithToInt64Extension,
    end: *const LoadWithToInt64Extension,
) {
    let p_1 = rt::operator_new(size_of::<
        ValuesInIteratorRangeGenerator<LoadWithToInt64Extension, vector_LoadWithToInt64Extension>,
    >())
        as *mut ValuesInIteratorRangeGenerator<LoadWithToInt64Extension, vector_LoadWithToInt64Extension>;
    ValuesInIteratorRangeGenerator::<LoadWithToInt64Extension, vector_LoadWithToInt64Extension>::ctor_f609(
        p_1, begin, end,
    );
    *ret = ParamGenerator::<LoadWithToInt64Extension>::new_ParamGeneratorInterface_LoadWithToInt64Extension_ptr(
        p_1 as *mut ParamGeneratorInterface<LoadWithToInt64Extension>,
    );
}

pub unsafe fn ValuesIn_const_MachInst2_ptr(
    ret: *mut ParamGenerator<MachInst2>,
    begin: *const MachInst2,
    end: *const MachInst2,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator<MachInst2, vector_MachInst2>>())
        as *mut ValuesInIteratorRangeGenerator<MachInst2, vector_MachInst2>;
    ValuesInIteratorRangeGenerator::<MachInst2, vector_MachInst2>::ctor_const_MachInst2_ptr(p_1, begin, end);
    *ret = ParamGenerator::<MachInst2>::new_ParamGeneratorInterface_MachInst2_ptr(
        p_1 as *mut ParamGeneratorInterface<MachInst2>,
    );
}

pub unsafe fn ValuesIn_const_MemoryAccess_ptr(
    ret: *mut ParamGenerator<MemoryAccess>,
    begin: *const MemoryAccess,
    end: *const MemoryAccess,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator<MemoryAccess, vector_MemoryAccess>>())
        as *mut ValuesInIteratorRangeGenerator<MemoryAccess, vector_MemoryAccess>;
    ValuesInIteratorRangeGenerator::<MemoryAccess, vector_MemoryAccess>::ctor_const_MemoryAccess_ptr(p_1, begin, end);
    *ret = ParamGenerator::<MemoryAccess>::new_ParamGeneratorInterface_MemoryAccess_ptr(
        p_1 as *mut ParamGeneratorInterface<MemoryAccess>,
    );
}

pub unsafe fn ValuesIn_const_AddOrSub128_ptr(
    ret: *mut ParamGenerator<AddOrSub128>,
    begin: *const AddOrSub128,
    end: *const AddOrSub128,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator<AddOrSub128, vector_AddOrSub128>>())
        as *mut ValuesInIteratorRangeGenerator<AddOrSub128, vector_AddOrSub128>;
    ValuesInIteratorRangeGenerator::<AddOrSub128, vector_AddOrSub128>::ctor_const_AddOrSub128_ptr(p_1, begin, end);
    *ret = ParamGenerator::<AddOrSub128>::new_ParamGeneratorInterface_AddOrSub128_ptr(
        p_1 as *mut ParamGeneratorInterface<AddOrSub128>,
    );
}

pub unsafe fn ValuesIn_const_ArchShuffle_ptr(
    ret: *mut ParamGenerator<ArchShuffle>,
    begin: *const ArchShuffle,
    end: *const ArchShuffle,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator<ArchShuffle, vector_ArchShuffle>>())
        as *mut ValuesInIteratorRangeGenerator<ArchShuffle, vector_ArchShuffle>;
    ValuesInIteratorRangeGenerator::<ArchShuffle, vector_ArchShuffle>::ctor_const_ArchShuffle_ptr(p_1, begin, end);
    *ret = ParamGenerator::<ArchShuffle>::new_ParamGeneratorInterface_ArchShuffle_ptr(
        p_1 as *mut ParamGeneratorInterface<ArchShuffle>,
    );
}

pub unsafe fn ValuesIn_const_BoundedLoop_ptr(
    ret: *mut ParamGenerator<BoundedLoop>,
    begin: *const BoundedLoop,
    end: *const BoundedLoop,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator<BoundedLoop, vector_BoundedLoop>>())
        as *mut ValuesInIteratorRangeGenerator<BoundedLoop, vector_BoundedLoop>;
    ValuesInIteratorRangeGenerator::<BoundedLoop, vector_BoundedLoop>::ctor_const_BoundedLoop_ptr(p_1, begin, end);
    *ret = ParamGenerator::<BoundedLoop>::new_ParamGeneratorInterface_BoundedLoop_ptr(
        p_1 as *mut ParamGeneratorInterface<BoundedLoop>,
    );
}

pub unsafe fn ValuesIn_const_BoundedPartialLoop_ptr(
    ret: *mut ParamGenerator<BoundedPartialLoop>,
    begin: *const BoundedPartialLoop,
    end: *const BoundedPartialLoop,
) {
    let p_1 =
        rt::operator_new(size_of::<ValuesInIteratorRangeGenerator<BoundedPartialLoop, vector_BoundedPartialLoop>>())
            as *mut ValuesInIteratorRangeGenerator<BoundedPartialLoop, vector_BoundedPartialLoop>;
    ValuesInIteratorRangeGenerator::<BoundedPartialLoop, vector_BoundedPartialLoop>::ctor_const_BoundedPartialLoop_ptr(
        p_1, begin, end,
    );
    *ret = ParamGenerator::<BoundedPartialLoop>::new_ParamGeneratorInterface_BoundedPartialLoop_ptr(
        p_1 as *mut ParamGeneratorInterface<BoundedPartialLoop>,
    );
}

pub unsafe fn ValuesIn_const_OverflowBinopOp_ptr(
    ret: *mut ParamGenerator<OverflowBinopOp>,
    begin: *const OverflowBinopOp,
    end: *const OverflowBinopOp,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator<OverflowBinopOp, vector_OverflowBinopOp>>())
        as *mut ValuesInIteratorRangeGenerator<OverflowBinopOp, vector_OverflowBinopOp>;
    ValuesInIteratorRangeGenerator::<OverflowBinopOp, vector_OverflowBinopOp>::ctor_const_OverflowBinopOp_ptr(
        p_1, begin, end,
    );
    *ret = ParamGenerator::<OverflowBinopOp>::new_ParamGeneratorInterface_OverflowBinopOp_ptr(
        p_1 as *mut ParamGeneratorInterface<OverflowBinopOp>,
    );
}

pub unsafe fn ValuesIn_const_ShuffleWithZeroInput_ptr(
    ret: *mut ParamGenerator<ShuffleWithZeroInput>,
    begin: *const ShuffleWithZeroInput,
    end: *const ShuffleWithZeroInput,
) {
    let p_1 = rt::operator_new(size_of::<
        ValuesInIteratorRangeGenerator<ShuffleWithZeroInput, vector_ShuffleWithZeroInput>,
    >()) as *mut ValuesInIteratorRangeGenerator<ShuffleWithZeroInput, vector_ShuffleWithZeroInput>;
    ValuesInIteratorRangeGenerator::<ShuffleWithZeroInput, vector_ShuffleWithZeroInput>::ctor_const_ShuffleWithZeroInput_ptr(p_1, begin, end);
    *ret = ParamGenerator::<ShuffleWithZeroInput>::new_ParamGeneratorInterface_ShuffleWithZeroInput_ptr(
        p_1 as *mut ParamGeneratorInterface<ShuffleWithZeroInput>,
    );
}

pub unsafe fn ValuesIn_const_SwizzleConstants_ptr(
    ret: *mut ParamGenerator<SwizzleConstants>,
    begin: *const SwizzleConstants,
    end: *const SwizzleConstants,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator<SwizzleConstants, vector_SwizzleConstants>>())
        as *mut ValuesInIteratorRangeGenerator<SwizzleConstants, vector_SwizzleConstants>;
    ValuesInIteratorRangeGenerator::<SwizzleConstants, vector_SwizzleConstants>::ctor_const_SwizzleConstants_ptr(
        p_1, begin, end,
    );
    *ret = ParamGenerator::<SwizzleConstants>::new_ParamGeneratorInterface_SwizzleConstants_ptr(
        p_1 as *mut ParamGeneratorInterface<SwizzleConstants>,
    );
}

pub unsafe fn ValuesIn_const_TestCaseData_ptr(
    ret: *mut ParamGenerator<TestCaseData>,
    begin: *const TestCaseData,
    end: *const TestCaseData,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator<TestCaseData, vector_TestCaseData>>())
        as *mut ValuesInIteratorRangeGenerator<TestCaseData, vector_TestCaseData>;
    ValuesInIteratorRangeGenerator::<TestCaseData, vector_TestCaseData>::ctor_const_TestCaseData_ptr(p_1, begin, end);
    *ret = ParamGenerator::<TestCaseData>::new_ParamGeneratorInterface_TestCaseData_ptr(
        p_1 as *mut ParamGeneratorInterface<TestCaseData>,
    );
}

pub unsafe fn ValuesIn___bit_iterator_vector_bool_1(
    ret: *mut ParamGenerator<bool>,
    begin: __bit_iterator_vector_bool_1,
    end: __bit_iterator_vector_bool_1,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator<bool, vector_bool>>())
        as *mut ValuesInIteratorRangeGenerator<bool, vector_bool>;
    ValuesInIteratorRangeGenerator::<bool, vector_bool>::ctor___bit_iterator_vector_bool_1(p_1, begin, end);
    *ret = ParamGenerator::<bool>::new_ParamGeneratorInterface_bool_ptr(p_1 as *mut ParamGeneratorInterface<bool>);
}

pub unsafe fn ValuesIn___wrap_iter_const_i32_ptr(
    ret: *mut ParamGenerator<i32>,
    begin: __wrap_iter<*const i32>,
    end: __wrap_iter<*const i32>,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator<i32, vector_i32>>())
        as *mut ValuesInIteratorRangeGenerator<i32, vector_i32>;
    ValuesInIteratorRangeGenerator::<i32, vector_i32>::ctor___wrap_iter_const_i32_ptr(p_1, begin, end);
    *ret = ParamGenerator::<i32>::new_ParamGeneratorInterface_i32_ptr(p_1 as *mut ParamGeneratorInterface<i32>);
}

pub unsafe fn ValuesIn___wrap_iter_const_path_ptr(
    ret: *mut ParamGenerator<path>,
    begin: __wrap_iter<*const path>,
    end: __wrap_iter<*const path>,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator<path, vector_path>>())
        as *mut ValuesInIteratorRangeGenerator<path, vector_path>;
    ValuesInIteratorRangeGenerator::<path, vector_path>::ctor___wrap_iter_const_path_ptr(p_1, begin, end);
    *ret = ParamGenerator::<path>::new_ParamGeneratorInterface_path_ptr(p_1 as *mut ParamGeneratorInterface<path>);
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
    ret: *mut ParamGenerator<FlagAndName>,
    begin: __wrap_iter<*const FlagAndName>,
    end: __wrap_iter<*const FlagAndName>,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator<FlagAndName, vector_FlagAndName>>())
        as *mut ValuesInIteratorRangeGenerator<FlagAndName, vector_FlagAndName>;
    ValuesInIteratorRangeGenerator::<FlagAndName, vector_FlagAndName>::ctor_1e1e(p_1, begin, end);
    *ret = ParamGenerator::<FlagAndName>::new_ParamGeneratorInterface_FlagAndName_ptr(
        p_1 as *mut ParamGeneratorInterface<FlagAndName>,
    );
}

pub unsafe fn ValuesIn_ace2(
    ret: *mut ParamGenerator<MachineType>,
    begin: __wrap_iter<*const MachineType>,
    end: __wrap_iter<*const MachineType>,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator<MachineType, vector_MachineType>>())
        as *mut ValuesInIteratorRangeGenerator<MachineType, vector_MachineType>;
    ValuesInIteratorRangeGenerator::<MachineType, vector_MachineType>::ctor_cae3(p_1, begin, end);
    *ret = ParamGenerator::<MachineType>::new_ParamGeneratorInterface_MachineType_ptr(
        p_1 as *mut ParamGeneratorInterface<MachineType>,
    );
}

pub unsafe fn ValuesIn_b8f5(
    ret: *mut ParamGenerator<MicrotaskQueueTestConfig>,
    begin: __wrap_iter<*const MicrotaskQueueTestConfig>,
    end: __wrap_iter<*const MicrotaskQueueTestConfig>,
) {
    let p_1 = rt::operator_new(size_of::<
        ValuesInIteratorRangeGenerator<MicrotaskQueueTestConfig, vector_MicrotaskQueueTestConfig>,
    >())
        as *mut ValuesInIteratorRangeGenerator<MicrotaskQueueTestConfig, vector_MicrotaskQueueTestConfig>;
    ValuesInIteratorRangeGenerator::<MicrotaskQueueTestConfig, vector_MicrotaskQueueTestConfig>::ctor_5c09(
        p_1, begin, end,
    );
    *ret = ParamGenerator::<MicrotaskQueueTestConfig>::new_ParamGeneratorInterface_MicrotaskQueueTestConfig_ptr(
        p_1 as *mut ParamGeneratorInterface<MicrotaskQueueTestConfig>,
    );
}

pub unsafe fn ValuesIn___wrap_iter_const_FunctionId_ptr(
    ret: *mut ParamGenerator<i32>,
    begin: __wrap_iter<*const i32>,
    end: __wrap_iter<*const i32>,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator<i32, vector_i32>>())
        as *mut ValuesInIteratorRangeGenerator<i32, vector_i32>;
    ValuesInIteratorRangeGenerator::<i32, vector_i32>::ctor___wrap_iter_const_FunctionId_ptr(p_1, begin, end);
    *ret = ParamGenerator::<i32>::new_ParamGeneratorInterface_FunctionId_ptr(p_1 as *mut ParamGeneratorInterface<i32>);
}

pub unsafe fn ValuesIn_9cf3(ret: *mut ParamGenerator<u8>, begin: __wrap_iter<*const u8>, end: __wrap_iter<*const u8>) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator<u8, vector_JsType>>())
        as *mut ValuesInIteratorRangeGenerator<u8, vector_JsType>;
    ValuesInIteratorRangeGenerator::<u8, vector_JsType>::ctor_c8ec(p_1, begin, end);
    *ret =
        ParamGenerator::<u8>::new_ParamGeneratorInterface_WriteBarrierKind_ptr(p_1 as *mut ParamGeneratorInterface<u8>);
}

pub unsafe fn ValuesIn_5749(ret: *mut ParamGenerator<u8>, begin: __wrap_iter<*const u8>, end: __wrap_iter<*const u8>) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator<u8, vector_JsType>>())
        as *mut ValuesInIteratorRangeGenerator<u8, vector_JsType>;
    ValuesInIteratorRangeGenerator::<u8, vector_JsType>::ctor_c7a8(p_1, begin, end);
    *ret = ParamGenerator::<u8>::new_ParamGeneratorInterface_AddressType_ptr(p_1 as *mut ParamGeneratorInterface<u8>);
}

pub unsafe fn ValuesIn_1c47(
    ret: *mut ParamGenerator<CompileType>,
    begin: __wrap_iter<*const u32>,
    end: __wrap_iter<*const u32>,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator<CompileType, vector_BigO>>())
        as *mut ValuesInIteratorRangeGenerator<CompileType, vector_BigO>;
    ValuesInIteratorRangeGenerator::<CompileType, vector_BigO>::ctor_826f(p_1, begin, end);
    *ret = ParamGenerator::<CompileType>::new_ParamGeneratorInterface_CompileType_ptr(
        p_1 as *mut ParamGeneratorInterface<CompileType>,
    );
}

pub unsafe fn ValuesIn_f06f(
    ret: *mut ParamGenerator<i32>,
    begin: __wrap_iter<*const i32>,
    end: __wrap_iter<*const i32>,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator<i32, vector_i32>>())
        as *mut ValuesInIteratorRangeGenerator<i32, vector_i32>;
    ValuesInIteratorRangeGenerator::<i32, vector_i32>::ctor_2a94(p_1, begin, end);
    *ret = ParamGenerator::<i32>::new_ParamGeneratorInterface_TrapHandlerStyle_ptr(
        p_1 as *mut ParamGeneratorInterface<i32>,
    );
}

pub unsafe fn ValuesIn___wrap_iter_const_ValueType_ptr(
    ret: *mut ParamGenerator<ValueType>,
    begin: __wrap_iter<*const ValueType>,
    end: __wrap_iter<*const ValueType>,
) {
    let p_1 = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator<ValueType, vector_ValueType>>())
        as *mut ValuesInIteratorRangeGenerator<ValueType, vector_ValueType>;
    ValuesInIteratorRangeGenerator::<ValueType, vector_ValueType>::ctor___wrap_iter_const_ValueType_ptr(
        p_1, begin, end,
    );
    *ret = ParamGenerator::<ValueType>::new_ParamGeneratorInterface_ValueType_ptr(
        p_1 as *mut ParamGeneratorInterface<ValueType>,
    );
}

pub unsafe fn ValuesIn_MachineRepresentation_array_ref<const N: usize>(
    ret: *mut ParamGenerator<u8>,
    array: *const [MachineRepresentation; N],
) {
    ValuesIn_const_MachineRepresentation_ptr(
        ret,
        array as *const MachineRepresentation,
        (array as *const MachineRepresentation).add(N),
    );
}

pub unsafe fn ValuesIn_MachineType_11(ret: *mut ParamGenerator<MachineType>, array: *const [MachineType; 11]) {
    ValuesIn_const_MachineType_ptr(ret, array as *const MachineType, (array as *const MachineType).add(11));
}

pub unsafe fn ValuesIn_ParameterType_4(ret: *mut ParamGenerator<i32>, array: *const [ParameterType; 4]) {
    ValuesIn_const_ParameterType_ptr(ret, array as *const ParameterType, (array as *const ParameterType).add(4));
}

pub unsafe fn ValuesIn_ElementAccess_23(ret: *mut ParamGenerator<ElementAccess>, array: *const [ElementAccess; 23]) {
    ValuesIn_const_ElementAccess_ptr(ret, array as *const ElementAccess, (array as *const ElementAccess).add(23));
}

pub unsafe fn ValuesIn_SharedOperator_7(ret: *mut ParamGenerator<SharedOperator>, array: *const [SharedOperator; 7]) {
    testing_ValuesIn_const_SharedOperator_ptr_SharedOperator_ptr_SharedOperator_ptr_298_e4d11(
        ret,
        array as *const SharedOperator,
        (array as *const SharedOperator).add(7),
    );
}

pub unsafe fn ValuesIn_SharedOperator_5(
    ret: *mut ParamGenerator<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>,
    array: *const [crate::test_::unittests::compiler::js_operator_unittest::SharedOperator; 5],
) {
    testing_ValuesIn_const_SharedOperator_ptr_SharedOperator_ptr_SharedOperator_ptr_298_18b74(
        ret,
        array as *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
        (array as *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator).add(5),
    );
}

pub unsafe fn ValuesIn_PureOperator_32(ret: *mut ParamGenerator<PureOperator>, array: *const [PureOperator; 32]) {
    ValuesIn_const_PureOperator_ptr(ret, array as *const PureOperator, (array as *const PureOperator).add(32));
}

pub unsafe fn ValuesIn_BinaryOperation_20(
    ret: *mut ParamGenerator<BinaryOperation>,
    array: *const [BinaryOperation; 20],
) {
    ValuesIn_const_BinaryOperation_ptr(ret, array as *const BinaryOperation, (array as *const BinaryOperation).add(20));
}

pub unsafe fn ValuesIn_LoadWithToInt64Extension_5(
    ret: *mut ParamGenerator<LoadWithToInt64Extension>,
    array: *const [LoadWithToInt64Extension; 5],
) {
    ValuesIn_18bc(ret, array as *const LoadWithToInt64Extension, (array as *const LoadWithToInt64Extension).add(5));
}

pub unsafe fn ValuesIn_MachInst2_20(ret: *mut ParamGenerator<MachInst2>, array: *const [MachInst2; 20]) {
    ValuesIn_const_MachInst2_ptr(ret, array as *const MachInst2, (array as *const MachInst2).add(20));
}

pub unsafe fn ValuesIn_MemoryAccess_10(ret: *mut ParamGenerator<MemoryAccess>, array: *const [MemoryAccess; 10]) {
    ValuesIn_const_MemoryAccess_ptr(ret, array as *const MemoryAccess, (array as *const MemoryAccess).add(10));
}

pub unsafe fn ValuesIn_AddOrSub128_2(ret: *mut ParamGenerator<AddOrSub128>, array: *const [AddOrSub128; 2]) {
    ValuesIn_const_AddOrSub128_ptr(ret, array as *const AddOrSub128, (array as *const AddOrSub128).add(2));
}

pub unsafe fn ValuesIn_ArchShuffle_37(ret: *mut ParamGenerator<ArchShuffle>, array: *const [ArchShuffle; 37]) {
    ValuesIn_const_ArchShuffle_ptr(ret, array as *const ArchShuffle, (array as *const ArchShuffle).add(37));
}

pub unsafe fn ValuesIn<const N: usize>(ret: *mut ParamGenerator<BoundedLoop>, array: *const [BoundedLoop; N]) {
    ValuesIn_const_BoundedLoop_ptr(ret, array as *const BoundedLoop, (array as *const BoundedLoop).add(N));
}

pub unsafe fn ValuesIn_BoundedPartialLoop_5(
    ret: *mut ParamGenerator<BoundedPartialLoop>,
    array: *const [BoundedPartialLoop; 5],
) {
    ValuesIn_const_BoundedPartialLoop_ptr(
        ret,
        array as *const BoundedPartialLoop,
        (array as *const BoundedPartialLoop).add(5),
    );
}

pub unsafe fn ValuesIn_OverflowBinopOp_6(
    ret: *mut ParamGenerator<OverflowBinopOp>,
    array: *const [OverflowBinopOp; 6],
) {
    ValuesIn_const_OverflowBinopOp_ptr(ret, array as *const OverflowBinopOp, (array as *const OverflowBinopOp).add(6));
}

pub unsafe fn ValuesIn_ShuffleWithZeroInput_2(
    ret: *mut ParamGenerator<ShuffleWithZeroInput>,
    array: *const [ShuffleWithZeroInput; 2],
) {
    ValuesIn_const_ShuffleWithZeroInput_ptr(
        ret,
        array as *const ShuffleWithZeroInput,
        (array as *const ShuffleWithZeroInput).add(2),
    );
}

pub unsafe fn ValuesIn_SwizzleConstants_3(
    ret: *mut ParamGenerator<SwizzleConstants>,
    array: *const [SwizzleConstants; 3],
) {
    ValuesIn_const_SwizzleConstants_ptr(
        ret,
        array as *const SwizzleConstants,
        (array as *const SwizzleConstants).add(3),
    );
}

pub unsafe fn ValuesIn_TestCaseData_16(ret: *mut ParamGenerator<TestCaseData>, array: *const [TestCaseData; 16]) {
    ValuesIn_const_TestCaseData_ptr(ret, array as *const TestCaseData, (array as *const TestCaseData).add(16));
}

/// Forward declarations of ValuesIn(), which is implemented in
/// include/gtest/gtest-param-test.h.
pub unsafe fn ValuesIn_vector_bool(ret: *mut ParamGenerator<bool>, container: *const vector_bool) {
    ValuesIn___bit_iterator_vector_bool_1(ret, vector_bool::begin_const(container), vector_bool::end_const(container));
}

pub unsafe fn ValuesIn_vector_i32(ret: *mut ParamGenerator<i32>, container: *const vector_i32) {
    ValuesIn___wrap_iter_const_i32_ptr(ret, vector_i32::begin_const(container), vector_i32::end_const(container));
}

pub unsafe fn ValuesIn_vector_path(ret: *mut ParamGenerator<path>, container: *const vector_path) {
    ValuesIn___wrap_iter_const_path_ptr(ret, vector_path::begin_const(container), vector_path::end_const(container));
}

pub unsafe fn ValuesIn_vector_SharedFlag(ret: *mut ParamGenerator_SharedFlag, container: *const vector_SharedFlag) {
    ValuesIn___wrap_iter_const_SharedFlag_ptr(
        ret,
        vector_SharedFlag::begin_const(container),
        vector_SharedFlag::end_const(container),
    );
}

pub unsafe fn ValuesIn_vector_FlagAndName(ret: *mut ParamGenerator<FlagAndName>, container: *const vector_FlagAndName) {
    ValuesIn_b87b(ret, vector_FlagAndName::begin_const(container), vector_FlagAndName::end_const(container));
}

pub unsafe fn ValuesIn_vector_MachineType(ret: *mut ParamGenerator<MachineType>, container: *const vector_MachineType) {
    ValuesIn_ace2(ret, vector_MachineType::begin_const(container), vector_MachineType::end_const(container));
}

pub unsafe fn ValuesIn_vector_MicrotaskQueueTestConfig(
    ret: *mut ParamGenerator<MicrotaskQueueTestConfig>,
    container: *const vector_MicrotaskQueueTestConfig,
) {
    ValuesIn_b8f5(
        ret,
        vector_MicrotaskQueueTestConfig::begin_const(container),
        vector_MicrotaskQueueTestConfig::end_const(container),
    );
}

pub unsafe fn ValuesIn_vector_FunctionId(ret: *mut ParamGenerator<i32>, container: *const vector_i32) {
    ValuesIn___wrap_iter_const_FunctionId_ptr(
        ret,
        vector_i32::begin_const(container),
        vector_i32::end_const(container),
    );
}

pub unsafe fn ValuesIn_vector_WriteBarrierKind(ret: *mut ParamGenerator<u8>, container: *const vector_JsType) {
    ValuesIn_9cf3(ret, vector_JsType::begin_const(container), vector_JsType::end_const(container));
}

pub unsafe fn ValuesIn_vector_AddressType(ret: *mut ParamGenerator<u8>, container: *const vector_JsType) {
    ValuesIn_5749(ret, vector_JsType::begin_const(container), vector_JsType::end_const(container));
}

pub unsafe fn ValuesIn_vector_CompileType(ret: *mut ParamGenerator<CompileType>, container: *const vector_BigO) {
    ValuesIn_1c47(ret, vector_BigO::begin_const(container), vector_BigO::end_const(container));
}

pub unsafe fn ValuesIn_vector_TrapHandlerStyle(ret: *mut ParamGenerator<i32>, container: *const vector_i32) {
    ValuesIn_f06f(ret, vector_i32::begin_const(container), vector_i32::end_const(container));
}

pub unsafe fn ValuesIn_vector_ValueType(ret: *mut ParamGenerator<ValueType>, container: *const vector_ValueType) {
    ValuesIn___wrap_iter_const_ValueType_ptr(
        ret,
        vector_ValueType::begin_const(container),
        vector_ValueType::end_const(container),
    );
}

/// Values() allows generating tests from explicitly specified list of
/// parameters.
///
/// Synopsis:
/// Values(T v1, T v2, ..., T vN)
///   - returns a generator producing sequences with elements v1, v2, ..., vN.
///
/// For example, this instantiates tests from test suite BarTest each
/// with values "one", "two", and "three":
///
/// INSTANTIATE_TEST_SUITE_P(NumSequence,
///                          BarTest,
///                          Values("one", "two", "three"));
///
/// This instantiates tests from test suite BazTest each with values 1, 2, 3.5.
/// The exact type of values will depend on the type of parameter in BazTest.
///
/// INSTANTIATE_TEST_SUITE_P(FloatingNumbers, BazTest, Values(1, 2, 3.5));
///
///
pub unsafe fn Values_bool_bool(v: bool, v_2: bool) -> internal_ValueArray_a8cdf<bool, FlatTupleBase_64b5> {
    internal_ValueArray_a8cdf::<bool, FlatTupleBase_64b5>::new(v, v_2)
}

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

pub unsafe fn Values_i32_i32_i32(v: i32, v_2: i32, v_3: i32) -> internal_ValueArray_cb361<i32, FlatTupleBase_888a> {
    internal_ValueArray_cb361::<i32, FlatTupleBase_888a>::new(v, v_2, v_3)
}

pub unsafe fn Values_SharedFlag_SharedFlag(
    v: StrongAlias<SharedFlagTag, bool>,
    v_2: StrongAlias<SharedFlagTag, bool>,
) -> ValueArray_SharedFlag_SharedFlag {
    ValueArray_SharedFlag_SharedFlag::new_SharedFlag(v, v_2)
}

pub unsafe fn Values_FlagAndName_81f8(
    v: FlagAndName,
    v_2: FlagAndName,
    v_3: FlagAndName,
    v_4: FlagAndName,
) -> internal_ValueArray_b7f49<FlagAndName, FlatTupleBase_f06c> {
    internal_ValueArray_b7f49::<FlagAndName, FlatTupleBase_f06c>::new(v, v_2, v_3, v_4)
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
) -> internal_ValueArray_b7f49<MicrotaskQueueTestConfig, FlatTupleBase_a171> {
    internal_ValueArray_b7f49::<MicrotaskQueueTestConfig, FlatTupleBase_a171>::new_MicrotaskQueueTestConfig(
        v, v_2, v_3, v_4,
    )
}

pub unsafe fn Values_FunctionId_FunctionId_FunctionId(
    v: Runtime_FunctionId,
    v_2: Runtime_FunctionId,
    v_3: Runtime_FunctionId,
) -> internal_ValueArray_cb361<Runtime_FunctionId, FlatTupleBase_563e> {
    internal_ValueArray_cb361::<Runtime_FunctionId, FlatTupleBase_563e>::new_FunctionId(v, v_2, v_3)
}

pub unsafe fn Values_WriteBarrierKind_0c2f(
    v: WriteBarrierKind,
    v_2: WriteBarrierKind,
) -> internal_ValueArray_a8cdf<WriteBarrierKind, FlatTupleBase_15f7> {
    internal_ValueArray_a8cdf::<WriteBarrierKind, FlatTupleBase_15f7>::new_WriteBarrierKind(v, v_2)
}

pub unsafe fn Values_AddressType_AddressType(
    v: AddressType,
    v_2: AddressType,
) -> internal_ValueArray_a8cdf<AddressType, FlatTupleBase_7021> {
    internal_ValueArray_a8cdf::<AddressType, FlatTupleBase_7021>::new_AddressType(v, v_2)
}

pub unsafe fn Values_CompileType_130d(
    v: CompileType,
    v_2: CompileType,
    v_3: CompileType,
) -> internal_ValueArray_cb361<CompileType, FlatTupleBase_f6db> {
    internal_ValueArray_cb361::<CompileType, FlatTupleBase_f6db>::new_CompileType(v, v_2, v_3)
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
    ValueArray_0687::new_IndependentValueType(v, v_2, v_3, v_4, v_5, v_6, v_7, v_8, v_9, v_10, v_11)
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
    ValueArray_1235::new_IndependentValueType(v, v_2, v_3, v_4, v_5, v_6, v_7, v_8, v_9)
}

pub unsafe fn Values_TrapHandlerStyle_6bf4(
    v: TrapHandlerStyle,
    v_2: TrapHandlerStyle,
) -> internal_ValueArray_a8cdf<TrapHandlerStyle, FlatTupleBase_ac4b> {
    internal_ValueArray_a8cdf::<TrapHandlerStyle, FlatTupleBase_ac4b>::new_TrapHandlerStyle(v, v_2)
}

/// Bool() allows generating tests with parameters in a set of (false, true).
///
/// Synopsis:
/// Bool()
///   - returns a generator producing sequences with elements {false, true}.
///
/// It is useful when testing code that depends on Boolean flags. Combinations
/// of multiple flags can be tested when several Bool()'s are combined using
/// Combine() function.
///
/// In the following example all tests in the test suite FlagDependentTest
/// will be instantiated twice with parameters false and true.
///
/// class FlagDependentTest : public testing::TestWithParam<bool> {
///   virtual void SetUp() {
///     external_flag = GetParam();
///   }
/// }
/// INSTANTIATE_TEST_SUITE_P(BoolSequence, FlagDependentTest, Bool());
///
#[inline]
pub unsafe fn Bool(ret: *mut ParamGenerator<bool>) {
    internal_ValueArray_a8cdf::<bool, FlatTupleBase_64b5>::to_ParamGenerator_bool_bool(
        ret,
        &Values_bool_bool(false, true),
    );
}

/// Combine() allows the user to combine two or more sequences to produce
/// values of a Cartesian product of those sequences' elements.
///
/// Synopsis:
/// Combine(gen1, gen2, ..., genN)
///   - returns a generator producing sequences with elements coming from
///     the Cartesian product of elements from the sequences generated by
///     gen1, gen2, ..., genN. The sequence elements will have a type of
///     std::tuple<T1, T2, ..., TN> where T1, T2, ..., TN are the types
///     of elements from sequences produces by gen1, gen2, ..., genN.
///
/// Example:
///
/// This will instantiate tests in test suite AnimalTest each one with
/// the parameter values tuple("cat", BLACK), tuple("cat", WHITE),
/// tuple("dog", BLACK), and tuple("dog", WHITE):
///
/// enum Color { BLACK, GRAY, WHITE };
/// class AnimalTest
///     : public testing::TestWithParam<std::tuple<const char*, Color> > {...};
///
/// TEST_P(AnimalTest, AnimalLooksNice) {...}
///
/// INSTANTIATE_TEST_SUITE_P(AnimalVariations, AnimalTest,
///                          Combine(Values("cat", "dog"),
///                                  Values(BLACK, WHITE)));
///
/// This will instantiate tests in FlagDependentTest with all variations of two
/// Boolean flags:
///
/// class FlagDependentTest
///     : public testing::TestWithParam<std::tuple<bool, bool> > {
///   virtual void SetUp() {
///     // Assigns external_flag_1 and external_flag_2 values from the tuple.
///     std::tie(external_flag_1, external_flag_2) = GetParam();
///   }
/// };
///
/// TEST_P(FlagDependentTest, TestFeature1) {
///   // Test your code using external_flag_1 and external_flag_2 here.
/// }
/// INSTANTIATE_TEST_SUITE_P(TwoBoolSequence, FlagDependentTest,
///                          Combine(Bool(), Bool()));
///
pub unsafe fn Combine_b8b1(
    ret: *mut CartesianProductHolder_bf7d,
    g: *const ParamGenerator<bool>,
    g_2: *const ParamGenerator<bool>,
) {
    *ret = CartesianProductHolder_bf7d::new_ParamGenerator_bool_ref(g, g_2);
}

pub unsafe fn Combine_8b8e(
    ret: *mut CartesianProductHolder_18ad,
    g: *const ParamGenerator<u8>,
    g_2: *const CartesianProductHolder_7e77,
) {
    *ret = CartesianProductHolder_18ad::new_ParamGenerator_MachineRepresentation_ref_Cartes(g, g_2);
}

pub unsafe fn Combine_ba4a(
    ret: *mut CartesianProductHolder_be97,
    g: *const ParamGenerator<u8>,
    g_2: *const ParamGenerator<MachineType>,
) {
    *ret = CartesianProductHolder_be97::new_ParamGenerator_MachineRepresentation_ref_ParamG(g, g_2);
}

pub unsafe fn Combine_a2e9(
    ret: *mut CartesianProductHolder_7e77,
    g: *const ParamGenerator<u8>,
    g_2: *const internal_ValueArray_a8cdf<WriteBarrierKind, FlatTupleBase_15f7>,
) {
    *ret = CartesianProductHolder_7e77::new_ParamGenerator_MachineRepresentation_ref_ValueA(g, g_2);
}

pub unsafe fn Combine_b8bc(
    ret: *mut CartesianProductHolder_66c7,
    g: *const ParamGenerator<i32>,
    g_2: *const ParamGenerator<i32>,
) {
    *ret = CartesianProductHolder_66c7::new_ParamGenerator_ParameterType_ref(g, g_2);
}

pub unsafe fn Combine_ee55(
    ret: *mut CartesianProductHolder_c81c,
    g: internal_ValueArray_cb361<i32, FlatTupleBase_888a>,
    g_2: *const ParamGenerator<TestCaseData>,
) {
    *ret = CartesianProductHolder_c81c::new_ValueArray_i32_i32_i32_ref(g, g_2);
}

pub unsafe fn Combine_a77a(
    g: *const ValueArray_fb8a,
    g_2: internal_ValueArray_a8cdf<bool, FlatTupleBase_64b5>,
    g_3: internal_ValueArray_a8cdf<bool, FlatTupleBase_64b5>,
) -> internal_CartesianProductHolder_9a64f<ValueArray_fb8a, __tuple_impl_fff3> {
    internal_CartesianProductHolder_9a64f::<ValueArray_fb8a, __tuple_impl_fff3>::new_ValueArray_fb8a_ref(g, g_2, g_3)
}

pub unsafe fn Combine_6e2b(
    g: *const ValueArray_0687,
    g_2: ValueArray_SharedFlag_SharedFlag,
) -> CartesianProductHolder_4bcd {
    CartesianProductHolder_4bcd::new_ValueArray_0687_ref(g, g_2)
}

pub unsafe fn Combine_301a(
    g: *const ValueArray_1235,
    g_2: internal_ValueArray_a8cdf<bool, FlatTupleBase_64b5>,
    g_3: internal_ValueArray_a8cdf<bool, FlatTupleBase_64b5>,
) -> internal_CartesianProductHolder_9a64f<ValueArray_1235, __tuple_impl_1de0> {
    internal_CartesianProductHolder_9a64f::<ValueArray_1235, __tuple_impl_1de0>::new(g, g_2, g_3)
}

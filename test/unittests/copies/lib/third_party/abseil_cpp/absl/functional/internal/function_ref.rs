// Copyright 2019 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/abseil-cpp/absl/functional/internal/function_ref.h

use crate::experimental::fuzztests::modules_fuzztest::ModuleGraphSpec;
use crate::lib::__functional::bind_front::__bind_front_t;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair_const_string_Value;
use crate::lib::__vector::vector::{vector_FuzzBinopOp, vector_JsType, vector_Module, vector_i32, vector_u16};
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::json::value::Value;
use crate::lib::list::{list_98dd, list_CopyableAny, list_c7b7, list_c801, list_i32};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::AnyInvocable;
use crate::lib::third_party::abseil_cpp::absl::functional::internal::any_invocable::{CoreImpl_0_void_ce91, Impl};
use crate::lib::third_party::abseil_cpp::absl::functional::internal::function_ref::{
    VoidPtr, functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_2d677,
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_3fb7b,
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_4efc1,
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_ce603,
    functional_internal_InvokeObject_VoidPtr_usize_73_44845, functional_internal_InvokeObject_VoidPtr_usize_73_7a53b,
};
use crate::lib::third_party::abseil_cpp::absl::strings::cord::Cord;
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::FormatRawSink;
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;
use crate::lib::tuple::{
    __Cr_tuple_39ed7, tuple_292b, tuple_8356, tuple_CopyableAny_7dda, tuple_WasmOpcode_7741, tuple_WasmOpcode_Float32,
    tuple_WasmOpcode_Float32_Float32, tuple_WasmOpcode_ca5a, tuple_array_Simd128_4_a123, tuple_c20e, tuple_f893,
    tuple_fff1, tuple_i32_i32_vector_u8, tuple_i32_i32_vector_u8_bool, tuple_set_i32_set_i32,
    tuple_string_Flags_vector_u16, tuple_string_Flags_vector_u8, tuple_string_string, tuple_vector_i32_i32,
};
use crate::src::base::flags::Flags;
use crate::src::common::simd128::Simd128;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::ValueType;
use crate::test_::unittests::copies::lib::__functional::invoke::{
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_12dee,
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_1509f,
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_90887,
    __Cr_invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_28_14825,
    __Cr_invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_28_e5d59, invoke_2c3b, invoke_4c29, invoke_5cd5,
    invoke_687c, invoke_7249, invoke_HashKey_Hash_u8_i8_1_0_ref_usize, invoke_HashKey_Hash_u8_u8_1_0_ref_usize,
    invoke_Lambda_ref, invoke_Lambda_ref_205b, invoke_Lambda_ref_2dc0, invoke_Lambda_ref_3a5f, invoke_Lambda_ref_982c,
    invoke_Lambda_ref_9b20, invoke_Lambda_ref_FastTypeIdType_fn, invoke_Lambda_ref_b8e6, invoke_Lambda_ref_e88f,
    invoke_Lambda_ref_eae0, invoke_Lambda_ref_ed20, invoke_Lambda_ref_f82b, invoke_Lambda_ref_string_view_Cord_ref,
    invoke_Lambda_ref_void_ptr_usize, invoke_aeb5, invoke_bd9d, invoke_c49f, invoke_f18f, invoke_f83b,
    invoke_fn_ref_Float32_Float32,
};
use crate::test_::unittests::copies::lib::list::list_24c3;
use crate::test_::unittests::copies::lib::tuple::{
    __Cr___tuple_impl_c7c5_0c7c5, __tuple_impl_0162, __tuple_impl_0955, __tuple_impl_0d2a, __tuple_impl_10e1,
    __tuple_impl_188b, __tuple_impl_2773, __tuple_impl_3030, __tuple_impl_30aa, __tuple_impl_37aa, __tuple_impl_4a9f,
    __tuple_impl_4bba, __tuple_impl_55a5, __tuple_impl_6ce4, __tuple_impl_6f6c, __tuple_impl_72e5, __tuple_impl_7588,
    __tuple_impl_7823, __tuple_impl_b895, __tuple_impl_bdd7, __tuple_impl_c86d, __tuple_impl_c957, __tuple_impl_ca44,
    __tuple_impl_ca9e, __tuple_impl_cb8e, __tuple_impl_d4b5, __tuple_impl_d752, __tuple_impl_db2c, __tuple_impl_df00,
    __tuple_impl_e44b, __tuple_impl_e457, __tuple_impl_eabc, __tuple_impl_f250, __tuple_impl_f7e0,
};
use crate::test_::unittests::copies::lib::variant::variant_1f78;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl_WasmOpcode;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzExtMulPairwiseTree;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, Module, NumType, RecursionGroup, StructType,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKey_864a, HashKey_Hash_u16_u16_1_0, HashKey_Hash_u32_i32_1_0, HashKey_Hash_u8_i8_1_0, HashKey_Hash_u8_u8_1_0,
    HashKey_PrefilterHash_Prefilter_ptr_0_8, HashKey_StateHash_State_ptr_0_8, HashKey_d8e6, HashKey_e643, HashKey_ef0b,
};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::fuzzing_bit_gen::{
    FuzzingBitGen_InvokeMock_Lambda_154, FuzzingBitGen_InvokeMock_Lambda_call_Lambda,
};
use crate::third_party::fuzztest::src::fuzztest::init_fuzztest::{ListRegisteredTests_Lambda, RunSpecifiedFuzzTest_Lambda};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl_FieldType_1_661c, AggregateOfImpl_ModuleGraphSpec_b23a, AggregateOfImpl_array_Simd128_3_fe02,
    AggregateOfImpl_array_Simd128_4_f915,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImpl_bool, ArbitraryImpl_string,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl_set_i32_InRangeImpl_i32, SequenceContainerOfImpl_6df2,
    SequenceContainerOfImpl_string_InRangeImpl_i8, SequenceContainerOfImpl_vector_FieldType_ad7d,
    SequenceContainerOfImpl_vector_Module_Domain_Module, SequenceContainerOfImpl_vector_SubType_db79,
    SequenceContainerOfImpl_vector_ValType_dc8a, SequenceContainerOfImpl_vector_i32_InRangeImpl_i32,
    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl_PatternNode};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::MapImpl_fn_Domain_Value;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::OneOfImpl_a0e3;
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
use crate::third_party::fuzztest::src::fuzztest::internal::googletest_adaptor::RegisterFuzzTestsAsGoogleTests_Lambda;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{
    FuzzTest, FuzzTestFuzzerImpl, FuzzTestFuzzerImpl_ForEachInput_Lambda, FuzzTestFuzzerImpl_Input,
    FuzzTestFuzzerImpl_MinimizeCorpusIfInMinimizationMode_Lambda, FuzzTestFuzzerImpl_PopulateFromSeeds_Lambda,
    FuzzTestFuzzerImpl_ReadReproducerToMinimize_Lambda, FuzzTestFuzzerImpl_TryReadCorpusFromFiles_Lambda,
    Runtime_PrintReport_Lambda_327, Runtime_PrintReport_Lambda_345,
};
use crate::third_party::fuzztest::src::fuzztest::internal::status::SetMessage_Lambda;
use crate::third_party::fuzztest::src::fuzztest::internal::subprocess::{
    RunCommand_Lambda_351, RunCommand_Lambda_352, RunCommand_Lambda_353,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AggregatePrinter_4064_PrintCorpusValue_Lambda, AggregatePrinter_9d32_PrintCorpusValue_Lambda,
    AggregatePrinter_fd57_PrintCorpusValue_Lambda,
};
use crate::third_party::re2::src::re2::dfa::DFA_State;
use crate::third_party::re2::src::re2::regexp::Regexp;

pub unsafe fn InvokeObject_Lambda_ref_void_8712_plain(
    p0: usize,
    p1: usize,
    p2: Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
) {
    InvokeObject_Lambda_ref_void_8712(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

///
/// InvokeObject and InvokeFunction provide static "Invoke" functions that can be
/// used as Invokers for objects or functions respectively.
///
/// static_cast<R> handles the case the return type is void.
pub unsafe fn InvokeObject_Lambda_ref_void_8712(
    ptr: VoidPtr,
    args: FastTypeIdType,
    args_3: Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
) {
    invoke_Lambda_ref_FastTypeIdType_fn(ptr.obj as *mut FuzzingBitGen_InvokeMock_Lambda_call_Lambda, args, args_3);
}

pub unsafe fn InvokeObject_Lambda_ref_void_void_ptr_usize_plain(p0: usize, p1: *mut rt::c_void, p2: usize) {
    InvokeObject_Lambda_ref_void_void_ptr_usize(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn InvokeObject_Lambda_ref_void_void_ptr_usize(ptr: VoidPtr, args: *mut rt::c_void, args_3: usize) {
    invoke_Lambda_ref_void_ptr_usize(ptr.obj as *mut FuzzingBitGen_InvokeMock_Lambda_154, args, args_3);
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_FuzzTest_ref_plain_VoidPtr_FuzzTest_ref_73_200d9(
    p0: usize,
    p1: *mut FuzzTest,
) {
    functional_internal_InvokeObject_Lambda_ref_void_FuzzTest_ref_VoidPtr_FuzzTest_ref_73_41a7f(rt::same_bytes(p0), p1)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_FuzzTest_ref_VoidPtr_FuzzTest_ref_73_41a7f(
    ptr: VoidPtr,
    args: *mut FuzzTest,
) {
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_1509f(
        ptr.obj as *mut ListRegisteredTests_Lambda,
        args,
    );
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_FuzzTest_ref_plain_VoidPtr_FuzzTest_ref_73_023a1(
    p0: usize,
    p1: *mut FuzzTest,
) {
    functional_internal_InvokeObject_Lambda_ref_void_FuzzTest_ref_VoidPtr_FuzzTest_ref_73_6f73d(rt::same_bytes(p0), p1)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_FuzzTest_ref_VoidPtr_FuzzTest_ref_73_6f73d(
    ptr: VoidPtr,
    args: *mut FuzzTest,
) {
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_90887(
        ptr.obj as *mut RunSpecifiedFuzzTest_Lambda,
        args,
    );
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_FuzzTest_ref_plain_VoidPtr_FuzzTest_ref_73_69348(
    p0: usize,
    p1: *mut FuzzTest,
) {
    functional_internal_InvokeObject_Lambda_ref_void_FuzzTest_ref_VoidPtr_FuzzTest_ref_73_9966d(rt::same_bytes(p0), p1)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_FuzzTest_ref_VoidPtr_FuzzTest_ref_73_9966d(
    ptr: VoidPtr,
    args: *mut FuzzTest,
) {
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_12dee(
        ptr.obj as *mut RegisterFuzzTestsAsGoogleTests_Lambda,
        args,
    );
}

pub unsafe fn InvokeObject_Lambda_ref_void_de0b_plain(
    p0: usize,
    p1: basic_string_view<i8, char_traits_i8>,
    p2: usize,
    p3: *mut FuzzTestFuzzerImpl_Input,
) {
    InvokeObject_Lambda_ref_void_de0b(rt::same_bytes(p0), p1, rt::same_bytes(p2), p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_de0b(
    ptr: VoidPtr,
    args: basic_string_view<i8, char_traits_i8>,
    args_3: __Cr_optional_15d95<i32>,
    args_4: *mut FuzzTestFuzzerImpl_Input,
) {
    invoke_Lambda_ref_2dc0(ptr.obj as *mut FuzzTestFuzzerImpl_TryReadCorpusFromFiles_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_1256_plain(
    p0: usize,
    p1: basic_string_view<i8, char_traits_i8>,
    p2: usize,
    p3: *mut FuzzTestFuzzerImpl_Input,
) {
    InvokeObject_Lambda_ref_void_1256(rt::same_bytes(p0), p1, rt::same_bytes(p2), p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_1256(
    ptr: VoidPtr,
    args: basic_string_view<i8, char_traits_i8>,
    args_3: __Cr_optional_15d95<i32>,
    args_4: *mut FuzzTestFuzzerImpl_Input,
) {
    invoke_Lambda_ref_e88f(ptr.obj as *mut FuzzTestFuzzerImpl_PopulateFromSeeds_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_62f3_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    InvokeObject_Lambda_ref_void_62f3(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_62f3(
    ptr: VoidPtr,
    args: FormatRawSink,
    args_3: usize,
    args_4: basic_string_view<i8, char_traits_i8>,
) {
    invoke_Lambda_ref_ed20(ptr.obj as *mut Runtime_PrintReport_Lambda_327, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_9f0f_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    InvokeObject_Lambda_ref_void_9f0f(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_9f0f(
    ptr: VoidPtr,
    args: FormatRawSink,
    args_3: usize,
    args_4: basic_string_view<i8, char_traits_i8>,
) {
    invoke_Lambda_ref_3a5f(ptr.obj as *mut Runtime_PrintReport_Lambda_345, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_a610_plain(
    p0: usize,
    p1: basic_string_view<i8, char_traits_i8>,
    p2: usize,
    p3: *mut FuzzTestFuzzerImpl_Input,
) {
    InvokeObject_Lambda_ref_void_a610(rt::same_bytes(p0), p1, rt::same_bytes(p2), p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_a610(
    ptr: VoidPtr,
    args: basic_string_view<i8, char_traits_i8>,
    args_3: __Cr_optional_15d95<i32>,
    args_4: *mut FuzzTestFuzzerImpl_Input,
) {
    invoke_Lambda_ref_f82b(ptr.obj as *mut FuzzTestFuzzerImpl_ReadReproducerToMinimize_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_8908_plain(
    p0: *mut Status,
    p1: usize,
    p2: basic_string_view<i8, char_traits_i8>,
    p3: usize,
    p4: *mut basic_string<i8>,
) {
    InvokeObject_Lambda_ref_8908(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3), p4)
}

pub unsafe fn InvokeObject_Lambda_ref_8908(
    ret: *mut Status,
    ptr: VoidPtr,
    args: basic_string_view<i8, char_traits_i8>,
    args_3: __Cr_optional_15d95<i32>,
    args_4: *mut basic_string<i8>,
) {
    invoke_Lambda_ref_9b20(ret, ptr.obj as *mut FuzzTestFuzzerImpl_ForEachInput_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_1d96_plain(
    p0: usize,
    p1: basic_string_view<i8, char_traits_i8>,
    p2: usize,
    p3: *mut FuzzTestFuzzerImpl_Input,
) {
    InvokeObject_Lambda_ref_void_1d96(rt::same_bytes(p0), p1, rt::same_bytes(p2), p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_1d96(
    ptr: VoidPtr,
    args: basic_string_view<i8, char_traits_i8>,
    args_3: __Cr_optional_15d95<i32>,
    args_4: *mut FuzzTestFuzzerImpl_Input,
) {
    invoke_Lambda_ref_b8e6(
        ptr.obj as *mut FuzzTestFuzzerImpl_MinimizeCorpusIfInMinimizationMode_Lambda,
        args,
        args_3,
        args_4,
    );
}

pub unsafe fn InvokeObject_Lambda_ref_void_9f6c_plain(
    p0: usize,
    p1: basic_string_view<i8, char_traits_i8>,
    p2: *const Cord,
) {
    InvokeObject_Lambda_ref_void_9f6c(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn InvokeObject_Lambda_ref_void_9f6c(
    ptr: VoidPtr,
    args: basic_string_view<i8, char_traits_i8>,
    args_3: *const Cord,
) {
    invoke_Lambda_ref_string_view_Cord_ref(ptr.obj as *mut SetMessage_Lambda, args, args_3);
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_string_view_plain_VoidPtr_string_view_73_e25f5(
    p0: usize,
    p1: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_Lambda_ref_void_string_view_VoidPtr_string_view_73_e047c(rt::same_bytes(p0), p1)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_string_view_VoidPtr_string_view_73_e047c(
    ptr: VoidPtr,
    args: basic_string_view<i8, char_traits_i8>,
) {
    __Cr_invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_28_14825(ptr.obj as *mut RunCommand_Lambda_351, args);
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_string_view_plain_VoidPtr_string_view_73_3d231(
    p0: usize,
    p1: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_Lambda_ref_void_string_view_VoidPtr_string_view_73_0cd58(rt::same_bytes(p0), p1)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_string_view_VoidPtr_string_view_73_0cd58(
    ptr: VoidPtr,
    args: basic_string_view<i8, char_traits_i8>,
) {
    __Cr_invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_28_e5d59(ptr.obj as *mut RunCommand_Lambda_352, args);
}

pub unsafe fn InvokeObject_Lambda_ref_bool_plain(p0: usize) -> bool { InvokeObject_Lambda_ref_bool(rt::same_bytes(p0)) }

pub unsafe fn InvokeObject_Lambda_ref_bool(ptr: VoidPtr) -> bool {
    invoke_Lambda_ref(ptr.obj as *mut RunCommand_Lambda_353)
}

pub unsafe fn InvokeObject_Lambda_ref_void_f63a_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_3fb7b::<
        tuple_set_i32_set_i32,
        0,
        AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
        AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
        list_i32,
        list_i32,
        __tuple_impl_e44b,
        __tuple_impl_c86d,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_1d12_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    InvokeObject_Lambda_ref_void_1d12(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_610f_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    InvokeObject_Lambda_ref_void_610f(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_ae62_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_4efc1::<
        __Cr_array_b7f31<i32, 4>,
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        __Cr_array_b7f31<i32, 4>,
        __tuple_impl_0d2a,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_1583_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_3fb7b::<
        __Cr_array_b7f31<Simd128, 2>,
        0,
        Domain<Simd128>,
        Domain<Simd128>,
        CopyableAny,
        CopyableAny,
        __tuple_impl_d752,
        __tuple_impl_eabc,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_02d8_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_ce603::<
        NumType,
        1,
        ElementOfImpl<ValueType>,
        ElementOfImplCorpusType,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_747d_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_3fb7b::<
        tuple_vector_i32_i32,
        0,
        SequenceContainerOfImpl_vector_i32_InRangeImpl_i32,
        InRangeImpl<i32>,
        vector_i32,
        i32,
        __tuple_impl_55a5,
        __tuple_impl_ca44,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_fe10_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_4efc1::<
        tuple_i32_i32_vector_u8_bool,
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
        ArbitraryImpl_bool,
        tuple_i32_i32_vector_u8_bool,
        __tuple_impl_f7e0,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_585d_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_ce603::<
        Module,
        1,
        SequenceContainerOfImpl_6df2,
        list_24c3,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_ae6c_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_ce603::<
        __Cr_tuple_39ed7<vector_Module>,
        0,
        SequenceContainerOfImpl_vector_Module_Domain_Module,
        list_CopyableAny,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_2648_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_ce603::<
        StructType,
        1,
        SequenceContainerOfImpl_vector_FieldType_ad7d,
        list_c801,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_dfaa_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_3fb7b::<
        pair_const_string_Value,
        0,
        ArbitraryImpl_string,
        Domain<Value>,
        basic_string<i8>,
        CopyableAny,
        __tuple_impl_2773,
        __tuple_impl_0955,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_84d5_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_ce603::<
        __Cr_tuple_39ed7<ModuleGraphSpec>,
        0,
        AggregateOfImpl_ModuleGraphSpec_b23a,
        tuple_fff1,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_b9c0_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_ce603::<
        __Cr_tuple_39ed7<basic_string<i8>>,
        0,
        ArbitraryImpl_string,
        basic_string<i8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_3699_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_3fb7b::<
        tuple_WasmOpcode_Float32,
        0,
        ElementOfImpl_WasmOpcode,
        Domain<Float32>,
        ElementOfImplCorpusType,
        CopyableAny,
        __tuple_impl_3030,
        __tuple_impl_4a9f,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_117f_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_2d677::<
        tuple_WasmOpcode_Float32_Float32,
        ElementOfImpl_WasmOpcode,
        Domain<Float32>,
        Domain<Float32>,
        ElementOfImplCorpusType,
        CopyableAny,
        CopyableAny,
        __tuple_impl_10e1,
        __tuple_impl_ca9e,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_7060_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_2d677::<
        __Cr_array_b7f31<Simd128, 3>,
        Domain<Simd128>,
        Domain<Simd128>,
        Domain<Simd128>,
        CopyableAny,
        CopyableAny,
        CopyableAny,
        __tuple_impl_7823,
        __tuple_impl_bdd7,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_c602_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_2d677::<
        tuple_string_Flags_vector_u16,
        InGrammarImpl_PatternNode,
        Domain<Flags<i32>>,
        Domain<vector_u16>,
        ASTNode,
        CopyableAny,
        CopyableAny,
        __tuple_impl_e457,
        __tuple_impl_cb8e,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_f793_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_3fb7b::<
        FieldType,
        1,
        OneOfImpl_a0e3,
        ArbitraryImpl_bool,
        variant_1f78,
        bool,
        __tuple_impl_c957,
        __tuple_impl_db2c,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_a083_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    InvokeObject_Lambda_ref_void_a083(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_c9c7_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_3fb7b::<
        FunctionType,
        1,
        SequenceContainerOfImpl_vector_ValType_dc8a,
        SequenceContainerOfImpl_vector_ValType_dc8a,
        list_98dd,
        list_98dd,
        __tuple_impl_6f6c,
        __tuple_impl_30aa,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_620e_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_2d677::<
        tuple_i32_i32_vector_u8,
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
        i32,
        i32,
        vector_JsType,
        __tuple_impl_d4b5,
        __tuple_impl_b895,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_a96d_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_3fb7b::<
        RecursionGroup,
        1,
        SequenceContainerOfImpl_vector_SubType_db79,
        ElementOfImpl<bool, vector_bool>,
        list_c7b7,
        ElementOfImplCorpusType,
        __tuple_impl_37aa,
        __tuple_impl_df00,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_0500_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_ce603::<
        __Cr_tuple_39ed7<basic_string<i8>>,
        0,
        MapImpl_fn_Domain_Value,
        __Cr_tuple_39ed7<CopyableAny>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_6cb4_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_4efc1::<
        __Cr_array_b7f31<Simd128, 4>,
        Domain<Simd128>,
        Domain<Simd128>,
        Domain<Simd128>,
        Domain<Simd128>,
        tuple_CopyableAny_7dda,
        __tuple_impl_72e5,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_2d56_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_ce603::<
        ArrayType,
        1,
        AggregateOfImpl_FieldType_1_661c,
        tuple_f893,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_11f6_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_4efc1::<
        tuple_WasmOpcode_7741,
        ElementOfImpl_WasmOpcode,
        AggregateOfImpl_array_Simd128_3_fe02,
        InRangeImpl<i32>,
        ArbitraryImpl_bool,
        tuple_292b,
        __tuple_impl_0162,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_df94_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_ce603::<
        __Cr_tuple_39ed7<i32>,
        0,
        InRangeImpl<i32>,
        i32,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_e0a8_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_2d677::<
        tuple_string_Flags_vector_u8,
        InGrammarImpl_PatternNode,
        Domain<Flags<i32>>,
        Domain<vector_JsType>,
        ASTNode,
        CopyableAny,
        CopyableAny,
        __tuple_impl_e457,
        __tuple_impl_7588,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_003a_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_4efc1::<
        tuple_WasmOpcode_ca5a,
        ElementOfImpl_WasmOpcode,
        ElementOfImpl_WasmOpcode,
        Domain<Simd128>,
        FilterImpl<vector_FuzzBinopOp>,
        tuple_c20e,
        __Cr___tuple_impl_c7c5_0c7c5,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_b83d_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_3fb7b::<
        tuple_string_string,
        0,
        SequenceContainerOfImpl_string_InRangeImpl_i8,
        SequenceContainerOfImpl_string_InRangeImpl_i8,
        basic_string<i8>,
        basic_string<i8>,
        __tuple_impl_188b,
        __tuple_impl_6ce4,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_fa6a_plain(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, char_traits_i8>,
) {
    functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_4efc1::<
        tuple_array_Simd128_4_a123,
        AggregateOfImpl_array_Simd128_4_f915,
        Domain<FuzzExtMulPairwiseTree>,
        InRangeImpl<i32>,
        ArbitraryImpl_bool,
        tuple_8356,
        __tuple_impl_f250,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_a083(
    ptr: VoidPtr,
    args: FormatRawSink,
    args_3: usize,
    args_4: basic_string_view<i8, char_traits_i8>,
) {
    invoke_Lambda_ref_205b(ptr.obj as *mut AggregatePrinter_4064_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_610f(
    ptr: VoidPtr,
    args: FormatRawSink,
    args_3: usize,
    args_4: basic_string_view<i8, char_traits_i8>,
) {
    invoke_Lambda_ref_982c(ptr.obj as *mut AggregatePrinter_9d32_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_1d12(
    ptr: VoidPtr,
    args: FormatRawSink,
    args_3: usize,
    args_4: basic_string_view<i8, char_traits_i8>,
) {
    invoke_Lambda_ref_eae0(ptr.obj as *mut AggregatePrinter_fd57_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_295a_plain(p0: usize, p1: usize) -> usize {
    functional_internal_InvokeObject_VoidPtr_usize_73_7a53b::<*mut DFA_State, DFA_State>(rt::same_bytes(p0), p1)
}

pub unsafe fn InvokeObject_2ddf_plain(p0: usize, p1: usize) -> usize {
    functional_internal_InvokeObject_VoidPtr_usize_73_7a53b::<*mut Regexp, Regexp>(rt::same_bytes(p0), p1)
}

pub unsafe fn InvokeObject_6ca5_plain(p0: usize, p1: usize) -> usize { InvokeObject_6ca5(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_6ca5(ptr: VoidPtr, args: usize) -> usize { invoke_2c3b(ptr.obj as *mut HashKey_e643, args) }

pub unsafe fn InvokeObject_ada5_plain(p0: usize, p1: usize) -> usize { InvokeObject_ada5(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_ada5(ptr: VoidPtr, args: usize) -> usize { invoke_7249(ptr.obj as *mut HashKey_864a, args) }

pub unsafe fn InvokeObject_9fb6_plain(p0: usize, p1: usize) -> usize {
    functional_internal_InvokeObject_VoidPtr_usize_73_44845::<i32>(rt::same_bytes(p0), p1)
}

pub unsafe fn InvokeObject_988f_plain(p0: usize, p1: usize) -> usize { InvokeObject_988f(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_988f(ptr: VoidPtr, args: usize) -> usize { invoke_f18f(ptr.obj as *mut HashKey_d8e6, args) }

pub unsafe fn InvokeObject_45d4_plain(p0: usize, p1: usize) -> usize {
    functional_internal_InvokeObject_VoidPtr_usize_73_44845::<u16>(rt::same_bytes(p0), p1)
}

pub unsafe fn InvokeObject_a908_plain(p0: usize, p1: usize) -> usize { InvokeObject_a908(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_a908(ptr: VoidPtr, args: usize) -> usize {
    invoke_HashKey_Hash_u8_i8_1_0_ref_usize(ptr.obj as *mut HashKey_Hash_u8_i8_1_0, args)
}

pub unsafe fn InvokeObject_b30a_plain(p0: usize, p1: usize) -> usize { InvokeObject_b30a(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_b30a(ptr: VoidPtr, args: usize) -> usize {
    invoke_HashKey_Hash_u8_u8_1_0_ref_usize(ptr.obj as *mut HashKey_Hash_u8_u8_1_0, args)
}

pub unsafe fn InvokeObject_85a9_plain(p0: usize, p1: usize) -> usize { InvokeObject_85a9(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_85a9(ptr: VoidPtr, args: usize) -> usize {
    invoke_c49f(ptr.obj as *mut HashKey_Hash_u32_i32_1_0, args)
}

pub unsafe fn InvokeObject_18d0_plain(p0: usize, p1: usize) -> usize { InvokeObject_18d0(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_18d0(ptr: VoidPtr, args: usize) -> usize {
    invoke_bd9d(ptr.obj as *mut HashKey_Hash_u16_u16_1_0, args)
}

pub unsafe fn InvokeObject_be81_plain(p0: usize, p1: usize) -> usize { InvokeObject_be81(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_be81(ptr: VoidPtr, args: usize) -> usize { invoke_4c29(ptr.obj as *mut HashKey_ef0b, args) }

pub unsafe fn InvokeObject_57df_plain(p0: usize, p1: usize) -> usize { InvokeObject_57df(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_57df(ptr: VoidPtr, args: usize) -> usize {
    invoke_f83b(ptr.obj as *mut HashKey_StateHash_State_ptr_0_8, args)
}

pub unsafe fn InvokeObject_e66b_plain(p0: usize, p1: usize) -> usize { InvokeObject_e66b(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_e66b(ptr: VoidPtr, args: usize) -> usize {
    invoke_687c(ptr.obj as *mut HashKey_PrefilterHash_Prefilter_ptr_0_8, args)
}

pub unsafe fn InvokeObject_b572_plain(
    p0: usize,
    p1: basic_string_view<i8, char_traits_i8>,
    p2: Span<basic_string<i8>>,
) {
    InvokeObject_b572(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn InvokeObject_b572(
    ptr: VoidPtr,
    args: basic_string_view<i8, char_traits_i8>,
    args_3: Span<basic_string<i8>>,
) {
    invoke_5cd5(ptr.obj as *const AnyInvocable<Impl<CoreImpl_0_void_ce91>>, args, args_3);
}

pub unsafe fn InvokeObject_5ec2_plain(
    p0: usize,
    p1: basic_string_view<i8, char_traits_i8>,
    p2: usize,
    p3: *mut FuzzTestFuzzerImpl_Input,
) {
    InvokeObject_5ec2(rt::same_bytes(p0), p1, rt::same_bytes(p2), p3)
}

pub unsafe fn InvokeObject_5ec2(
    ptr: VoidPtr,
    args: basic_string_view<i8, char_traits_i8>,
    args_3: __Cr_optional_15d95<i32>,
    args_4: *mut FuzzTestFuzzerImpl_Input,
) {
    invoke_aeb5(ptr.obj as *mut __bind_front_t<*mut FuzzTestFuzzerImpl, __tuple_impl_4bba>, args, args_3, args_4);
}

pub unsafe fn InvokeFunction_fn_Float32_Float32_Float32(mut ptr: VoidPtr, args: Float32, args_3: Float32) -> Float32 {
    let f: Option<unsafe fn(u32, u32) -> Float32> =
        rt::bit_cast(rt::plain_callback::<_, Option<unsafe fn()>>(*ptr.fun()));
    invoke_fn_ref_Float32_Float32(f, args, args_3)
}

pub unsafe fn InvokeFunction_fn_Float32_Float32_Float32_plain(p0: usize, p1: u32, p2: u32) -> Float32 {
    InvokeFunction_fn_Float32_Float32_Float32(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

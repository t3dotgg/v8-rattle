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

use crate::lib::__optional::optional::optional_i32;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::absl_AnyInvocable_fn_1c00c;
use crate::lib::third_party::abseil_cpp::absl::functional::internal::function_ref::VoidPtr;
use crate::lib::third_party::abseil_cpp::absl::strings::cord::Cord;
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::FormatRawSink;
use crate::src::utils::boxed_float::Float32;
use crate::test_::unittests::copies::lib::__functional::bind_front::__bind_front_t_member_FuzzTestFuzzerImpl_ptr;
use crate::test_::unittests::copies::lib::__functional::invoke::{
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_12dee,
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_1509f,
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_90887,
    __Cr_invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_28_14825,
    __Cr_invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_28_e5d59, invoke_20d4, invoke_24e3, invoke_2c3b,
    invoke_4c29, invoke_5cd5, invoke_687c, invoke_7249, invoke_HashKey_Hash_u8_i8_1_0_ref_usize,
    invoke_HashKey_Hash_u8_u8_1_0_ref_usize, invoke_Lambda_ref, invoke_Lambda_ref_00e9, invoke_Lambda_ref_089e,
    invoke_Lambda_ref_0ea5, invoke_Lambda_ref_205b, invoke_Lambda_ref_23bc, invoke_Lambda_ref_25e2,
    invoke_Lambda_ref_2dc0, invoke_Lambda_ref_2e81, invoke_Lambda_ref_3367, invoke_Lambda_ref_3a5f,
    invoke_Lambda_ref_3b12, invoke_Lambda_ref_3ba1, invoke_Lambda_ref_4873, invoke_Lambda_ref_50c6,
    invoke_Lambda_ref_53f6, invoke_Lambda_ref_61d0, invoke_Lambda_ref_8bbc, invoke_Lambda_ref_90bb,
    invoke_Lambda_ref_97f7, invoke_Lambda_ref_982c, invoke_Lambda_ref_9b20, invoke_Lambda_ref_FastTypeIdType_fn,
    invoke_Lambda_ref_a0a2, invoke_Lambda_ref_a398, invoke_Lambda_ref_a4b8, invoke_Lambda_ref_a7c6,
    invoke_Lambda_ref_a920, invoke_Lambda_ref_b8e6, invoke_Lambda_ref_cd12, invoke_Lambda_ref_cf14,
    invoke_Lambda_ref_cfea, invoke_Lambda_ref_dcf5, invoke_Lambda_ref_dfa9, invoke_Lambda_ref_e88f,
    invoke_Lambda_ref_eae0, invoke_Lambda_ref_ed20, invoke_Lambda_ref_ed2f, invoke_Lambda_ref_ed99,
    invoke_Lambda_ref_ef7e, invoke_Lambda_ref_f82b, invoke_Lambda_ref_string_view_Cord_ref,
    invoke_Lambda_ref_void_ptr_usize, invoke_aeb5, invoke_bd9d, invoke_c49f, invoke_eebd, invoke_f18f, invoke_f83b,
    invoke_fca1, invoke_fn_ref_Float32_Float32,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::types::span::Span_const_string;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKey_20ff, HashKey_7208, HashKey_864a, HashKey_Hash_Regexp_ptr_1_0, HashKey_Hash_State_ptr_1_0,
    HashKey_Hash_u16_u16_1_0, HashKey_Hash_u32_i32_1_0, HashKey_Hash_u8_i8_1_0, HashKey_Hash_u8_u8_1_0,
    HashKey_PrefilterHash_Prefilter_ptr_0_8, HashKey_StateHash_State_ptr_0_8, HashKey_d8e6, HashKey_e643, HashKey_ef0b,
};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::fuzzing_bit_gen::{
    FuzzingBitGen_InvokeMock_Lambda_154, FuzzingBitGen_InvokeMock_Lambda_call_Lambda,
};
use crate::third_party::fuzztest::src::fuzztest::init_fuzztest::{ListRegisteredTests_Lambda, RunSpecifiedFuzzTest_Lambda};
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
use crate::third_party::fuzztest::src::fuzztest::internal::googletest_adaptor::RegisterFuzzTestsAsGoogleTests_Lambda;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{
    FuzzTest, FuzzTestFuzzerImpl_ForEachInput_Lambda, FuzzTestFuzzerImpl_Input,
    FuzzTestFuzzerImpl_MinimizeCorpusIfInMinimizationMode_Lambda, FuzzTestFuzzerImpl_PopulateFromSeeds_Lambda,
    FuzzTestFuzzerImpl_ReadReproducerToMinimize_Lambda, FuzzTestFuzzerImpl_TryReadCorpusFromFiles_Lambda,
    Runtime_PrintReport_Lambda_327, Runtime_PrintReport_Lambda_345,
};
use crate::third_party::fuzztest::src::fuzztest::internal::status::SetMessage_Lambda;
use crate::third_party::fuzztest::src::fuzztest::internal::subprocess::{
    RunCommand_Lambda_351, RunCommand_Lambda_352, RunCommand_Lambda_353,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AggregatePrinter_0c9f_PrintCorpusValue_Lambda, AggregatePrinter_0f92_PrintCorpusValue_Lambda,
    AggregatePrinter_14a4_PrintCorpusValue_Lambda, AggregatePrinter_166f_PrintCorpusValue_Lambda,
    AggregatePrinter_22ca_PrintCorpusValue_Lambda, AggregatePrinter_2943_PrintCorpusValue_Lambda,
    AggregatePrinter_2f23_PrintCorpusValue_Lambda, AggregatePrinter_2f53_PrintCorpusValue_Lambda,
    AggregatePrinter_3236_PrintCorpusValue_Lambda, AggregatePrinter_3a62_PrintCorpusValue_Lambda,
    AggregatePrinter_4064_PrintCorpusValue_Lambda, AggregatePrinter_4080_PrintCorpusValue_Lambda,
    AggregatePrinter_41fb_PrintCorpusValue_Lambda, AggregatePrinter_4957_PrintCorpusValue_Lambda,
    AggregatePrinter_4fe4_PrintCorpusValue_Lambda, AggregatePrinter_59c2_PrintCorpusValue_Lambda,
    AggregatePrinter_5e45_PrintCorpusValue_Lambda, AggregatePrinter_6002_PrintCorpusValue_Lambda,
    AggregatePrinter_69c2_PrintCorpusValue_Lambda, AggregatePrinter_70d8_PrintCorpusValue_Lambda,
    AggregatePrinter_8164_PrintCorpusValue_Lambda, AggregatePrinter_9136_PrintCorpusValue_Lambda,
    AggregatePrinter_9d32_PrintCorpusValue_Lambda, AggregatePrinter_9e05_PrintCorpusValue_Lambda,
    AggregatePrinter_a05a_PrintCorpusValue_Lambda, AggregatePrinter_bb20_PrintCorpusValue_Lambda,
    AggregatePrinter_bcc3_PrintCorpusValue_Lambda, AggregatePrinter_d1b5_PrintCorpusValue_Lambda,
    AggregatePrinter_d3af_PrintCorpusValue_Lambda, AggregatePrinter_da80_PrintCorpusValue_Lambda,
    AggregatePrinter_f465_PrintCorpusValue_Lambda, AggregatePrinter_fd57_PrintCorpusValue_Lambda,
};

pub unsafe fn InvokeObject_Lambda_ref_void_8712_plain(
    p0: usize,
    p1: usize,
    p2: Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
) {
    InvokeObject_Lambda_ref_void_8712(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

//
// InvokeObject and InvokeFunction provide static "Invoke" functions that can be
// used as Invokers for objects or functions respectively.
//
// static_cast<R> handles the case the return type is void.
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
    p1: string_view,
    p2: usize,
    p3: *mut FuzzTestFuzzerImpl_Input,
) {
    InvokeObject_Lambda_ref_void_de0b(rt::same_bytes(p0), p1, rt::same_bytes(p2), p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_de0b(
    ptr: VoidPtr,
    args: string_view,
    args_3: optional_i32,
    args_4: *mut FuzzTestFuzzerImpl_Input,
) {
    invoke_Lambda_ref_2dc0(ptr.obj as *mut FuzzTestFuzzerImpl_TryReadCorpusFromFiles_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_1256_plain(
    p0: usize,
    p1: string_view,
    p2: usize,
    p3: *mut FuzzTestFuzzerImpl_Input,
) {
    InvokeObject_Lambda_ref_void_1256(rt::same_bytes(p0), p1, rt::same_bytes(p2), p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_1256(
    ptr: VoidPtr,
    args: string_view,
    args_3: optional_i32,
    args_4: *mut FuzzTestFuzzerImpl_Input,
) {
    invoke_Lambda_ref_e88f(ptr.obj as *mut FuzzTestFuzzerImpl_PopulateFromSeeds_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_62f3_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_62f3(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_62f3(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_ed20(ptr.obj as *mut Runtime_PrintReport_Lambda_327, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_9f0f_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_9f0f(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_9f0f(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_3a5f(ptr.obj as *mut Runtime_PrintReport_Lambda_345, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_a610_plain(
    p0: usize,
    p1: string_view,
    p2: usize,
    p3: *mut FuzzTestFuzzerImpl_Input,
) {
    InvokeObject_Lambda_ref_void_a610(rt::same_bytes(p0), p1, rt::same_bytes(p2), p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_a610(
    ptr: VoidPtr,
    args: string_view,
    args_3: optional_i32,
    args_4: *mut FuzzTestFuzzerImpl_Input,
) {
    invoke_Lambda_ref_f82b(ptr.obj as *mut FuzzTestFuzzerImpl_ReadReproducerToMinimize_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_8908_plain(
    p0: *mut Status,
    p1: usize,
    p2: string_view,
    p3: usize,
    p4: *mut string,
) {
    InvokeObject_Lambda_ref_8908(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3), p4)
}

pub unsafe fn InvokeObject_Lambda_ref_8908(
    ret: *mut Status,
    ptr: VoidPtr,
    args: string_view,
    args_3: optional_i32,
    args_4: *mut string,
) {
    invoke_Lambda_ref_9b20(ret, ptr.obj as *mut FuzzTestFuzzerImpl_ForEachInput_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_1d96_plain(
    p0: usize,
    p1: string_view,
    p2: usize,
    p3: *mut FuzzTestFuzzerImpl_Input,
) {
    InvokeObject_Lambda_ref_void_1d96(rt::same_bytes(p0), p1, rt::same_bytes(p2), p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_1d96(
    ptr: VoidPtr,
    args: string_view,
    args_3: optional_i32,
    args_4: *mut FuzzTestFuzzerImpl_Input,
) {
    invoke_Lambda_ref_b8e6(
        ptr.obj as *mut FuzzTestFuzzerImpl_MinimizeCorpusIfInMinimizationMode_Lambda,
        args,
        args_3,
        args_4,
    );
}

pub unsafe fn InvokeObject_Lambda_ref_void_9f6c_plain(p0: usize, p1: string_view, p2: *const Cord) {
    InvokeObject_Lambda_ref_void_9f6c(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn InvokeObject_Lambda_ref_void_9f6c(ptr: VoidPtr, args: string_view, args_3: *const Cord) {
    invoke_Lambda_ref_string_view_Cord_ref(ptr.obj as *mut SetMessage_Lambda, args, args_3);
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_string_view_plain_VoidPtr_string_view_73_e25f5(
    p0: usize,
    p1: string_view,
) {
    functional_internal_InvokeObject_Lambda_ref_void_string_view_VoidPtr_string_view_73_e047c(rt::same_bytes(p0), p1)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_string_view_VoidPtr_string_view_73_e047c(
    ptr: VoidPtr,
    args: string_view,
) {
    __Cr_invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_28_14825(ptr.obj as *mut RunCommand_Lambda_351, args);
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_string_view_plain_VoidPtr_string_view_73_3d231(
    p0: usize,
    p1: string_view,
) {
    functional_internal_InvokeObject_Lambda_ref_void_string_view_VoidPtr_string_view_73_0cd58(rt::same_bytes(p0), p1)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_string_view_VoidPtr_string_view_73_0cd58(
    ptr: VoidPtr,
    args: string_view,
) {
    __Cr_invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_28_e5d59(ptr.obj as *mut RunCommand_Lambda_352, args);
}

pub unsafe fn InvokeObject_Lambda_ref_bool_plain(p0: usize) -> bool { InvokeObject_Lambda_ref_bool(rt::same_bytes(p0)) }

pub unsafe fn InvokeObject_Lambda_ref_bool(ptr: VoidPtr) -> bool {
    invoke_Lambda_ref(ptr.obj as *mut RunCommand_Lambda_353)
}

pub unsafe fn InvokeObject_Lambda_ref_void_f63a_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_f63a(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_1d12_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_1d12(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_610f_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_610f(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_ae62_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_ae62(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_1583_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_1583(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_02d8_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_02d8(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_747d_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_747d(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_fe10_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_fe10(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_585d_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_585d(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_ae6c_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_ae6c(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_2648_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_2648(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_dfaa_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_dfaa(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_84d5_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_84d5(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_b9c0_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_b9c0(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_3699_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_3699(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_117f_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_117f(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_7060_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_7060(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_c602_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_c602(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_f793_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_f793(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_a083_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_a083(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_c9c7_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_c9c7(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_620e_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_620e(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_a96d_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_a96d(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_0500_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_0500(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_6cb4_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_6cb4(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_2d56_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_2d56(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_11f6_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_11f6(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_df94_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_df94(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_e0a8_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_e0a8(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_003a_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_003a(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_b83d_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_b83d(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_fa6a_plain(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    InvokeObject_Lambda_ref_void_fa6a(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn InvokeObject_Lambda_ref_void_747d(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_089e(ptr.obj as *mut AggregatePrinter_70d8_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_c602(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_3b12(ptr.obj as *mut AggregatePrinter_3236_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_e0a8(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_a4b8(ptr.obj as *mut AggregatePrinter_2f23_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_b9c0(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_50c6(ptr.obj as *mut AggregatePrinter_41fb_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_585d(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_8bbc(ptr.obj as *mut AggregatePrinter_9e05_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_11f6(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_cfea(ptr.obj as *mut AggregatePrinter_d1b5_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_a96d(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_4873(ptr.obj as *mut AggregatePrinter_2f53_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_fa6a(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_ed99(ptr.obj as *mut AggregatePrinter_4fe4_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_ae6c(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_23bc(ptr.obj as *mut AggregatePrinter_3a62_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_a083(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_205b(ptr.obj as *mut AggregatePrinter_4064_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_1583(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_3ba1(ptr.obj as *mut AggregatePrinter_22ca_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_f793(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_90bb(ptr.obj as *mut AggregatePrinter_2943_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_117f(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_25e2(ptr.obj as *mut AggregatePrinter_59c2_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_003a(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_97f7(ptr.obj as *mut AggregatePrinter_9136_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_3699(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_a398(ptr.obj as *mut AggregatePrinter_0c9f_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_02d8(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_cd12(ptr.obj as *mut AggregatePrinter_8164_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_7060(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_cf14(ptr.obj as *mut AggregatePrinter_a05a_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_dfaa(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_0ea5(ptr.obj as *mut AggregatePrinter_5e45_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_f63a(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_a7c6(ptr.obj as *mut AggregatePrinter_4957_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_df94(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_53f6(ptr.obj as *mut AggregatePrinter_d3af_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_84d5(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_dfa9(ptr.obj as *mut AggregatePrinter_bcc3_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_0500(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_a0a2(ptr.obj as *mut AggregatePrinter_bb20_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_c9c7(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_2e81(ptr.obj as *mut AggregatePrinter_6002_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_6cb4(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_3367(ptr.obj as *mut AggregatePrinter_da80_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_2d56(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_00e9(ptr.obj as *mut AggregatePrinter_4080_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_610f(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_982c(ptr.obj as *mut AggregatePrinter_9d32_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_fe10(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_a920(ptr.obj as *mut AggregatePrinter_14a4_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_2648(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_ed2f(ptr.obj as *mut AggregatePrinter_f465_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_1d12(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_eae0(ptr.obj as *mut AggregatePrinter_fd57_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_ae62(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_dcf5(ptr.obj as *mut AggregatePrinter_166f_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_620e(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_ef7e(ptr.obj as *mut AggregatePrinter_0f92_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_Lambda_ref_void_b83d(ptr: VoidPtr, args: FormatRawSink, args_3: usize, args_4: string_view) {
    invoke_Lambda_ref_61d0(ptr.obj as *mut AggregatePrinter_69c2_PrintCorpusValue_Lambda, args, args_3, args_4);
}

pub unsafe fn InvokeObject_295a_plain(p0: usize, p1: usize) -> usize { InvokeObject_295a(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_295a(ptr: VoidPtr, args: usize) -> usize {
    invoke_eebd(ptr.obj as *mut HashKey_Hash_State_ptr_1_0, args)
}

pub unsafe fn InvokeObject_2ddf_plain(p0: usize, p1: usize) -> usize { InvokeObject_2ddf(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_2ddf(ptr: VoidPtr, args: usize) -> usize {
    invoke_fca1(ptr.obj as *mut HashKey_Hash_Regexp_ptr_1_0, args)
}

pub unsafe fn InvokeObject_6ca5_plain(p0: usize, p1: usize) -> usize { InvokeObject_6ca5(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_6ca5(ptr: VoidPtr, args: usize) -> usize { invoke_2c3b(ptr.obj as *mut HashKey_e643, args) }

pub unsafe fn InvokeObject_ada5_plain(p0: usize, p1: usize) -> usize { InvokeObject_ada5(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_ada5(ptr: VoidPtr, args: usize) -> usize { invoke_7249(ptr.obj as *mut HashKey_864a, args) }

pub unsafe fn InvokeObject_9fb6_plain(p0: usize, p1: usize) -> usize { InvokeObject_9fb6(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_9fb6(ptr: VoidPtr, args: usize) -> usize { invoke_20d4(ptr.obj as *mut HashKey_20ff, args) }

pub unsafe fn InvokeObject_988f_plain(p0: usize, p1: usize) -> usize { InvokeObject_988f(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_988f(ptr: VoidPtr, args: usize) -> usize { invoke_f18f(ptr.obj as *mut HashKey_d8e6, args) }

pub unsafe fn InvokeObject_45d4_plain(p0: usize, p1: usize) -> usize { InvokeObject_45d4(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_45d4(ptr: VoidPtr, args: usize) -> usize { invoke_24e3(ptr.obj as *mut HashKey_7208, args) }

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

pub unsafe fn InvokeObject_b572_plain(p0: usize, p1: string_view, p2: Span_const_string) {
    InvokeObject_b572(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn InvokeObject_b572(ptr: VoidPtr, args: string_view, args_3: Span_const_string) {
    invoke_5cd5(ptr.obj as *const absl_AnyInvocable_fn_1c00c, args, args_3);
}

pub unsafe fn InvokeObject_5ec2_plain(p0: usize, p1: string_view, p2: usize, p3: *mut FuzzTestFuzzerImpl_Input) {
    InvokeObject_5ec2(rt::same_bytes(p0), p1, rt::same_bytes(p2), p3)
}

pub unsafe fn InvokeObject_5ec2(
    ptr: VoidPtr,
    args: string_view,
    args_3: optional_i32,
    args_4: *mut FuzzTestFuzzerImpl_Input,
) {
    invoke_aeb5(ptr.obj as *mut __bind_front_t_member_FuzzTestFuzzerImpl_ptr, args, args_3, args_4);
}

pub unsafe fn InvokeFunction_fn_Float32_Float32_Float32(mut ptr: VoidPtr, args: Float32, args_3: Float32) -> Float32 {
    let f: Option<unsafe fn(u32, u32) -> Float32> =
        rt::bit_cast(rt::plain_callback::<_, Option<unsafe fn()>>(*ptr.fun()));
    invoke_fn_ref_Float32_Float32(f, args, args_3)
}

pub unsafe fn InvokeFunction_fn_Float32_Float32_Float32_plain(p0: usize, p1: u32, p2: u32) -> Float32 {
    InvokeFunction_fn_Float32_Float32_Float32(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

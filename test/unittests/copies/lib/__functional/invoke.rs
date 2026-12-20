// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/invoke.h

use crate::lib::__functional::bind_front::__bind_front_t;
use crate::lib::__memory::unique_ptr::unique_ptr_FuzzTestFuzzer;
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_tuple_array_i32_4_1, optional_tuple_u32,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::invoke::{__Cr___invoke_fn_ref_T_T_88_d2513, __invoke_member_ref};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::AnyInvocable;
use crate::lib::third_party::abseil_cpp::absl::functional::internal::any_invocable::{CoreImpl_0_void_ce91, Impl};
use crate::lib::third_party::abseil_cpp::absl::strings::cord::Cord;
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::FormatRawSink;
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;
use crate::lib::tuple::tuple_array_i32_4;
use crate::src::common::simd128::Simd128;
use crate::src::utils::boxed_float::Float32;
use crate::test_::unittests::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_Lambda_ref_88_6ec70, __Cr___invoke_Lambda_Lambda_ref_88_a0979,
    __Cr___invoke_Lambda_Lambda_ref_88_c781c, __Cr___invoke_Lambda_Lambda_ref_88_dcb74,
    __Cr___invoke_Lambda_Lambda_ref_88_fd5b6, __Cr___invoke_Lambda_Prog_ptr_Lambda_ref_Prog_ptr_ref_88_40751,
    __Cr___invoke_Lambda_Prog_ptr_Lambda_ref_Prog_ptr_ref_88_84ffe,
    __Cr___invoke_Lambda_Prog_ptr_Lambda_ref_Prog_ptr_ref_88_e7125,
    __Cr___invoke_Lambda_const_RE2_ptr_Lambda_ref_RE2_ptr_ref_88_5a642,
    __Cr___invoke_Lambda_const_RE2_ptr_Lambda_ref_RE2_ptr_ref_88_8a934,
    __Cr___invoke_Lambda_const_RE2_ptr_Lambda_ref_RE2_ptr_ref_88_911f8,
    __Cr___invoke_Lambda_ref_Float32_ref_Lambda_ref_Float32_ref_88_f3b4c,
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_16f8f,
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_2f4ed,
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_4269f,
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_486a7,
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_4d706,
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_57099,
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_76089,
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_7cc67,
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_94a31,
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_9c727,
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_9dd82,
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_9ef98,
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_a0424,
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_a72d2,
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_ba2ea,
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_ba632,
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_cf5ca,
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_d49b5,
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_d522d,
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_d5975,
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_dcbde,
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_ea8c8,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_c85ff, __Cr___invoke_Lambda_ref_Simd128_ref_Lambda_ref_Simd128_ref_88_8cb74,
    __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_1c8da,
    __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_4d863, __invoke_11b5, __invoke_358e,
    __invoke_35d6, __invoke_3730, __invoke_7e8c, __invoke_80b9, __invoke_88ea, __invoke_9ff7,
    __invoke_HashKey_Hash_u8_i8_1_0_ref_usize, __invoke_HashKey_Hash_u8_u8_1_0_ref_usize, __invoke_Lambda_ref_0b7f,
    __invoke_Lambda_ref_29ce, __invoke_Lambda_ref_415c, __invoke_Lambda_ref_4362, __invoke_Lambda_ref_4b8b,
    __invoke_Lambda_ref_58eb, __invoke_Lambda_ref_5f12, __invoke_Lambda_ref_63c8, __invoke_Lambda_ref_7d26,
    __invoke_Lambda_ref_FastTypeIdType_fn, __invoke_Lambda_ref_ac3f, __invoke_Lambda_ref_f804,
    __invoke_Lambda_ref_string_view_Cord_ref, __invoke_Lambda_ref_void_ptr_usize, __invoke_b4ee, __invoke_fda5,
    __invoke_member_ref_1ba4,
};
use crate::test_::unittests::copies::lib::tuple::__tuple_impl_4bba;
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::ArbitraryFloat32_Lambda_279;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::ArbitrarySimd_Lambda_653;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKey_864a, HashKey_Hash_u16_u16_1_0, HashKey_Hash_u32_i32_1_0, HashKey_Hash_u8_i8_1_0, HashKey_Hash_u8_u8_1_0,
    HashKey_PrefilterHash_Prefilter_ptr_0_8, HashKey_StateHash_State_ptr_0_8, HashKey_d8e6, HashKey_e643, HashKey_ef0b,
};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::fuzzing_bit_gen::{
    FuzzingBitGen_InvokeMock_Lambda_154, FuzzingBitGen_InvokeMock_Lambda_call_Lambda,
};
use crate::third_party::fuzztest::src::fuzztest::init_fuzztest::{ListRegisteredTests_Lambda, RunSpecifiedFuzzTest_Lambda};
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
use crate::third_party::fuzztest::src::fuzztest::internal::googletest_adaptor::RegisterFuzzTestsAsGoogleTests_Lambda;
use crate::third_party::fuzztest::src::fuzztest::internal::registry::{
    RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda,
};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{
    FuzzTest, FuzzTestFuzzerImpl, FuzzTestFuzzerImpl_ForEachInput_Lambda, FuzzTestFuzzerImpl_Input,
    FuzzTestFuzzerImpl_MinimizeCorpusIfInMinimizationMode_Lambda, FuzzTestFuzzerImpl_PopulateFromSeeds_Lambda,
    FuzzTestFuzzerImpl_ReadReproducerToMinimize_Lambda, FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_1245,
    FuzzTestFuzzerImpl_RunInUnitTestMode_Lambda_1076, FuzzTestFuzzerImpl_RunOneInput_Lambda,
    FuzzTestFuzzerImpl_TryReadCorpusFromFiles_Lambda, Runtime_PrintReport_Lambda_327, Runtime_PrintReport_Lambda_345,
    Runtime_Watchdog, Runtime_ctor_Lambda_244,
};
use crate::third_party::fuzztest::src::fuzztest::internal::status::SetMessage_Lambda;
use crate::third_party::fuzztest::src::fuzztest::internal::subprocess::{
    RunCommand_Lambda_351, RunCommand_Lambda_352, RunCommand_Lambda_353,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AggregatePrinter_4064_PrintCorpusValue_Lambda, AggregatePrinter_9d32_PrintCorpusValue_Lambda,
    AggregatePrinter_fd57_PrintCorpusValue_Lambda,
};
use crate::third_party::re2::src::re2::dfa::{Prog_GetDFA_Lambda_1810, Prog_GetDFA_Lambda_1815, Prog_GetDFA_Lambda_1820};
use crate::third_party::re2::src::re2::prog::Prog;
use crate::third_party::re2::src::re2::re2::{
    RE2, RE2_CapturingGroupNames_Lambda, RE2_Init_Lambda, RE2_NamedCapturingGroups_Lambda, RE2_ReverseProg_Lambda,
};
use crate::third_party::re2::src::re2::regexp::Regexp_Incref_Lambda;

#[inline]
pub unsafe fn invoke_Lambda_ref_FastTypeIdType_fn(
    __f: *mut FuzzingBitGen_InvokeMock_Lambda_call_Lambda,
    __args: FastTypeIdType,
    __args_3: Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
) {
    __invoke_Lambda_ref_FastTypeIdType_fn(__f, __args, __args_3);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_void_ptr_usize(
    __f: *mut FuzzingBitGen_InvokeMock_Lambda_154,
    __args: *mut rt::c_void,
    __args_3: usize,
) {
    __invoke_Lambda_ref_void_ptr_usize(__f, __args, __args_3);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_1509f(
    __f: *mut ListRegisteredTests_Lambda,
    __args: *mut FuzzTest,
) {
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_d522d(__f, __args);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_90887(
    __f: *mut RunSpecifiedFuzzTest_Lambda,
    __args: *mut FuzzTest,
) {
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_d49b5(__f, __args);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_12dee(
    __f: *mut RegisterFuzzTestsAsGoogleTests_Lambda,
    __args: *mut FuzzTest,
) {
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_9dd82(__f, __args);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_2dc0(
    __f: *mut FuzzTestFuzzerImpl_TryReadCorpusFromFiles_Lambda,
    __args: basic_string_view<i8, char_traits_i8>,
    __args_3: __Cr_optional_15d95<i32>,
    __args_4: *mut FuzzTestFuzzerImpl_Input,
) {
    __invoke_Lambda_ref_4b8b(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_e88f(
    __f: *mut FuzzTestFuzzerImpl_PopulateFromSeeds_Lambda,
    __args: basic_string_view<i8, char_traits_i8>,
    __args_3: __Cr_optional_15d95<i32>,
    __args_4: *mut FuzzTestFuzzerImpl_Input,
) {
    __invoke_Lambda_ref_5f12(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_Lambda_ref_28_a6385(__f: *mut FuzzTestFuzzerImpl_RunInUnitTestMode_Lambda_1076) {
    __Cr___invoke_Lambda_Lambda_ref_88_c781c(__f);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_Lambda_ref_28_cc36d(__f: *mut FuzzTestFuzzerImpl_RunOneInput_Lambda) {
    __Cr___invoke_Lambda_Lambda_ref_88_dcb74(__f);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_Lambda_ref_28_70d15(__f: *mut FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_1245) {
    __Cr___invoke_Lambda_Lambda_ref_88_a0979(__f);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_ed20(
    __f: *mut Runtime_PrintReport_Lambda_327,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: basic_string_view<i8, char_traits_i8>,
) {
    __invoke_Lambda_ref_4362(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_3a5f(
    __f: *mut Runtime_PrintReport_Lambda_345,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: basic_string_view<i8, char_traits_i8>,
) {
    __invoke_Lambda_ref_58eb(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_f82b(
    __f: *mut FuzzTestFuzzerImpl_ReadReproducerToMinimize_Lambda,
    __args: basic_string_view<i8, char_traits_i8>,
    __args_3: __Cr_optional_15d95<i32>,
    __args_4: *mut FuzzTestFuzzerImpl_Input,
) {
    __invoke_Lambda_ref_f804(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_9b20(
    ret: *mut Status,
    __f: *mut FuzzTestFuzzerImpl_ForEachInput_Lambda,
    __args: basic_string_view<i8, char_traits_i8>,
    __args_3: __Cr_optional_15d95<i32>,
    __args_4: *mut basic_string<i8>,
) {
    __invoke_Lambda_ref_7d26(ret, __f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_b8e6(
    __f: *mut FuzzTestFuzzerImpl_MinimizeCorpusIfInMinimizationMode_Lambda,
    __args: basic_string_view<i8, char_traits_i8>,
    __args_3: __Cr_optional_15d95<i32>,
    __args_4: *mut FuzzTestFuzzerImpl_Input,
) {
    __invoke_Lambda_ref_29ce(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_string_view_Cord_ref(
    __f: *mut SetMessage_Lambda,
    __args: basic_string_view<i8, char_traits_i8>,
    __args_3: *const Cord,
) {
    __invoke_Lambda_ref_string_view_Cord_ref(__f, __args, __args_3);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_28_14825(
    __f: *mut RunCommand_Lambda_351,
    __args: basic_string_view<i8, char_traits_i8>,
) {
    __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_1c8da(__f, __args);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_28_e5d59(
    __f: *mut RunCommand_Lambda_352,
    __args: basic_string_view<i8, char_traits_i8>,
) {
    __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_4d863(__f, __args);
}

#[inline]
pub unsafe fn invoke_Lambda_ref(__f: *mut RunCommand_Lambda_353) -> bool {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_c85ff(__f)
}

#[inline]
pub unsafe fn invoke_Lambda_ref_982c(
    __f: *mut AggregatePrinter_9d32_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: basic_string_view<i8, char_traits_i8>,
) {
    __invoke_Lambda_ref_415c(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_205b(
    __f: *mut AggregatePrinter_4064_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: basic_string_view<i8, char_traits_i8>,
) {
    __invoke_Lambda_ref_63c8(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_eae0(
    __f: *mut AggregatePrinter_fd57_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: basic_string_view<i8, char_traits_i8>,
) {
    __invoke_Lambda_ref_0b7f(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_Prog_ptr_Lambda_ref_Prog_ptr_ref_28_91e0e(
    __f: *mut Prog_GetDFA_Lambda_1810,
    __args: *mut Prog,
) {
    __Cr___invoke_Lambda_Prog_ptr_Lambda_ref_Prog_ptr_ref_88_84ffe(__f, __args);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_Prog_ptr_Lambda_ref_Prog_ptr_ref_28_6c1c4(
    __f: *mut Prog_GetDFA_Lambda_1815,
    __args: *mut Prog,
) {
    __Cr___invoke_Lambda_Prog_ptr_Lambda_ref_Prog_ptr_ref_88_40751(__f, __args);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_Prog_ptr_Lambda_ref_Prog_ptr_ref_28_ae26f(
    __f: *mut Prog_GetDFA_Lambda_1820,
    __args: *mut Prog,
) {
    __Cr___invoke_Lambda_Prog_ptr_Lambda_ref_Prog_ptr_ref_88_e7125(__f, __args);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_Lambda_ref_28_a095b(__f: *mut RE2_Init_Lambda) {
    __Cr___invoke_Lambda_Lambda_ref_88_fd5b6(__f);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_const_RE2_ptr_Lambda_ref_RE2_ptr_ref_28_b9068(
    __f: *mut RE2_ReverseProg_Lambda,
    __args: *const RE2,
) {
    __Cr___invoke_Lambda_const_RE2_ptr_Lambda_ref_RE2_ptr_ref_88_8a934(__f, __args);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_const_RE2_ptr_Lambda_ref_RE2_ptr_ref_28_abdf8(
    __f: *mut RE2_NamedCapturingGroups_Lambda,
    __args: *const RE2,
) {
    __Cr___invoke_Lambda_const_RE2_ptr_Lambda_ref_RE2_ptr_ref_88_5a642(__f, __args);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_const_RE2_ptr_Lambda_ref_RE2_ptr_ref_28_cfb82(
    __f: *mut RE2_CapturingGroupNames_Lambda,
    __args: *const RE2,
) {
    __Cr___invoke_Lambda_const_RE2_ptr_Lambda_ref_RE2_ptr_ref_88_911f8(__f, __args);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_Lambda_ref_28_a7881(__f: *mut Regexp_Incref_Lambda) {
    __Cr___invoke_Lambda_Lambda_ref_88_6ec70(__f);
}

#[inline]
pub unsafe fn invoke_2c3b(__f: *mut HashKey_e643, __args: usize) -> usize { __invoke_35d6(__f, __args) }

#[inline]
pub unsafe fn invoke_7249(__f: *mut HashKey_864a, __args: usize) -> usize { __invoke_9ff7(__f, __args) }

#[inline]
pub unsafe fn invoke_f18f(__f: *mut HashKey_d8e6, __args: usize) -> usize { __invoke_fda5(__f, __args) }

#[inline]
pub unsafe fn invoke_HashKey_Hash_u8_i8_1_0_ref_usize(__f: *mut HashKey_Hash_u8_i8_1_0, __args: usize) -> usize {
    __invoke_HashKey_Hash_u8_i8_1_0_ref_usize(__f, __args)
}

#[inline]
pub unsafe fn invoke_HashKey_Hash_u8_u8_1_0_ref_usize(__f: *mut HashKey_Hash_u8_u8_1_0, __args: usize) -> usize {
    __invoke_HashKey_Hash_u8_u8_1_0_ref_usize(__f, __args)
}

#[inline]
pub unsafe fn invoke_c49f(__f: *mut HashKey_Hash_u32_i32_1_0, __args: usize) -> usize { __invoke_80b9(__f, __args) }

#[inline]
pub unsafe fn invoke_bd9d(__f: *mut HashKey_Hash_u16_u16_1_0, __args: usize) -> usize { __invoke_88ea(__f, __args) }

#[inline]
pub unsafe fn invoke_4c29(__f: *mut HashKey_ef0b, __args: usize) -> usize { __invoke_7e8c(__f, __args) }

#[inline]
pub unsafe fn invoke_f83b(__f: *mut HashKey_StateHash_State_ptr_0_8, __args: usize) -> usize {
    __invoke_b4ee(__f, __args)
}

#[inline]
pub unsafe fn invoke_687c(__f: *mut HashKey_PrefilterHash_Prefilter_ptr_0_8, __args: usize) -> usize {
    __invoke_11b5(__f, __args)
}

#[inline]
pub unsafe fn invoke_Lambda_ref_Float32_ref(
    __f: *const ArbitraryFloat32_Lambda_279,
    __args: Float32,
) -> optional_tuple_u32 {
    __Cr___invoke_Lambda_ref_Float32_ref_Lambda_ref_Float32_ref_88_f3b4c(__f, __args)
}

#[inline]
pub unsafe fn invoke_Lambda_ref_Simd128_ref(
    __f: *const ArbitrarySimd_Lambda_653,
    __args: Simd128,
) -> __Cr_optional_695cf<tuple_array_i32_4, __optional_move_base_tuple_array_i32_4_1> {
    __Cr___invoke_Lambda_ref_Simd128_ref_Lambda_ref_Simd128_ref_88_8cb74(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_d372b(
    __f: *const RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda,
    __args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_ea8c8(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_12a5c(
    __f: *const RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda,
    __args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_2f4ed(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_0fad0(
    __f: *const RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda,
    __args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_486a7(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_093ae(
    __f: *const RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda,
    __args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_76089(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_d89d1(
    __f: *const RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda,
    __args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_ba632(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_71cc4(
    __f: *const RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda,
    __args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_4d706(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_70a3b(
    __f: *const RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda,
    __args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_ba2ea(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_867d4(
    __f: *const RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda,
    __args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_57099(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_2ad78(
    __f: *const RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda,
    __args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_9ef98(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_2c035(
    __f: *const RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda,
    __args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_4269f(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_fd441(
    __f: *const RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda,
    __args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_a0424(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_9482a(
    __f: *const RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda,
    __args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_dcbde(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_dfb4d(
    __f: *const RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda,
    __args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_16f8f(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_7ec8d(
    __f: *const RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda,
    __args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_a72d2(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_7ec62(
    __f: *const RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda,
    __args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_94a31(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_72c5c(
    __f: *const RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda,
    __args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_9c727(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_5cad3(
    __f: *const RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda,
    __args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_7cc67(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_bb3e1(
    __f: *const RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda,
    __args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_d5975(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_a0d0c(
    __f: *const RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda,
    __args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr___invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_88_cf5ca(__f, __args)
}

#[inline]
pub unsafe fn invoke_Lambda_ref_6f9b(
    __f: *const Runtime_ctor_Lambda_244,
    __args: basic_string_view<i8, char_traits_i8>,
    __args_3: Span<basic_string<i8>>,
) {
    __invoke_Lambda_ref_ac3f(__f, __args, __args_3);
}

#[inline]
pub unsafe fn invoke_5cd5(
    __f: *const AnyInvocable<Impl<CoreImpl_0_void_ce91>>,
    __args: basic_string_view<i8, char_traits_i8>,
    __args_3: Span<basic_string<i8>>,
) {
    __invoke_358e(__f, __args, __args_3);
}

#[inline]
pub unsafe fn invoke_aeb5(
    __f: *mut __bind_front_t<*mut FuzzTestFuzzerImpl, __tuple_impl_4bba>,
    __args: basic_string_view<i8, char_traits_i8>,
    __args_3: __Cr_optional_15d95<i32>,
    __args_4: *mut FuzzTestFuzzerImpl_Input,
) {
    __invoke_3730(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_fn_ref_Float32_Float32(
    __f: Option<unsafe fn(u32, u32) -> Float32>,
    __args: Float32,
    __args_3: Float32,
) -> Float32 {
    __Cr___invoke_fn_ref_T_T_88_d2513::<u32, u32, Float32, Float32, Float32>(__f, __args, __args_3)
}

#[inline]
pub unsafe fn invoke_member_ref_3e2b(
    __f: *mut rt::MemberFn,
    __args: *mut FuzzTestFuzzerImpl,
    __args_3: basic_string_view<i8, char_traits_i8>,
    __args_4: __Cr_optional_15d95<i32>,
    __args_5: *mut FuzzTestFuzzerImpl_Input,
) {
    __invoke_member_ref_1ba4(__f, __args, __args_3, __args_4, __args_5);
}

#[inline]
pub unsafe fn invoke_member_Watchdog_ptr(__f: *mut rt::MemberFn, __args: *mut Runtime_Watchdog) {
    __invoke_member_ref::<Runtime_Watchdog>(__f, __args);
}

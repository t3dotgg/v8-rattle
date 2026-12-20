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

use crate::lib::__optional::optional::optional_i32;
use crate::lib::__vector::vector::vector_string;
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::absl_AnyInvocable_fn_1c00c;
use crate::lib::third_party::abseil_cpp::absl::strings::cord::Cord;
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::FormatRawSink;
use crate::src::common::simd128::Simd128;
use crate::src::copies::lib::__functional::function::__Cr_function_fn_53e4b;
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_u16_afb8d, vector_ValueType, vector_f64, vector_i32, vector_i8, vector_u32, vector_u8,
    vector_vector_u16, vector_vector_u8,
};
use crate::src::utils::boxed_float::Float32;
use crate::test_::shared::copies::lib::__vector::vector::vector_vector_i32;
use crate::test_::unittests::copies::lib::__functional::bind_front::__bind_front_t_member_FuzzTestFuzzerImpl_ptr;
use crate::test_::unittests::copies::lib::__functional::function::{
    __Cr_function_fn_00d74, __Cr_function_fn_0385b, __Cr_function_fn_09e12, __Cr_function_fn_0a013,
    __Cr_function_fn_0a5cf, __Cr_function_fn_10e52, __Cr_function_fn_11944, __Cr_function_fn_12625,
    __Cr_function_fn_12df4, __Cr_function_fn_13257, __Cr_function_fn_16e05, __Cr_function_fn_1b8f0,
    __Cr_function_fn_1c807, __Cr_function_fn_21693, __Cr_function_fn_2293d, __Cr_function_fn_25896,
    __Cr_function_fn_2a9a1, __Cr_function_fn_2ba34, __Cr_function_fn_2ba40, __Cr_function_fn_2c7c2,
    __Cr_function_fn_2d327, __Cr_function_fn_2db7b, __Cr_function_fn_2de8a, __Cr_function_fn_3ce79,
    __Cr_function_fn_3fa76, __Cr_function_fn_40b86, __Cr_function_fn_4377f, __Cr_function_fn_43c87,
    __Cr_function_fn_44151, __Cr_function_fn_44904, __Cr_function_fn_44f5e, __Cr_function_fn_46dd3,
    __Cr_function_fn_4a4ba, __Cr_function_fn_508a8, __Cr_function_fn_55861, __Cr_function_fn_55eb2,
    __Cr_function_fn_594d3, __Cr_function_fn_5cd72, __Cr_function_fn_5fa36, __Cr_function_fn_5fb80,
    __Cr_function_fn_61ee7, __Cr_function_fn_62f9f, __Cr_function_fn_6353b, __Cr_function_fn_6452c,
    __Cr_function_fn_661e8, __Cr_function_fn_6741f, __Cr_function_fn_71819, __Cr_function_fn_77b17,
    __Cr_function_fn_7a058, __Cr_function_fn_7f480, __Cr_function_fn_7fd3a, __Cr_function_fn_8029a,
    __Cr_function_fn_82b02, __Cr_function_fn_87629, __Cr_function_fn_8853e, __Cr_function_fn_89eef,
    __Cr_function_fn_8ea33, __Cr_function_fn_924e7, __Cr_function_fn_92e3d, __Cr_function_fn_9b4b5,
    __Cr_function_fn_a9089, __Cr_function_fn_aac2a, __Cr_function_fn_af6cc, __Cr_function_fn_b0ec5,
    __Cr_function_fn_b7fcd, __Cr_function_fn_bb03d, __Cr_function_fn_bccae, __Cr_function_fn_bdad6,
    __Cr_function_fn_bf88b, __Cr_function_fn_bfede, __Cr_function_fn_c3274, __Cr_function_fn_c4671,
    __Cr_function_fn_cae5d, __Cr_function_fn_cb320, __Cr_function_fn_cff63, __Cr_function_fn_d075e,
    __Cr_function_fn_d1115, __Cr_function_fn_d1912, __Cr_function_fn_db2be, __Cr_function_fn_dbe90,
    __Cr_function_fn_e01ca, __Cr_function_fn_e3a5e, __Cr_function_fn_e64d7, __Cr_function_fn_ec5b8,
    __Cr_function_fn_f9092, __Cr_function_fn_fe384,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::unique_ptr_FuzzTestFuzzer;
use crate::test_::unittests::copies::lib::__optional::optional::{optional_tuple_array_i32_4, optional_tuple_u32};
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
    __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_4d863,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_00314, __Cr___invoke_function_fn_ref_function_fn_ref_88_07007,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_07ac6, __Cr___invoke_function_fn_ref_function_fn_ref_88_0a496,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_12a80, __Cr___invoke_function_fn_ref_function_fn_ref_88_18b2a,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_1dc29, __Cr___invoke_function_fn_ref_function_fn_ref_88_1dd8a,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_20232, __Cr___invoke_function_fn_ref_function_fn_ref_88_20ad4,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_2184f, __Cr___invoke_function_fn_ref_function_fn_ref_88_22a3c,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_27d63, __Cr___invoke_function_fn_ref_function_fn_ref_88_2c98d,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_2d4ff, __Cr___invoke_function_fn_ref_function_fn_ref_88_303b6,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_34ec5, __Cr___invoke_function_fn_ref_function_fn_ref_88_352b7,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_362d6, __Cr___invoke_function_fn_ref_function_fn_ref_88_382b7,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_3835e, __Cr___invoke_function_fn_ref_function_fn_ref_88_3e960,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_3ebed, __Cr___invoke_function_fn_ref_function_fn_ref_88_423b0,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_48c12, __Cr___invoke_function_fn_ref_function_fn_ref_88_4b57e,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_4b993, __Cr___invoke_function_fn_ref_function_fn_ref_88_4c2e7,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_4c507, __Cr___invoke_function_fn_ref_function_fn_ref_88_4f969,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_5421b, __Cr___invoke_function_fn_ref_function_fn_ref_88_54618,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_54834, __Cr___invoke_function_fn_ref_function_fn_ref_88_5584c,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_5805c, __Cr___invoke_function_fn_ref_function_fn_ref_88_5b755,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_5bb8c, __Cr___invoke_function_fn_ref_function_fn_ref_88_62a08,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_66518, __Cr___invoke_function_fn_ref_function_fn_ref_88_690f9,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_69100, __Cr___invoke_function_fn_ref_function_fn_ref_88_6bf27,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_6d1fc, __Cr___invoke_function_fn_ref_function_fn_ref_88_6d3bf,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_7b64d, __Cr___invoke_function_fn_ref_function_fn_ref_88_7d29c,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_7f89b, __Cr___invoke_function_fn_ref_function_fn_ref_88_8215e,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_84744, __Cr___invoke_function_fn_ref_function_fn_ref_88_8c5ce,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_8d71b, __Cr___invoke_function_fn_ref_function_fn_ref_88_8ee94,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_8fccc, __Cr___invoke_function_fn_ref_function_fn_ref_88_903e6,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_925ae, __Cr___invoke_function_fn_ref_function_fn_ref_88_942ef,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_96486, __Cr___invoke_function_fn_ref_function_fn_ref_88_96db2,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_988f6, __Cr___invoke_function_fn_ref_function_fn_ref_88_9e492,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_a3fba, __Cr___invoke_function_fn_ref_function_fn_ref_88_a5239,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_a7939, __Cr___invoke_function_fn_ref_function_fn_ref_88_a80e4,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_aa425, __Cr___invoke_function_fn_ref_function_fn_ref_88_adf78,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_b4ad6, __Cr___invoke_function_fn_ref_function_fn_ref_88_b50b4,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_b5867, __Cr___invoke_function_fn_ref_function_fn_ref_88_b892d,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_b96d0, __Cr___invoke_function_fn_ref_function_fn_ref_88_be17c,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_bf8d9, __Cr___invoke_function_fn_ref_function_fn_ref_88_c3da4,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_cdb6e, __Cr___invoke_function_fn_ref_function_fn_ref_88_d10eb,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_d332b, __Cr___invoke_function_fn_ref_function_fn_ref_88_d5253,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_d66da, __Cr___invoke_function_fn_ref_function_fn_ref_88_db4d1,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_dc829, __Cr___invoke_function_fn_ref_function_fn_ref_88_e72be,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_e8ce6, __Cr___invoke_function_fn_ref_function_fn_ref_88_eaf92,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_ee733, __Cr___invoke_function_fn_ref_function_fn_ref_88_f5838,
    __Cr___invoke_function_fn_ref_function_fn_ref_88_ff2e1, __invoke_0203, __invoke_11b5, __invoke_358e, __invoke_35d6,
    __invoke_3730, __invoke_7e8c, __invoke_80b9, __invoke_88ea, __invoke_8f00, __invoke_994a, __invoke_9ff7,
    __invoke_HashKey_Hash_u8_i8_1_0_ref_usize, __invoke_HashKey_Hash_u8_u8_1_0_ref_usize, __invoke_Lambda_ref_0b7f,
    __invoke_Lambda_ref_0be2, __invoke_Lambda_ref_0c24, __invoke_Lambda_ref_1208, __invoke_Lambda_ref_15f5,
    __invoke_Lambda_ref_1e96, __invoke_Lambda_ref_1f3f, __invoke_Lambda_ref_29ce, __invoke_Lambda_ref_3a19,
    __invoke_Lambda_ref_3ff6, __invoke_Lambda_ref_415c, __invoke_Lambda_ref_41fa, __invoke_Lambda_ref_4362,
    __invoke_Lambda_ref_4b8b, __invoke_Lambda_ref_4c0c, __invoke_Lambda_ref_4cdc, __invoke_Lambda_ref_58eb,
    __invoke_Lambda_ref_5f12, __invoke_Lambda_ref_63c8, __invoke_Lambda_ref_64c3, __invoke_Lambda_ref_6b33,
    __invoke_Lambda_ref_6c29, __invoke_Lambda_ref_6d11, __invoke_Lambda_ref_6f3f, __invoke_Lambda_ref_6f81,
    __invoke_Lambda_ref_790e, __invoke_Lambda_ref_7bfd, __invoke_Lambda_ref_7d26, __invoke_Lambda_ref_8eff,
    __invoke_Lambda_ref_FastTypeIdType_fn, __invoke_Lambda_ref_a27b, __invoke_Lambda_ref_aaeb,
    __invoke_Lambda_ref_ac3f, __invoke_Lambda_ref_ae05, __invoke_Lambda_ref_d1c6, __invoke_Lambda_ref_d2fc,
    __invoke_Lambda_ref_ec30, __invoke_Lambda_ref_f274, __invoke_Lambda_ref_f48f, __invoke_Lambda_ref_f6f0,
    __invoke_Lambda_ref_f804, __invoke_Lambda_ref_string_view_Cord_ref, __invoke_Lambda_ref_void_ptr_usize,
    __invoke_b089, __invoke_b4ee, __invoke_fda5, __invoke_fn_ref_Float32_Float32, __invoke_member_Watchdog_ptr,
    __invoke_member_ref_1ba4,
};
use crate::test_::unittests::copies::lib::__vector::vector::{
    __Cr_vector_Value_e452e, vector_3be4, vector_5a2f, vector_6557, vector_71c5, vector_ArrayType,
    vector_DefaultExportKind, vector_DriverActionKind, vector_DriverActionSpec, vector_EdgeKind, vector_EdgeSpec,
    vector_FieldType, vector_Flag, vector_Flags, vector_Float32, vector_FunctionType, vector_FuzzBinopOp,
    vector_FuzzExtMulPairwiseTree, vector_GenericKind, vector_Module, vector_ModuleGraphSpec, vector_Nullability,
    vector_NumType, vector_OpKind, vector_RecursionGroup, vector_RefType, vector_SharedFlag, vector_Simd128,
    vector_SourceModuleSpec, vector_StmtSpec, vector_StructType, vector_SubType, vector_SyntheticModuleKind,
    vector_ThenExportSpec, vector_ThenSettleKind, vector_ValType, vector_WasmOpcode, vector_WrapperKind,
    vector_array_Simd128_2, vector_array_Simd128_3, vector_array_Simd128_4, vector_array_i32_4, vector_array_u8_16,
    vector_b755, vector_d8ff, vector_map_string_Value, vector_pair_string_Value, vector_set_i32,
    vector_tuple_ModuleGraphSpec, vector_tuple_WasmOpcode_Float32, vector_tuple_WasmOpcode_Float32_Float32,
    vector_tuple_i32, vector_tuple_i32_i32_vector_u8, vector_tuple_i32_i32_vector_u8_bool,
    vector_tuple_set_i32_set_i32, vector_tuple_string, vector_tuple_string_Flags_vector_u16,
    vector_tuple_string_Flags_vector_u8, vector_tuple_string_string, vector_tuple_vector_Module,
    vector_tuple_vector_i32_i32, vector_variant_GenericKind_u32, vector_variant_NumType_RefType,
    vector_vector_DriverActionSpec, vector_vector_EdgeSpec, vector_vector_FieldType, vector_vector_FuzzBinopOp,
    vector_vector_Module, vector_vector_RecursionGroup, vector_vector_SourceModuleSpec, vector_vector_StmtSpec,
    vector_vector_SubType, vector_vector_SyntheticModuleKind, vector_vector_ValType, vector_vector_Value,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::types::span::Span_const_string;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKey_20ff, HashKey_7208, HashKey_864a, HashKey_Hash_Regexp_ptr_1_0, HashKey_Hash_State_ptr_1_0,
    HashKey_Hash_u16_u16_1_0, HashKey_Hash_u32_i32_1_0, HashKey_Hash_u8_i8_1_0, HashKey_Hash_u8_u8_1_0,
    HashKey_PrefilterHash_Prefilter_ptr_0_8, HashKey_StateHash_State_ptr_0_8, HashKey_d8e6, HashKey_e643, HashKey_ef0b,
};
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::ArbitraryFloat32_Lambda_279;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::ArbitrarySimd_Lambda_653;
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
    __args: string_view,
    __args_3: optional_i32,
    __args_4: *mut FuzzTestFuzzerImpl_Input,
) {
    __invoke_Lambda_ref_4b8b(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_e88f(
    __f: *mut FuzzTestFuzzerImpl_PopulateFromSeeds_Lambda,
    __args: string_view,
    __args_3: optional_i32,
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
    __args_4: string_view,
) {
    __invoke_Lambda_ref_4362(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_3a5f(
    __f: *mut Runtime_PrintReport_Lambda_345,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_58eb(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_f82b(
    __f: *mut FuzzTestFuzzerImpl_ReadReproducerToMinimize_Lambda,
    __args: string_view,
    __args_3: optional_i32,
    __args_4: *mut FuzzTestFuzzerImpl_Input,
) {
    __invoke_Lambda_ref_f804(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_9b20(
    ret: *mut Status,
    __f: *mut FuzzTestFuzzerImpl_ForEachInput_Lambda,
    __args: string_view,
    __args_3: optional_i32,
    __args_4: *mut string,
) {
    __invoke_Lambda_ref_7d26(ret, __f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_b8e6(
    __f: *mut FuzzTestFuzzerImpl_MinimizeCorpusIfInMinimizationMode_Lambda,
    __args: string_view,
    __args_3: optional_i32,
    __args_4: *mut FuzzTestFuzzerImpl_Input,
) {
    __invoke_Lambda_ref_29ce(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_string_view_Cord_ref(
    __f: *mut SetMessage_Lambda,
    __args: string_view,
    __args_3: *const Cord,
) {
    __invoke_Lambda_ref_string_view_Cord_ref(__f, __args, __args_3);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_28_14825(
    __f: *mut RunCommand_Lambda_351,
    __args: string_view,
) {
    __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_1c8da(__f, __args);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_28_e5d59(
    __f: *mut RunCommand_Lambda_352,
    __args: string_view,
) {
    __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_4d863(__f, __args);
}

#[inline]
pub unsafe fn invoke_Lambda_ref(__f: *mut RunCommand_Lambda_353) -> bool {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_c85ff(__f)
}

#[inline]
pub unsafe fn invoke_Lambda_ref_cd12(
    __f: *mut AggregatePrinter_8164_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_6f81(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_3367(
    __f: *mut AggregatePrinter_da80_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_6b33(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_a7c6(
    __f: *mut AggregatePrinter_4957_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_a27b(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_3ba1(
    __f: *mut AggregatePrinter_22ca_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_f274(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_089e(
    __f: *mut AggregatePrinter_70d8_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_41fa(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_ed99(
    __f: *mut AggregatePrinter_4fe4_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_d2fc(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_00e9(
    __f: *mut AggregatePrinter_4080_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_aaeb(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_cf14(
    __f: *mut AggregatePrinter_a05a_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_ae05(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_ed2f(
    __f: *mut AggregatePrinter_f465_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_f48f(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_97f7(
    __f: *mut AggregatePrinter_9136_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_f6f0(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_982c(
    __f: *mut AggregatePrinter_9d32_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_415c(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_ef7e(
    __f: *mut AggregatePrinter_0f92_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_0be2(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_a4b8(
    __f: *mut AggregatePrinter_2f23_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_3ff6(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_dfa9(
    __f: *mut AggregatePrinter_bcc3_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_ec30(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_3b12(
    __f: *mut AggregatePrinter_3236_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_3a19(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_0ea5(
    __f: *mut AggregatePrinter_5e45_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_7bfd(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_23bc(
    __f: *mut AggregatePrinter_3a62_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_1208(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_8bbc(
    __f: *mut AggregatePrinter_9e05_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_15f5(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_25e2(
    __f: *mut AggregatePrinter_59c2_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_790e(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_cfea(
    __f: *mut AggregatePrinter_d1b5_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_1e96(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_205b(
    __f: *mut AggregatePrinter_4064_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_63c8(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_a0a2(
    __f: *mut AggregatePrinter_bb20_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_4c0c(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_53f6(
    __f: *mut AggregatePrinter_d3af_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_d1c6(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_a920(
    __f: *mut AggregatePrinter_14a4_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_8eff(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_eae0(
    __f: *mut AggregatePrinter_fd57_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_0b7f(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_61d0(
    __f: *mut AggregatePrinter_69c2_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_4cdc(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_2e81(
    __f: *mut AggregatePrinter_6002_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_64c3(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_dcf5(
    __f: *mut AggregatePrinter_166f_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_6d11(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_50c6(
    __f: *mut AggregatePrinter_41fb_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_6f3f(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_4873(
    __f: *mut AggregatePrinter_2f53_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_0c24(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_90bb(
    __f: *mut AggregatePrinter_2943_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_6c29(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_a398(
    __f: *mut AggregatePrinter_0c9f_PrintCorpusValue_Lambda,
    __args: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __invoke_Lambda_ref_1f3f(__f, __args, __args_3, __args_4);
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
pub unsafe fn invoke_eebd(__f: *mut HashKey_Hash_State_ptr_1_0, __args: usize) -> usize { __invoke_8f00(__f, __args) }

#[inline]
pub unsafe fn invoke_fca1(__f: *mut HashKey_Hash_Regexp_ptr_1_0, __args: usize) -> usize { __invoke_994a(__f, __args) }

#[inline]
pub unsafe fn invoke_2c3b(__f: *mut HashKey_e643, __args: usize) -> usize { __invoke_35d6(__f, __args) }

#[inline]
pub unsafe fn invoke_7249(__f: *mut HashKey_864a, __args: usize) -> usize { __invoke_9ff7(__f, __args) }

#[inline]
pub unsafe fn invoke_20d4(__f: *mut HashKey_20ff, __args: usize) -> usize { __invoke_b089(__f, __args) }

#[inline]
pub unsafe fn invoke_f18f(__f: *mut HashKey_d8e6, __args: usize) -> usize { __invoke_fda5(__f, __args) }

#[inline]
pub unsafe fn invoke_24e3(__f: *mut HashKey_7208, __args: usize) -> usize { __invoke_0203(__f, __args) }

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
) -> optional_tuple_array_i32_4 {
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
    __args: string_view,
    __args_3: Span_const_string,
) {
    __invoke_Lambda_ref_ac3f(__f, __args, __args_3);
}

#[inline]
pub unsafe fn invoke_5cd5(__f: *const absl_AnyInvocable_fn_1c00c, __args: string_view, __args_3: Span_const_string) {
    __invoke_358e(__f, __args, __args_3);
}

#[inline]
pub unsafe fn invoke_aeb5(
    __f: *mut __bind_front_t_member_FuzzTestFuzzerImpl_ptr,
    __args: string_view,
    __args_3: optional_i32,
    __args_4: *mut FuzzTestFuzzerImpl_Input,
) {
    __invoke_3730(__f, __args, __args_3, __args_4);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_a3bcc(
    ret: *mut __Cr_vector_Value_e452e,
    __f: *mut __Cr_function_fn_77b17,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_aa425(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_342d3(
    ret: *mut vector_bool,
    __f: *mut __Cr_function_fn_bfede,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_20232(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_d798a(
    ret: *mut vector_i8,
    __f: *mut __Cr_function_fn_5fa36,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_b4ad6(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_0dfc1(
    ret: *mut vector_f64,
    __f: *mut __Cr_function_fn_bf88b,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_4c507(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_8df19(
    ret: *mut vector_i32,
    __f: *mut __Cr_function_fn_55eb2,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_bf8d9(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_81e69(
    ret: *mut vector_array_i32_4,
    __f: *mut __Cr_function_fn_40b86,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_5bb8c(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_2ccfa(
    ret: *mut vector_array_u8_16,
    __f: *mut __Cr_function_fn_7a058,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_2d4ff(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_d81f4(
    ret: *mut vector_array_Simd128_2,
    __f: *mut __Cr_function_fn_b7fcd,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_db4d1(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_c0e6b(
    ret: *mut vector_array_Simd128_3,
    __f: *mut __Cr_function_fn_ec5b8,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_a7939(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_dddf3(
    ret: *mut vector_array_Simd128_4,
    __f: *mut __Cr_function_fn_7f480,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_423b0(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_62e60(
    ret: *mut vector_map_string_Value,
    __f: *mut __Cr_function_fn_61ee7,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_c3da4(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_4bbbf(
    ret: *mut vector_pair_string_Value,
    __f: *mut __Cr_function_fn_5fb80,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_4b57e(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_bf76b(
    ret: *mut vector_set_i32,
    __f: *mut __Cr_function_fn_cb320,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_d10eb(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_6d397(
    ret: *mut vector_string,
    __f: *mut __Cr_function_fn_53e4b,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_988f6(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_88257(
    ret: *mut vector_tuple_i32_i32_vector_u8_bool,
    __f: *mut __Cr_function_fn_6741f,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_dc829(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_5d4b4(
    ret: *mut vector_tuple_i32_i32_vector_u8,
    __f: *mut __Cr_function_fn_924e7,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_d66da(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_d64b2(
    ret: *mut vector_tuple_i32,
    __f: *mut __Cr_function_fn_21693,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_4b993(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_c5597(
    ret: *mut vector_3be4,
    __f: *mut __Cr_function_fn_2c7c2,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_8c5ce(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_25e12(
    ret: *mut vector_tuple_set_i32_set_i32,
    __f: *mut __Cr_function_fn_508a8,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_8ee94(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_f688a(
    ret: *mut vector_tuple_string_string,
    __f: *mut __Cr_function_fn_13257,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_690f9(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_2d3aa(
    ret: *mut vector_tuple_string_Flags_vector_u8,
    __f: *mut __Cr_function_fn_25896,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_96db2(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_0843d(
    ret: *mut vector_tuple_string_Flags_vector_u16,
    __f: *mut __Cr_function_fn_1c807,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_d332b(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_f159e(
    ret: *mut vector_tuple_string,
    __f: *mut __Cr_function_fn_f9092,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_54618(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_76725(
    ret: *mut vector_tuple_vector_i32_i32,
    __f: *mut __Cr_function_fn_aac2a,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_b96d0(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_74701(
    ret: *mut vector_tuple_vector_Module,
    __f: *mut __Cr_function_fn_7fd3a,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_0a496(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_10116(
    ret: *mut vector_tuple_ModuleGraphSpec,
    __f: *mut __Cr_function_fn_8029a,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_a80e4(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_f26b3(
    ret: *mut vector_d8ff,
    __f: *mut __Cr_function_fn_09e12,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_4f969(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_85d28(
    ret: *mut vector_tuple_WasmOpcode_Float32_Float32,
    __f: *mut __Cr_function_fn_89eef,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_07ac6(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_74324(
    ret: *mut vector_tuple_WasmOpcode_Float32,
    __f: *mut __Cr_function_fn_44f5e,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_e72be(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_5c9d8(
    ret: *mut vector_5a2f,
    __f: *mut __Cr_function_fn_00d74,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_1dd8a(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_ef8bc(
    ret: *mut vector_71c5,
    __f: *mut __Cr_function_fn_71819,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_5805c(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_d82fb(
    ret: *mut vector_b755,
    __f: *mut __Cr_function_fn_2a9a1,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_ff2e1(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_e97c1(
    ret: *mut vector_variant_GenericKind_u32,
    __f: *mut __Cr_function_fn_0a013,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_b892d(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_f8714(
    ret: *mut vector_6557,
    __f: *mut __Cr_function_fn_2db7b,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_362d6(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_a6b55(
    ret: *mut vector_variant_NumType_RefType,
    __f: *mut __Cr_function_fn_d1912,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_cdb6e(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_79b1e(
    ret: *mut vector_vector_Value,
    __f: *mut __Cr_function_fn_c3274,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_7d29c(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_69084(
    ret: *mut vector_vector_i32,
    __f: *mut __Cr_function_fn_d075e,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_66518(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_ad044(
    ret: *mut vector_vector_u8,
    __f: *mut __Cr_function_fn_44151,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_69100(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_7cb55(
    ret: *mut vector_vector_u16,
    __f: *mut __Cr_function_fn_2293d,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_382b7(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_e07b6(
    ret: *mut vector_vector_DriverActionSpec,
    __f: *mut __Cr_function_fn_44904,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_352b7(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_61282(
    ret: *mut vector_vector_EdgeSpec,
    __f: *mut __Cr_function_fn_8ea33,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_942ef(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_e7b3b(
    ret: *mut vector_vector_SourceModuleSpec,
    __f: *mut __Cr_function_fn_b0ec5,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_be17c(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_16faa(
    ret: *mut vector_vector_StmtSpec,
    __f: *mut __Cr_function_fn_6353b,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_00314(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_2108b(
    ret: *mut vector_vector_SyntheticModuleKind,
    __f: *mut __Cr_function_fn_3ce79,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_54834(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_2dda7(
    ret: *mut vector_vector_FuzzBinopOp,
    __f: *mut __Cr_function_fn_46dd3,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_20ad4(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_596fa(
    ret: *mut vector_vector_FieldType,
    __f: *mut __Cr_function_fn_cff63,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_2184f(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_7417d(
    ret: *mut vector_vector_Module,
    __f: *mut __Cr_function_fn_af6cc,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_6d1fc(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_6f8be(
    ret: *mut vector_vector_RecursionGroup,
    __f: *mut __Cr_function_fn_12625,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_7b64d(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_2902c(
    ret: *mut vector_vector_SubType,
    __f: *mut __Cr_function_fn_bb03d,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_3e960(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_a7dfe(
    ret: *mut vector_vector_ValType,
    __f: *mut __Cr_function_fn_a9089,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_6bf27(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_6bea9(
    ret: *mut vector_u8,
    __f: *mut __Cr_function_fn_c4671,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_303b6(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_1be2c(
    ret: *mut vector_u32,
    __f: *mut __Cr_function_fn_10e52,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_22a3c(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_7e046(
    ret: *mut __Cr_vector_u16_afb8d,
    __f: *mut __Cr_function_fn_0385b,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_18b2a(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_97dbb(
    ret: *mut vector_DefaultExportKind,
    __f: *mut __Cr_function_fn_62f9f,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_2c98d(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_2b0d1(
    ret: *mut vector_DriverActionKind,
    __f: *mut __Cr_function_fn_2d327,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_d5253(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_36f9b(
    ret: *mut vector_DriverActionSpec,
    __f: *mut __Cr_function_fn_43c87,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_ee733(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_92ed2(
    ret: *mut vector_EdgeKind,
    __f: *mut __Cr_function_fn_2ba34,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_27d63(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_d6ede(
    ret: *mut vector_EdgeSpec,
    __f: *mut __Cr_function_fn_5cd72,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_adf78(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_ba2eb(
    ret: *mut vector_ModuleGraphSpec,
    __f: *mut __Cr_function_fn_594d3,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_62a08(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_bae2b(
    ret: *mut vector_OpKind,
    __f: *mut __Cr_function_fn_3fa76,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_12a80(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_c3d70(
    ret: *mut vector_SourceModuleSpec,
    __f: *mut __Cr_function_fn_2de8a,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_5584c(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_9feeb(
    ret: *mut vector_StmtSpec,
    __f: *mut __Cr_function_fn_82b02,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_5b755(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_069db(
    ret: *mut vector_SyntheticModuleKind,
    __f: *mut __Cr_function_fn_2ba40,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_34ec5(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_6873d(
    ret: *mut vector_ThenExportSpec,
    __f: *mut __Cr_function_fn_12df4,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_7f89b(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_8fe40(
    ret: *mut vector_ThenSettleKind,
    __f: *mut __Cr_function_fn_1b8f0,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_f5838(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_08853(
    ret: *mut vector_WrapperKind,
    __f: *mut __Cr_function_fn_d1115,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_e8ce6(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_069d1(
    ret: *mut vector_Flags,
    __f: *mut __Cr_function_fn_16e05,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_07007(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_5258d(
    ret: *mut vector_SharedFlag,
    __f: *mut __Cr_function_fn_6452c,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_b50b4(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_65985(
    ret: *mut vector_Float32,
    __f: *mut __Cr_function_fn_fe384,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_a3fba(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_ea3ce(
    ret: *mut vector_Simd128,
    __f: *mut __Cr_function_fn_db2be,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_8d71b(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_aeb20(
    ret: *mut vector_Flag,
    __f: *mut __Cr_function_fn_4a4ba,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_903e6(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_d21bb(
    ret: *mut vector_FuzzBinopOp,
    __f: *mut __Cr_function_fn_55861,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_96486(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_ba99a(
    ret: *mut vector_FuzzExtMulPairwiseTree,
    __f: *mut __Cr_function_fn_9b4b5,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_eaf92(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_ea491(
    ret: *mut vector_GenericKind,
    __f: *mut __Cr_function_fn_dbe90,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_48c12(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_19c4e(
    ret: *mut vector_Nullability,
    __f: *mut __Cr_function_fn_4377f,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_8fccc(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_4372f(
    ret: *mut vector_ValueType,
    __f: *mut __Cr_function_fn_bccae,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_b5867(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_d9c74(
    ret: *mut vector_WasmOpcode,
    __f: *mut __Cr_function_fn_0a5cf,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_4c2e7(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_2d291(
    ret: *mut vector_ArrayType,
    __f: *mut __Cr_function_fn_11944,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_9e492(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_62739(
    ret: *mut vector_FieldType,
    __f: *mut __Cr_function_fn_cae5d,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_5421b(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_9be1b(
    ret: *mut vector_FunctionType,
    __f: *mut __Cr_function_fn_92e3d,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_6d3bf(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_21110(
    ret: *mut vector_Module,
    __f: *mut __Cr_function_fn_e64d7,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_8215e(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_ca146(
    ret: *mut vector_NumType,
    __f: *mut __Cr_function_fn_8853e,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_a5239(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_3ab5f(
    ret: *mut vector_RecursionGroup,
    __f: *mut __Cr_function_fn_bdad6,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_84744(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_36ccc(
    ret: *mut vector_RefType,
    __f: *mut __Cr_function_fn_87629,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_3835e(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_2a92a(
    ret: *mut vector_StructType,
    __f: *mut __Cr_function_fn_e01ca,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_1dc29(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_aa880(
    ret: *mut vector_SubType,
    __f: *mut __Cr_function_fn_e3a5e,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_925ae(ret, __f);
}

#[inline]
pub unsafe fn __Cr_invoke_function_fn_ref_function_fn_ref_28_df857(
    ret: *mut vector_ValType,
    __f: *mut __Cr_function_fn_661e8,
) {
    __Cr___invoke_function_fn_ref_function_fn_ref_88_3ebed(ret, __f);
}

#[inline]
pub unsafe fn invoke_fn_ref_Float32_Float32(
    __f: Option<unsafe fn(u32, u32) -> Float32>,
    __args: Float32,
    __args_3: Float32,
) -> Float32 {
    __invoke_fn_ref_Float32_Float32(__f, __args, __args_3)
}

#[inline]
pub unsafe fn invoke_member_ref_3e2b(
    __f: *mut rt::MemberFn,
    __args: *mut FuzzTestFuzzerImpl,
    __args_3: string_view,
    __args_4: optional_i32,
    __args_5: *mut FuzzTestFuzzerImpl_Input,
) {
    __invoke_member_ref_1ba4(__f, __args, __args_3, __args_4, __args_5);
}

#[inline]
pub unsafe fn invoke_member_Watchdog_ptr(__f: *mut rt::MemberFn, __args: *mut Runtime_Watchdog) {
    __invoke_member_Watchdog_ptr(__f, __args);
}

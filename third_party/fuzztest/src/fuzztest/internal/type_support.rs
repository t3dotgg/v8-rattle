// Copyright 2022 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/internal/type_support.cc, third_party/fuzztest/src/fuzztest/internal/type_support.h

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, ModuleGraphSpec, OpKind,
    SourceModuleSpec, StmtSpec, SyntheticModuleKind, ThenExportSpec, ThenSettleKind, WrapperKind,
};
use crate::imports::{CEscape, Symbolize};
use crate::lib::__math::traits::{isfinite, isfinite_f64, isfinite_rtf80, isnan_f64};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__type_traits::integral_constant::integral_constant_i32_4;
use crate::lib::array::array_i32_4;
use crate::lib::ctype::{isdigit, isprint};
use crate::lib::json::value::Value;
use crate::lib::limits::{
    numeric_limits_f32_max_digits10_, numeric_limits_f64_max_digits10_, numeric_limits_rtf80_max_digits10_,
};
use crate::lib::string::string;
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::lib::third_party::abseil_cpp::absl::numeric::int128::{int128, uint128};
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::FormatSpecTemplate_655355;
use crate::lib::third_party::abseil_cpp::absl::strings::match_::{StartsWith, StrContains};
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::FormatRawSink;
use crate::lib::third_party::abseil_cpp::absl::strings::strip::ConsumeSuffix;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, tuple};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::common::simd128::Simd128;
use crate::src::copies::base::flags::Flags;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_i8_ptr_ptr, __wrap_iter_const_u8_ptr, op_eq___wrap_iter_const_i8_ptr_ptr_ref,
    op_eq___wrap_iter_const_u8_ptr_ref,
};
use crate::src::copies::lib::__type_traits::integral_constant::{
    integral_constant_usize_0, integral_constant_usize_1, integral_constant_usize_2, integral_constant_usize_3,
    integral_constant_usize_4,
};
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_i32, vector_u8};
use crate::src::copies::lib::array::array_u8_16;
use crate::src::copies::lib::set::set_i32;
use crate::src::copies::lib::tuple::{
    __Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e, __Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51,
    __Cr_tuple_i32_ref_42602, get_0_bool_1094, get_0_i32_1094, get_0_u32_1094, tuple_bool, tuple_i32, tuple_u32,
};
use crate::src::regexp::regexp_flags::Flag;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{GenericKind, Nullability, ValueType};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::copies::lib::__memory::construct_at::destroy_at_4276;
use crate::test_::unittests::copies::lib::__type_traits::integral_constant::{
    integral_constant_i32_1, integral_constant_i32_12, integral_constant_i32_16, integral_constant_i32_2,
    integral_constant_i32_3, integral_constant_i32_5, integral_constant_i32_9, integral_constant_usize_10,
    integral_constant_usize_11, integral_constant_usize_12, integral_constant_usize_13, integral_constant_usize_14,
    integral_constant_usize_15, integral_constant_usize_5, integral_constant_usize_6, integral_constant_usize_7,
    integral_constant_usize_8, integral_constant_usize_9,
};
use crate::test_::unittests::copies::lib::__utility::pair::pair_string_Value;
use crate::test_::unittests::copies::lib::__vector::vector::{
    __Cr_vector_Value_e452e, vector_DriverActionSpec, vector_EdgeSpec, vector_FieldType, vector_FuzzBinopOp,
    vector_Module, vector_RecursionGroup, vector_SourceModuleSpec, vector_StmtSpec, vector_SubType,
    vector_SyntheticModuleKind, vector_ValType,
};
use crate::test_::unittests::copies::lib::array::{array_Simd128_2, array_Simd128_3, array_Simd128_4, array_const_i8_ptr_4};
use crate::test_::unittests::copies::lib::list::{
    __list_const_iterator_1e47, __list_const_iterator_23ee, __list_const_iterator_5fba, __list_const_iterator_86c4,
    __list_const_iterator_CopyableAny_void_ptr, __list_const_iterator_ElementOfImplCorpusType_void_ptr,
    __list_const_iterator_c0c8, __list_const_iterator_c263, __list_const_iterator_d148, __list_const_iterator_efa4,
    __list_const_iterator_f3ad, __list_const_iterator_f75f, __list_const_iterator_i32_void_ptr,
    __list_const_iterator_tuple_i8_void_ptr, list_24c3, list_6dd3, list_98dd, list_CopyableAny,
    list_ElementOfImplCorpusType, list_c7b7, list_c801, list_db77, list_ff33, list_i32,
    list_tuple_ElementOfImplCorpusType_u8, list_tuple_i8, list_tuple_string_CopyableAny,
    list_tuple_u8_ElementOfImplCorpusType, op_ne___list_const_iterator_1e47_ref, op_ne___list_const_iterator_23ee_ref,
    op_ne___list_const_iterator_5fba_ref, op_ne___list_const_iterator_86c4_ref,
    op_ne___list_const_iterator_CopyableAny_void_ptr_ref,
    op_ne___list_const_iterator_ElementOfImplCorpusType_void_ptr_ref, op_ne___list_const_iterator_c0c8_ref,
    op_ne___list_const_iterator_c263_ref, op_ne___list_const_iterator_d148_ref, op_ne___list_const_iterator_efa4_ref,
    op_ne___list_const_iterator_f3ad_ref, op_ne___list_const_iterator_f75f_ref,
    op_ne___list_const_iterator_i32_void_ptr_ref, op_ne___list_const_iterator_tuple_i8_void_ptr_ref,
};
use crate::test_::unittests::copies::lib::map::map_string_Value;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::functional::function_ref::absl_FunctionRef_fn_60d35;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate, FormatSpecTemplate_131067, FormatSpecTemplate_131067_131067, FormatSpecTemplate_262148,
    FormatSpecTemplate_262148_524292, FormatSpecTemplate_524288, FormatSpecTemplate_524292,
    FormatSpecTemplate_524292_262148_524292, FormatSpecTemplate_524292_655355, FormatSpecTemplate_655355_654848,
    FormatSpecTemplate_655355_655355,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::{
    Format, Format_DriverActionSpec, Format_EdgeSpec, Format_Float32, Format_ModuleGraphSpec, Format_Simd128,
    Format_SourceModuleSpec, Format_StmtSpec, Format_ThenExportSpec, Format_const_i8_ptr,
    Format_const_i8_ptr_string_view, Format_i8, Format_i8_i8, Format_int128, Format_string,
    Format_string_const_i8_ptr_string_view, Format_string_usize, Format_string_view, Format_u8, Format_u8_u8,
    Format_uint128, StrFormat_i32_f32, StrFormat_i32_f64, StrFormat_i32_rtf80,
};
use crate::test_::unittests::copies::lib::tuple::{
    __Cr_get_0_ElementOfImplCorpusType_ref_tuple_ElementOfImplCorpusType_ref_ref_1086_fc2ce,
    __Cr_get_0_i32_ref_i32_ref_vector_u8_ref_tuple_i32_ref_i32_ref_vector_u8_ref_ref_1086_1d839,
    __Cr_get_0_list_CopyableAny_ref_tuple_list_CopyableAny_ref_ref_1086_5119d,
    __Cr_get_0_list_i32_ref_list_i32_ref_tuple_list_i32_ref_list_i32_ref_ref_1086_075d7,
    __Cr_get_0_string_ref_CopyableAny_ref_tuple_string_ref_CopyableAny_ref_ref_1086_41b69,
    __Cr_get_0_string_ref_string_ref_tuple_string_ref_string_ref_ref_1086_41930,
    __Cr_get_0_tuple_CopyableAny_ref_tuple_tuple_CopyableAny_ref_ref_1086_29e62,
    __Cr_get_0_vector_i32_ref_i32_ref_tuple_vector_i32_ref_i32_ref_ref_1086_f75dc,
    __Cr_get_1_i32_ref_i32_ref_vector_u8_ref_tuple_i32_ref_i32_ref_vector_u8_ref_ref_1086_0c06c,
    __Cr_get_1_list_i32_ref_list_i32_ref_tuple_list_i32_ref_list_i32_ref_ref_1086_3b002,
    __Cr_get_1_string_ref_CopyableAny_ref_tuple_string_ref_CopyableAny_ref_ref_1086_f876a,
    __Cr_get_1_string_ref_string_ref_tuple_string_ref_string_ref_ref_1086_43507,
    __Cr_get_1_vector_i32_ref_i32_ref_tuple_vector_i32_ref_i32_ref_ref_1086_385e7,
    __Cr_get_2_i32_ref_i32_ref_vector_u8_ref_tuple_i32_ref_i32_ref_vector_u8_ref_ref_1086_5127e,
    __Cr_tuple_CopyableAny_ref_CopyableAny_ref_72806, __Cr_tuple_ElementOfImplCorpusType_ref_997ef,
    __Cr_tuple_i32_ref_i32_ref_i32_ref_i32_ref_6d381, __Cr_tuple_i32_ref_i32_ref_vector_u8_ref_78261,
    __Cr_tuple_list_CopyableAny_ref_2e35e, __Cr_tuple_list_i32_ref_list_i32_ref_8ee58,
    __Cr_tuple_string_ref_CopyableAny_ref_92b4e, __Cr_tuple_string_ref_string_ref_63dea,
    __Cr_tuple_tuple_CopyableAny_ref_ce4f7, __Cr_tuple_vector_i32_ref_i32_ref_ba3ab, get_0_0147, get_0_02d5,
    get_0_02e6, get_0_0957, get_0_0af7, get_0_0fa0, get_0_1319, get_0_1f47, get_0_2497, get_0_25bd, get_0_2681,
    get_0_26ed, get_0_2787, get_0_3260, get_0_32ef, get_0_35c1, get_0_3726, get_0_3a48, get_0_3c26, get_0_3f3c,
    get_0_4475, get_0_4746, get_0_4779, get_0_4872, get_0_4881, get_0_4cb4, get_0_4df8, get_0_50cd, get_0_5251,
    get_0_5284, get_0_53bc, get_0_53f6, get_0_552d, get_0_5536, get_0_5627, get_0_59d6, get_0_5d6d, get_0_61f6,
    get_0_6229, get_0_671b, get_0_6ab7, get_0_6cd7, get_0_6dc3, get_0_6e4e, get_0_6eb7, get_0_7066, get_0_7208,
    get_0_77bb, get_0_7aeb, get_0_7dbe, get_0_87c1, get_0_8a2e, get_0_8acb, get_0_9799, get_0_9988, get_0_9a9c,
    get_0_ASTNode_ref_920a, get_0_ArbitraryImpl_bool_1094, get_0_ArbitraryImpl_f64_1094,
    get_0_ArbitraryImpl_string_1094, get_0_ArbitraryImpl_u32_1094, get_0_CopyableAny_1094, get_0_Domain_Simd128_1487,
    get_0_Domain_Simd128_Domain_Simd128_1094, get_0_Domain_Simd128_d622, get_0_Domain_Value_1094,
    get_0_Domain_Value_5c01, get_0_Domain_Value_9943, get_0_ElementOfImpl_ValueType_1094, get_0_FieldType_ref,
    get_0_InRangeImpl_i32_1094, get_0_InRangeImpl_i8_1094, get_0_InRangeImpl_i8_7e27, get_0_InRangeImpl_u8_5ee8,
    get_0_MapImpl_fn_Domain_Value_1094, get_0_ModuleGraphSpec_ref, get_0_Simd128_ref_4ad5, get_0_Simd128_ref_6a53,
    get_0_Simd128_ref_Simd128_ref, get_0_ValType_ref_bool_ref, get_0_ValueType_ref, get_0_WasmOpcode_ref_20bf,
    get_0_WasmOpcode_ref_655b, get_0_WasmOpcode_ref_9cfd, get_0_WasmOpcode_ref_Float32_ref, get_0_WasmOpcode_ref_b14d,
    get_0_WasmOpcode_ref_ddcd, get_0_WasmOpcode_ref_ea20, get_0_a029, get_0_a250, get_0_ad42, get_0_afc7,
    get_0_array_i32_4_1094, get_0_b095, get_0_b09e, get_0_b11b, get_0_b7ff, get_0_ba62, get_0_bea3, get_0_c0c3,
    get_0_c459, get_0_c635, get_0_d3c2, get_0_d864, get_0_d9c5, get_0_daad, get_0_df2e, get_0_e12d, get_0_e134,
    get_0_e185, get_0_e5a1, get_0_e863, get_0_ee87, get_0_f64_1094, get_0_f8ac, get_0_f986,
    get_0_i32_i32_tuple_i32_1094, get_0_i32_ref_058d, get_0_i32_ref_effb, get_0_i8_1094, get_0_list_CopyableAny_1094,
    get_0_list_tuple_string_CopyableAny_1094, get_0_set_i32_ref_set_i32_ref, get_0_string_1094, get_0_string_ref_2535,
    get_0_string_ref_Value_ref, get_0_string_ref_a898, get_0_tuple_ElementOfImplCorpusType_1094, get_0_u8_ref_3691,
    get_0_u8_ref_u8_ref_6594, get_0_u8_ref_u8_ref_bool_ref, get_0_variant_Flag_Flag_1094, get_0_vector_FieldType_ref,
    get_0_vector_Module_ref, get_0_vector_RecursionGroup_ref, get_0_vector_SubType_ref_bool_ref, get_10_0677,
    get_10_1421, get_10_8879, get_10_d1a0, get_10_d54d, get_10_d6cb, get_10_u8_ref_u8_ref_7aca, get_11_25e5,
    get_11_334e, get_11_4729, get_11_6243, get_11_9edb, get_11_d33e, get_11_u8_ref_u8_ref_5b2b, get_12_0558,
    get_12_83e4, get_12_f33a, get_12_u8_ref_u8_ref_8123, get_13_ee83, get_13_u8_ref_u8_ref_9dfa, get_14_206e,
    get_14_u8_ref_u8_ref_f21f, get_15_edc9, get_15_u8_ref_u8_ref_989d, get_1_0723, get_1_0ff8, get_1_185f, get_1_19e0,
    get_1_1e28, get_1_20a1, get_1_2199, get_1_29ce, get_1_2c28, get_1_3e2a, get_1_3ebc, get_1_3fad, get_1_4349,
    get_1_449c, get_1_479c, get_1_525c, get_1_5fd1, get_1_61b6, get_1_61c8, get_1_6275, get_1_6625, get_1_69d9,
    get_1_6af0, get_1_6bed, get_1_6cda, get_1_7125, get_1_7298, get_1_72c3, get_1_73ea, get_1_790e, get_1_827e,
    get_1_898d, get_1_899d, get_1_89ca, get_1_900e, get_1_91c4, get_1_9340, get_1_9afa, get_1_ASTNode_ref_0b53,
    get_1_Domain_Simd128_03b1, get_1_Domain_Simd128_Domain_Simd128_1094, get_1_Domain_Simd128_a72e,
    get_1_Domain_Value_66cb, get_1_Domain_Value_d1a0, get_1_InRangeImpl_i8_e73b, get_1_InRangeImpl_u8_2f51,
    get_1_Simd128_ref_0a22, get_1_Simd128_ref_Simd128_ref, get_1_Simd128_ref_d4a3, get_1_ValType_ref_bool_ref,
    get_1_WasmOpcode_ref_20ed, get_1_WasmOpcode_ref_383e, get_1_WasmOpcode_ref_5d6a, get_1_WasmOpcode_ref_9627,
    get_1_WasmOpcode_ref_Float32_ref, get_1_WasmOpcode_ref_a6d8, get_1_WasmOpcode_ref_b859, get_1_a27b, get_1_a96b,
    get_1_ab47, get_1_b1f6, get_1_b573, get_1_b668, get_1_bdd0, get_1_c00a, get_1_c1e8, get_1_c3d3, get_1_cd7b,
    get_1_cfd4, get_1_d24e, get_1_d30e, get_1_d641, get_1_d745, get_1_e1f2, get_1_e4cc, get_1_e790, get_1_ee9c,
    get_1_f3b4, get_1_f4eb, get_1_f527, get_1_fbf6, get_1_fd32, get_1_ffe4, get_1_i32_i32_tuple_i32_1094,
    get_1_i32_ref_42b9, get_1_i32_ref_6760, get_1_set_i32_ref_set_i32_ref, get_1_string_ref_658d,
    get_1_string_ref_Value_ref, get_1_string_ref_e4d1, get_1_u8_ref_4756, get_1_u8_ref_u8_ref_3297,
    get_1_u8_ref_u8_ref_bool_ref, get_1_vector_SubType_ref_bool_ref, get_2_025d, get_2_0859, get_2_0a6d, get_2_0b3f,
    get_2_1312, get_2_1403, get_2_19fa, get_2_21da, get_2_2a77, get_2_37e9, get_2_39d7, get_2_41c7_tuple_a185_ref,
    get_2_445c, get_2_4561, get_2_4c60, get_2_5a86, get_2_636b, get_2_6d08, get_2_7695, get_2_7c18, get_2_833a,
    get_2_8a2d, get_2_99ba, get_2_9c2a, get_2_9dac, get_2_9ead, get_2_ASTNode_ref_8005, get_2_Domain_Simd128_1e1c,
    get_2_Domain_Simd128_d6ff, get_2_Domain_Value_4779, get_2_Domain_Value_eee4, get_2_InRangeImpl_u8_a0e7,
    get_2_Simd128_ref_e1e5, get_2_Simd128_ref_f029, get_2_WasmOpcode_ref_0d53, get_2_WasmOpcode_ref_1be8,
    get_2_WasmOpcode_ref_343e, get_2_WasmOpcode_ref_9a01, get_2_WasmOpcode_ref_ad2f, get_2_WasmOpcode_ref_b743,
    get_2_a49b, get_2_a6d9, get_2_a94e, get_2_ae75, get_2_b0b8, get_2_b233, get_2_c1b9, get_2_c3a2, get_2_cae7,
    get_2_d332, get_2_e3c6, get_2_f5fe, get_2_fa6f, get_2_fe01, get_2_i32_i32_tuple_i32_1094, get_2_i32_ref_0384,
    get_2_i32_ref_1849, get_2_string_ref_784a, get_2_string_ref_cdb6, get_2_u8_ref_u8_ref_1949,
    get_2_u8_ref_u8_ref_bool_ref, get_3_038d, get_3_13a4, get_3_1b65, get_3_2d1d, get_3_3721, get_3_461a, get_3_4b95,
    get_3_5757, get_3_6ebc, get_3_732f, get_3_845a, get_3_8c42, get_3_Domain_Simd128_d13d, get_3_Domain_Value_3fed,
    get_3_InRangeImpl_u8_5c4f, get_3_Simd128_ref_9a09, get_3_WasmOpcode_ref_2589, get_3_WasmOpcode_ref_43c5,
    get_3_WasmOpcode_ref_7f92, get_3_WasmOpcode_ref_a795, get_3_WasmOpcode_ref_ae65, get_3_a41f, get_3_a970,
    get_3_aaa3, get_3_ae0a, get_3_b773, get_3_bb6c, get_3_c155, get_3_c562, get_3_c99d, get_3_ed03, get_3_f6e1,
    get_3_i32_ref_10d7, get_3_i32_ref_9aa9, get_3_u8_ref_u8_ref_9b2b, get_4_285a, get_4_2927, get_4_3452, get_4_4b1b,
    get_4_5a17, get_4_6cfb, get_4_6de1, get_4_831a, get_4_InRangeImpl_u8_9efe, get_4_WasmOpcode_ref_4e20,
    get_4_WasmOpcode_ref_c1aa, get_4_c576, get_4_u8_ref_u8_ref_aa9f, get_5_39f2, get_5_81ba, get_5_82a9, get_5_8dce,
    get_5_InRangeImpl_u8_04d3, get_5_WasmOpcode_ref_5629, get_5_WasmOpcode_ref_e248, get_5_c81b, get_5_cf17,
    get_5_eddc, get_5_u8_ref_u8_ref_91b5, get_6_76f6, get_6_794e, get_6_9ded, get_6_InRangeImpl_u8_41b1,
    get_6_WasmOpcode_ref_112c, get_6_WasmOpcode_ref_3307, get_6_da95, get_6_e810, get_6_fbc9, get_6_fc7d,
    get_6_u8_ref_u8_ref_35fa, get_7_14d4, get_7_7e39, get_7_8c5e, get_7_InRangeImpl_u8_66f1, get_7_WasmOpcode_ref_76d6,
    get_7_WasmOpcode_ref_ac9a, get_7_b030, get_7_e085, get_7_fa9e, get_7_u8_ref_u8_ref_e33a, get_8_0c45, get_8_2551,
    get_8_62d7, get_8_760e, get_8_9065, get_8_InRangeImpl_u8_3f14, get_8_WasmOpcode_ref_ab2c,
    get_8_WasmOpcode_ref_ec94, get_8_a351, get_8_u8_ref_u8_ref_bbf3, get_9_2301, get_9_2ea2, get_9_711f, get_9_81a5,
    get_9_InRangeImpl_u8_d66d, get_9_WasmOpcode_ref_965a, get_9_u8_ref_u8_ref_a742, tuple_0142, tuple_03e4, tuple_043d,
    tuple_07ea, tuple_0a34, tuple_0e87, tuple_1705, tuple_17fb, tuple_1b51, tuple_2094, tuple_225c, tuple_243e,
    tuple_28e7, tuple_292b, tuple_3512, tuple_38d3, tuple_3ebf, tuple_4141, tuple_434a, tuple_43c3, tuple_4461,
    tuple_44cc, tuple_471e, tuple_47a8, tuple_4a47, tuple_4b37, tuple_4e98, tuple_5087, tuple_5667, tuple_59c5,
    tuple_59cb, tuple_59d1, tuple_5abf, tuple_5bd2, tuple_60c5, tuple_632e, tuple_64ec, tuple_6910, tuple_6925,
    tuple_6aaf, tuple_6b53, tuple_7018, tuple_71c3, tuple_774c, tuple_7b50, tuple_7caf, tuple_8356, tuple_8365,
    tuple_8723, tuple_8727, tuple_87ec, tuple_8976, tuple_8e48, tuple_8f7e, tuple_96b6, tuple_96c9, tuple_993b,
    tuple_99fd, tuple_9af5, tuple_ASTNode_CopyableAny_CopyableAny, tuple_ASTNode_ref_5ca4, tuple_ArbitraryImpl_bool,
    tuple_ArbitraryImpl_f64, tuple_ArbitraryImpl_string, tuple_ArbitraryImpl_u32, tuple_ArbitraryImpl_u8_f46a,
    tuple_CopyableAny, tuple_CopyableAny_7dda, tuple_CopyableAny_CopyableAny, tuple_CopyableAny_aefe,
    tuple_CopyableAny_ref_6307, tuple_CopyableAny_ref_c39a, tuple_Domain_Simd128_4860, tuple_Domain_Simd128_7bfc,
    tuple_Domain_Simd128_Domain_Simd128, tuple_Domain_Value, tuple_Domain_Value_6703, tuple_Domain_Value_85b8,
    tuple_ElementOfImplCorpusType, tuple_ElementOfImplCorpusType_u8, tuple_ElementOfImpl_ValueType,
    tuple_FieldType_ref, tuple_InRangeImpl_i32, tuple_InRangeImpl_i32_64c0, tuple_InRangeImpl_i8,
    tuple_InRangeImpl_i8_ElementOfImpl_i8, tuple_InRangeImpl_u8_6429, tuple_MapImpl_fn_Domain_Value,
    tuple_ModuleGraphSpec, tuple_ModuleGraphSpec_ref, tuple_Simd128_ref_Simd128_ref, tuple_Simd128_ref_c67b,
    tuple_Simd128_ref_efc2, tuple_ValType_ref_bool_ref, tuple_ValueType_ref, tuple_WasmOpcode_25df,
    tuple_WasmOpcode_7741, tuple_WasmOpcode_913c, tuple_WasmOpcode_Float32, tuple_WasmOpcode_Float32_Float32,
    tuple_WasmOpcode_ca5a, tuple_WasmOpcode_ref_2ed7, tuple_WasmOpcode_ref_8bdb, tuple_WasmOpcode_ref_Float32_ref,
    tuple_WasmOpcode_ref_b009, tuple_WasmOpcode_ref_d830, tuple_WasmOpcode_ref_eda1, tuple_WasmOpcode_ref_f45b,
    tuple_a178, tuple_a17c, tuple_a185, tuple_a93c, tuple_a943, tuple_aa9f, tuple_array_Simd128_4_a123,
    tuple_array_i32_4, tuple_b07b, tuple_b0ae, tuple_b38f, tuple_b616, tuple_b943, tuple_c0c3, tuple_c189, tuple_c20e,
    tuple_cdce, tuple_cefd, tuple_cfb6, tuple_d730, tuple_d73d, tuple_dfb1, tuple_e073, tuple_e0ae, tuple_e332,
    tuple_e5b3, tuple_e635, tuple_e6c2, tuple_e895, tuple_ea4e, tuple_ead1, tuple_f4d3, tuple_f5b0, tuple_f64,
    tuple_f893, tuple_fb12, tuple_ff2a, tuple_ff39, tuple_fff1, tuple_i32_i32_tuple_i32, tuple_i32_i32_vector_u8,
    tuple_i32_i32_vector_u8_bool, tuple_i32_ref_i32_ref_a331, tuple_i8, tuple_list_CopyableAny,
    tuple_list_i32_list_i32, tuple_list_tuple_string_CopyableAny, tuple_set_i32_ref_set_i32_ref, tuple_set_i32_set_i32,
    tuple_string, tuple_string_CopyableAny, tuple_string_Flags_vector_u16, tuple_string_Flags_vector_u8,
    tuple_string_ref_4e6b, tuple_string_ref_85d2, tuple_string_ref_Value_ref, tuple_string_string,
    tuple_tuple_CopyableAny, tuple_tuple_ElementOfImplCorpusType, tuple_u8_ElementOfImplCorpusType, tuple_u8_ref_a264,
    tuple_u8_ref_u8_ref_4417, tuple_u8_ref_u8_ref_bool_ref, tuple_variant_Flag_Flag, tuple_vector_FieldType_ref,
    tuple_vector_Module, tuple_vector_Module_ref, tuple_vector_RecursionGroup_ref, tuple_vector_SubType_ref_bool_ref,
    tuple_vector_i32_i32,
};
use crate::test_::unittests::copies::lib::variant::{
    get_0_56a9, get_0_5dc2, get_0_6e70, get_0_86fa, get_0_96e7, get_0_CopyableAny_7171, get_0_CopyableAny_fa7a,
    get_0_ElementOfImplCorpusType_i32_1378, get_0_ElementOfImplCorpusType_u32_1378, get_0_Flag_Flag_1378, get_0_a0e4,
    get_0_e767, get_0_i8_ElementOfImplCorpusType_1378, get_1_090c, get_1_1a8c, get_1_1c26, get_1_29e2, get_1_3809,
    get_1_5b72, get_1_CopyableAny_26f6, get_1_CopyableAny_e6b4, get_1_ElementOfImplCorpusType_i32_1378,
    get_1_ElementOfImplCorpusType_u32_1378, get_1_Flag_Flag_1378, get_1_cbca, get_1_i8_ElementOfImplCorpusType_1378,
    get_2_5680, get_2_9d0d, get_2_CopyableAny_04f2, get_2_CopyableAny_60b2, get_2_b3b2, get_2_e205, get_3_019c,
    get_3_4e45, get_3_CopyableAny_505c, variant_00fe, variant_09ab, variant_1f78, variant_37e9,
    variant_CopyableAny_dc04, variant_CopyableAny_f486, variant_ElementOfImplCorpusType_i32,
    variant_ElementOfImplCorpusType_u32, variant_Flag_Flag, variant_FunctionType_a37b, variant_GenericKind_u32,
    variant_NumType_RefType, variant_d3fa, variant_e1d0, variant_ede0, variant_i8_ElementOfImplCorpusType,
};
use crate::test_::unittests::json::json_unittest::{
    ArbitraryJsonPrimitive_bool_Lambda, ArbitraryJsonPrimitive_f64_Lambda, ArbitraryJsonPrimitive_string_Lambda,
};
use crate::test_::unittests::regexp::regexp_fuzzer::{
    ArbitraryBytes_u16_Lambda, ArbitraryBytes_u8_Lambda, ArbitraryFlags_Lambda_54,
};
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::ArbitraryFloat32_Lambda_277;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    ArbitraryBinopStructure_Lambda, ArbitrarySimd_Lambda_651, ExtMulPairwiseTree_Lambda, FuzzBinopOp,
    FuzzExtMulPairwiseOp, FuzzExtMulPairwiseTree,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, Module, NumType, RecursionGroup, RefType, StructType, SubType, ValType,
};
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    ConstructorOf_FuzzBinopOp_6c6f_Lambda, ConstructorOf_RefType_d3ff_Lambda, ConstructorOf_SubType_ccc0_Lambda,
    ConstructorOf_ValType_789e_Lambda, ConstructorOf_ValType_d1cd_Lambda,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl_0512, AggregateOfImpl_0700, AggregateOfImpl_0be6, AggregateOfImpl_0eec, AggregateOfImpl_22b7,
    AggregateOfImpl_501d, AggregateOfImpl_6a30, AggregateOfImpl_85b5, AggregateOfImpl_860a,
    AggregateOfImpl_ArrayType_1_e6c3, AggregateOfImpl_DriverActionSpec_3f17, AggregateOfImpl_EdgeSpec_1_4dbe,
    AggregateOfImpl_FieldType_1_661c, AggregateOfImpl_FunctionType_1_8b68, AggregateOfImpl_ModuleGraphSpec_b23a,
    AggregateOfImpl_Module_1_7774, AggregateOfImpl_NumType_1_7ad2, AggregateOfImpl_RecursionGroup_1_5817,
    AggregateOfImpl_SourceModuleSpec_d111, AggregateOfImpl_StmtSpec_1_041e, AggregateOfImpl_StructType_1_323a,
    AggregateOfImpl_ThenExportSpec_1_e32b, AggregateOfImpl_a0e1, AggregateOfImpl_a415, AggregateOfImpl_aa58,
    AggregateOfImpl_array_Simd128_2_fa4c, AggregateOfImpl_array_Simd128_3_fe02, AggregateOfImpl_array_Simd128_4_f915,
    AggregateOfImpl_array_i32_4_0_8b08, AggregateOfImpl_array_u8_16_0_89f1, AggregateOfImpl_c116, AggregateOfImpl_daa3,
    AggregateOfImpl_ef16, AggregateOfImpl_fd18, AggregateOfImpl_fdc7, AggregateOfImpl_tuple_i32_0_InRangeImpl_i32,
    AggregateOfImpl_tuple_string_0_4be0, AggregateOfImpl_tuple_string_0_cf4a,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImpl_u16;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    ContainerOfImplBase_69ee, ContainerOfImplBase_7ef9, ContainerOfImplBase_80f1,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{
    Domain_FuzzBinopOp, Domain_Module, Domain_Value,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase_ArbitraryImpl_bool_bool, DomainBase_ArbitraryImpl_f64_f64, DomainBase_ArbitraryImpl_u32_u32,
    DomainBase_InRangeImpl_i32_i32, DomainBase_InRangeImpl_i8_i8, DomainBase_InRangeImpl_u8_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImplCorpusType, ElementOfImpl_Nullability, ElementOfImpl_SharedFlag, ElementOfImpl_SyntheticModuleKind,
    ElementOfImpl_WasmOpcode,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl_i32;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl_Lambda_3ac6, MapImpl_Lambda_4042, MapImpl_Lambda_5faa, MapImpl_Lambda_InRangeImpl_i32,
    internal_MapImpl_Lambda_InRangeImpl_i8_ff510,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImpl_8399, OneOfImpl_9ab7, OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8, OneOfImpl_bebd,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImpl_53a7, VariantOfImpl_8c94, VariantOfImpl_fd79,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    ApplyIndex_0_Lambda, BindAggregate_1716, BindAggregate_1cae, BindAggregate_1db7, BindAggregate_28a3,
    BindAggregate_2c45, BindAggregate_3b7f, BindAggregate_3da8, BindAggregate_3ff1, BindAggregate_41e1,
    BindAggregate_462a, BindAggregate_5f15, BindAggregate_5f1f, BindAggregate_6214, BindAggregate_6684,
    BindAggregate_6cc3, BindAggregate_79c4, BindAggregate_8be5, BindAggregate_91da, BindAggregate_9543,
    BindAggregate_b403, BindAggregate_b4d9, BindAggregate_b5f2, BindAggregate_ca09, BindAggregate_ca0a,
    BindAggregate_caa6, BindAggregate_const_array_i32_4, BindAggregate_const_array_u8_16,
    BindAggregate_const_tuple_i32, BindAggregate_const_tuple_i32_i32_vector_u8,
    BindAggregate_const_tuple_list_CopyableAny, BindAggregate_const_tuple_list_i32_list_i32,
    BindAggregate_const_tuple_string, BindAggregate_const_tuple_string_CopyableAny,
    BindAggregate_const_tuple_string_string, BindAggregate_const_tuple_tuple_CopyableAny,
    BindAggregate_const_tuple_vector_i32_i32, BindAggregate_de46, DetectBindAggregate_11f1, DetectBindAggregate_42b5,
    DetectBindAggregate_524e, DetectBindAggregate_89ac, DetectBindAggregate_93e4, DetectBindAggregate_c94d,
    DetectBindAggregate_const_ArrayType_1, DetectBindAggregate_const_FieldType_2,
    DetectBindAggregate_const_FunctionType_2, DetectBindAggregate_const_FuzzBinopOp_3,
    DetectBindAggregate_const_FuzzExtMulPairwiseOp_4, DetectBindAggregate_const_FuzzExtMulPairwiseTree_7,
    DetectBindAggregate_const_Module_1, DetectBindAggregate_const_NumType_1,
    DetectBindAggregate_const_RecursionGroup_2, DetectBindAggregate_const_StructType_1,
    DetectBindAggregate_const_ValueType_0, DetectBindAggregate_const_array_Simd128_2_2,
    DetectBindAggregate_const_array_Simd128_3_3, DetectBindAggregate_const_array_Simd128_4_4,
    DetectBindAggregate_const_array_i32_4_4, DetectBindAggregate_const_array_u8_16_16,
    DetectBindAggregate_const_pair_string_Value_2, DetectBindAggregate_const_tuple_ModuleGraphSpec_1,
    DetectBindAggregate_const_tuple_WasmOpcode_Float32_2, DetectBindAggregate_const_tuple_i32_1,
    DetectBindAggregate_const_tuple_i32_i32_vector_u8_3, DetectBindAggregate_const_tuple_set_i32_set_i32_2,
    DetectBindAggregate_const_tuple_string_1, DetectBindAggregate_const_tuple_string_string_2,
    DetectBindAggregate_const_tuple_vector_Module_1, DetectBindAggregate_const_tuple_vector_i32_i32_2,
    DetectBindAggregate_d35a, DetectBindAggregate_d853, DetectBindAggregate_f6dc,
    internal_ApplyIndex_12_Lambda_Lambda_54_0612b, internal_ApplyIndex_12_Lambda_Lambda_54_dbfd4,
    internal_ApplyIndex_13_Lambda_Lambda_54_3e674, internal_ApplyIndex_13_Lambda_Lambda_54_ea417,
    internal_ApplyIndex_16_Lambda_Lambda_54_ba4d8, internal_ApplyIndex_16_Lambda_Lambda_54_f3a97,
    internal_ApplyIndex_1_Lambda_Lambda_54_114f8, internal_ApplyIndex_1_Lambda_Lambda_54_190f3,
    internal_ApplyIndex_1_Lambda_Lambda_54_19dae, internal_ApplyIndex_1_Lambda_Lambda_54_2026f,
    internal_ApplyIndex_1_Lambda_Lambda_54_2498b, internal_ApplyIndex_1_Lambda_Lambda_54_24c34,
    internal_ApplyIndex_1_Lambda_Lambda_54_285f0, internal_ApplyIndex_1_Lambda_Lambda_54_31db3,
    internal_ApplyIndex_1_Lambda_Lambda_54_32ebc, internal_ApplyIndex_1_Lambda_Lambda_54_40e7c,
    internal_ApplyIndex_1_Lambda_Lambda_54_418de, internal_ApplyIndex_1_Lambda_Lambda_54_42244,
    internal_ApplyIndex_1_Lambda_Lambda_54_46f8e, internal_ApplyIndex_1_Lambda_Lambda_54_4cc78,
    internal_ApplyIndex_1_Lambda_Lambda_54_4df8b, internal_ApplyIndex_1_Lambda_Lambda_54_4ea64,
    internal_ApplyIndex_1_Lambda_Lambda_54_4f8ef, internal_ApplyIndex_1_Lambda_Lambda_54_52feb,
    internal_ApplyIndex_1_Lambda_Lambda_54_53d59, internal_ApplyIndex_1_Lambda_Lambda_54_59e34,
    internal_ApplyIndex_1_Lambda_Lambda_54_5f16c, internal_ApplyIndex_1_Lambda_Lambda_54_60756,
    internal_ApplyIndex_1_Lambda_Lambda_54_651ac, internal_ApplyIndex_1_Lambda_Lambda_54_69bbe,
    internal_ApplyIndex_1_Lambda_Lambda_54_6e0de, internal_ApplyIndex_1_Lambda_Lambda_54_7184c,
    internal_ApplyIndex_1_Lambda_Lambda_54_7943a, internal_ApplyIndex_1_Lambda_Lambda_54_7a30c,
    internal_ApplyIndex_1_Lambda_Lambda_54_954e0, internal_ApplyIndex_1_Lambda_Lambda_54_95c57,
    internal_ApplyIndex_1_Lambda_Lambda_54_99b51, internal_ApplyIndex_1_Lambda_Lambda_54_a63da,
    internal_ApplyIndex_1_Lambda_Lambda_54_ad818, internal_ApplyIndex_1_Lambda_Lambda_54_ae87b,
    internal_ApplyIndex_1_Lambda_Lambda_54_b5ba1, internal_ApplyIndex_1_Lambda_Lambda_54_ba1de,
    internal_ApplyIndex_1_Lambda_Lambda_54_c4e27, internal_ApplyIndex_1_Lambda_Lambda_54_c71e1,
    internal_ApplyIndex_1_Lambda_Lambda_54_c838f, internal_ApplyIndex_1_Lambda_Lambda_54_cbee8,
    internal_ApplyIndex_1_Lambda_Lambda_54_ce686, internal_ApplyIndex_1_Lambda_Lambda_54_d12f2,
    internal_ApplyIndex_1_Lambda_Lambda_54_da31b, internal_ApplyIndex_1_Lambda_Lambda_54_da6aa,
    internal_ApplyIndex_1_Lambda_Lambda_54_dc196, internal_ApplyIndex_1_Lambda_Lambda_54_de5d5,
    internal_ApplyIndex_1_Lambda_Lambda_54_e24b8, internal_ApplyIndex_1_Lambda_Lambda_54_e7d40,
    internal_ApplyIndex_1_Lambda_Lambda_54_fc064, internal_ApplyIndex_2_Lambda_Lambda_54_06aa3,
    internal_ApplyIndex_2_Lambda_Lambda_54_1847e, internal_ApplyIndex_2_Lambda_Lambda_54_224fe,
    internal_ApplyIndex_2_Lambda_Lambda_54_235c1, internal_ApplyIndex_2_Lambda_Lambda_54_28438,
    internal_ApplyIndex_2_Lambda_Lambda_54_428e9, internal_ApplyIndex_2_Lambda_Lambda_54_5b1f1,
    internal_ApplyIndex_2_Lambda_Lambda_54_6b8f4, internal_ApplyIndex_2_Lambda_Lambda_54_70810,
    internal_ApplyIndex_2_Lambda_Lambda_54_79b65, internal_ApplyIndex_2_Lambda_Lambda_54_7dc60,
    internal_ApplyIndex_2_Lambda_Lambda_54_86235, internal_ApplyIndex_2_Lambda_Lambda_54_8746f,
    internal_ApplyIndex_2_Lambda_Lambda_54_914bf, internal_ApplyIndex_2_Lambda_Lambda_54_c3959,
    internal_ApplyIndex_2_Lambda_Lambda_54_cd6df, internal_ApplyIndex_2_Lambda_Lambda_54_d1b40,
    internal_ApplyIndex_2_Lambda_Lambda_54_e250a, internal_ApplyIndex_2_Lambda_Lambda_54_f4c3e,
    internal_ApplyIndex_2_Lambda_Lambda_54_f815c, internal_ApplyIndex_3_Lambda_Lambda_54_11796,
    internal_ApplyIndex_3_Lambda_Lambda_54_1fb89, internal_ApplyIndex_3_Lambda_Lambda_54_21ec6,
    internal_ApplyIndex_3_Lambda_Lambda_54_4630b, internal_ApplyIndex_3_Lambda_Lambda_54_4d24e,
    internal_ApplyIndex_3_Lambda_Lambda_54_5335d, internal_ApplyIndex_3_Lambda_Lambda_54_58e74,
    internal_ApplyIndex_3_Lambda_Lambda_54_59c5d, internal_ApplyIndex_3_Lambda_Lambda_54_75ea9,
    internal_ApplyIndex_3_Lambda_Lambda_54_7c1ce, internal_ApplyIndex_3_Lambda_Lambda_54_99374,
    internal_ApplyIndex_3_Lambda_Lambda_54_b3777, internal_ApplyIndex_3_Lambda_Lambda_54_b7848,
    internal_ApplyIndex_3_Lambda_Lambda_54_b82a9, internal_ApplyIndex_3_Lambda_Lambda_54_bc1e8,
    internal_ApplyIndex_3_Lambda_Lambda_54_d625e, internal_ApplyIndex_3_Lambda_Lambda_54_e573a,
    internal_ApplyIndex_3_Lambda_Lambda_54_ed90f, internal_ApplyIndex_3_Lambda_Lambda_54_f17e2,
    internal_ApplyIndex_4_Lambda_Lambda_54_05674, internal_ApplyIndex_4_Lambda_Lambda_54_11432,
    internal_ApplyIndex_4_Lambda_Lambda_54_170cf, internal_ApplyIndex_4_Lambda_Lambda_54_28277,
    internal_ApplyIndex_4_Lambda_Lambda_54_2acd1, internal_ApplyIndex_4_Lambda_Lambda_54_2b483,
    internal_ApplyIndex_4_Lambda_Lambda_54_3e25a, internal_ApplyIndex_4_Lambda_Lambda_54_41f18,
    internal_ApplyIndex_4_Lambda_Lambda_54_6046e, internal_ApplyIndex_4_Lambda_Lambda_54_71fb7,
    internal_ApplyIndex_4_Lambda_Lambda_54_9ec5d, internal_ApplyIndex_4_Lambda_Lambda_54_b163f,
    internal_ApplyIndex_4_Lambda_Lambda_54_e0569, internal_ApplyIndex_4_Lambda_Lambda_54_e8306,
    internal_ApplyIndex_5_Lambda_Lambda_54_7088a, internal_ApplyIndex_7_Lambda_Lambda_54_85ac9,
    internal_ApplyIndex_9_Lambda_Lambda_54_1188b, internal_ApplyIndex_9_Lambda_Lambda_54_aecd6,
    internal_Switch_2_Lambda_usize_Lambda_63_3e003, internal_Switch_2_Lambda_usize_Lambda_63_45b14,
    internal_Switch_2_Lambda_usize_Lambda_63_960de, internal_Switch_2_Lambda_usize_Lambda_63_a2faa,
    internal_Switch_2_Lambda_usize_Lambda_63_ab148, internal_Switch_2_Lambda_usize_Lambda_63_ad9a9,
    internal_Switch_2_Lambda_usize_Lambda_63_b737e, internal_Switch_2_Lambda_usize_Lambda_63_ebb1e,
    internal_Switch_3_Lambda_usize_Lambda_63_54a05, internal_Switch_3_Lambda_usize_Lambda_63_5f73d,
    internal_Switch_3_Lambda_usize_Lambda_63_d22d9, internal_Switch_4_Lambda_usize_Lambda_63_5b65e,
    internal_Switch_4_Lambda_usize_Lambda_63_cce50, internal_Switch_4_Lambda_usize_Lambda_63_f7c87,
};
use crate::third_party::fuzztest::src::fuzztest::internal::printer::{
    PrintMode, PrintValue_0881, PrintValue_0945, PrintValue_0b82, PrintValue_1277, PrintValue_190b, PrintValue_1bbc,
    PrintValue_1cfb, PrintValue_1fe6, PrintValue_214f, PrintValue_2363, PrintValue_27aa, PrintValue_2e3b,
    PrintValue_3464, PrintValue_3bc0, PrintValue_3e57, PrintValue_4044, PrintValue_4342, PrintValue_461f,
    PrintValue_46a0, PrintValue_4714, PrintValue_4ae1, PrintValue_4e5a, PrintValue_507a, PrintValue_5819,
    PrintValue_6041, PrintValue_6287, PrintValue_63d7, PrintValue_6e67, PrintValue_71d4, PrintValue_727d,
    PrintValue_74c8, PrintValue_7941, PrintValue_7ff8, PrintValue_80eb, PrintValue_811d, PrintValue_8540,
    PrintValue_921a, PrintValue_9354, PrintValue_95aa, PrintValue_98cb, PrintValue_9b4a, PrintValue_ArbitraryImpl_bool,
    PrintValue_ArbitraryImpl_f64, PrintValue_ArbitraryImpl_i32, PrintValue_ArbitraryImpl_string,
    PrintValue_ArbitraryImpl_u16, PrintValue_ArbitraryImpl_u32, PrintValue_ArbitraryImpl_u8,
    PrintValue_BitFlagCombinationOfImpl_Flag, PrintValue_Domain_Flags, PrintValue_Domain_Float32,
    PrintValue_Domain_FuzzBinopOp, PrintValue_Domain_FuzzExtMulPairwiseTree, PrintValue_Domain_Module,
    PrintValue_Domain_Simd128, PrintValue_Domain_Value, PrintValue_Domain_vector_u16, PrintValue_Domain_vector_u8,
    PrintValue_ElementOfImpl_DefaultExportKind, PrintValue_ElementOfImpl_DriverActionKind,
    PrintValue_ElementOfImpl_EdgeKind, PrintValue_ElementOfImpl_GenericKind, PrintValue_ElementOfImpl_Nullability,
    PrintValue_ElementOfImpl_OpKind, PrintValue_ElementOfImpl_SharedFlag, PrintValue_ElementOfImpl_ThenSettleKind,
    PrintValue_ElementOfImpl_ValueType, PrintValue_ElementOfImpl_WasmOpcode, PrintValue_ElementOfImpl_WrapperKind,
    PrintValue_ElementOfImpl_bool, PrintValue_ElementOfImpl_i32, PrintValue_ElementOfImpl_i8,
    PrintValue_ElementOfImpl_u32, PrintValue_ElementOfImpl_vector_u16, PrintValue_ElementOfImpl_vector_u8,
    PrintValue_FilterImpl_vector_FuzzBinopOp, PrintValue_InGrammarImpl_PatternNode, PrintValue_InRangeImpl_i32,
    PrintValue_InRangeImpl_i8, PrintValue_InRangeImpl_u32, PrintValue_InRangeImpl_u8,
    PrintValue_MapImpl_Lambda_InRangeImpl_i32, PrintValue_MapImpl_fn_Domain_Value, PrintValue_aa23, PrintValue_b206,
    PrintValue_b264, PrintValue_b673, PrintValue_b9b8, PrintValue_ba5f, PrintValue_bdc6, PrintValue_c3ec,
    PrintValue_c7f8, PrintValue_d381, PrintValue_d554, PrintValue_d939, PrintValue_e06d, PrintValue_e095,
    PrintValue_f392, PrintValue_f6c0, PrintValue_fafb,
    domain_implementor_PrintValue_MapImpl_Lambda_InRangeImpl_i8_MapImpl_Lambda_InRangeImpl_i8_ref_tuple_i8_ref__0a69f,
    print_mode,
};

pub unsafe fn PrintFloatingPointLiteral_f64(v: f64, out: FormatRawSink, suffix: string_view) {
    // "%#.*gf" would get us a valid literal, but the result would be unreasonably
    // long. Unfortunately, both the retention of a decimal point and the
    // retention of trailing zeros are controlled by that flag for g, and that
    // format specifier is needed to reasonably choose between decimal and
    // exponential notation.
    let mut num_string = rt::room!(string);
    StrFormat_i32_f64(
        &raw mut num_string,
        &FormatSpecTemplate_655355_654848::new(c"%.*g".as_ptr()),
        numeric_limits_f64_max_digits10_.p(),
        &raw const v,
    );
    let _num_string = rt::guard(&raw mut num_string);
    let needs_decimal: bool = isfinite_f64(v)
        && !StrContains(string::to_string_view(&raw const num_string), b'.' as i8)
        && !StrContains(string::to_string_view(&raw const num_string), b'e' as i8);
    let needs_suffix = isfinite_f64(v);
    Format_string_const_i8_ptr_string_view(
        out,
        &FormatSpecTemplate_524292_262148_524292::new(c"%s%s%s".as_ptr()),
        &raw const num_string,
        if needs_decimal { c".".as_ptr() } else { rt::EMPTY.as_ptr() },
        &if needs_suffix { suffix } else { string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 } },
    );
}

pub unsafe fn PrintFloatingPointLiteral_f32(v: f32, out: FormatRawSink, suffix: string_view) {
    // "%#.*gf" would get us a valid literal, but the result would be unreasonably
    // long. Unfortunately, both the retention of a decimal point and the
    // retention of trailing zeros are controlled by that flag for g, and that
    // format specifier is needed to reasonably choose between decimal and
    // exponential notation.
    let mut num_string = rt::room!(string);
    StrFormat_i32_f32(
        &raw mut num_string,
        &FormatSpecTemplate_655355_654848::new(c"%.*g".as_ptr()),
        numeric_limits_f32_max_digits10_.p(),
        &raw const v,
    );
    let _num_string = rt::guard(&raw mut num_string);
    let needs_decimal: bool = isfinite(v)
        && !StrContains(string::to_string_view(&raw const num_string), b'.' as i8)
        && !StrContains(string::to_string_view(&raw const num_string), b'e' as i8);
    let needs_suffix = isfinite(v);
    Format_string_const_i8_ptr_string_view(
        out,
        &FormatSpecTemplate_524292_262148_524292::new(c"%s%s%s".as_ptr()),
        &raw const num_string,
        if needs_decimal { c".".as_ptr() } else { rt::EMPTY.as_ptr() },
        &if needs_suffix { suffix } else { string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 } },
    );
}

pub unsafe fn PrintFloatingPointLiteral_rtf80(v: rt::f80, out: FormatRawSink, suffix: string_view) {
    // "%#.*gf" would get us a valid literal, but the result would be unreasonably
    // long. Unfortunately, both the retention of a decimal point and the
    // retention of trailing zeros are controlled by that flag for g, and that
    // format specifier is needed to reasonably choose between decimal and
    // exponential notation.
    let mut num_string = rt::room!(string);
    StrFormat_i32_rtf80(
        &raw mut num_string,
        &FormatSpecTemplate_655355_654848::new(c"%.*g".as_ptr()),
        numeric_limits_rtf80_max_digits10_.p(),
        &raw const v,
    );
    let _num_string = rt::guard(&raw mut num_string);
    let needs_decimal: bool = isfinite_rtf80(v)
        && !StrContains(string::to_string_view(&raw const num_string), b'.' as i8)
        && !StrContains(string::to_string_view(&raw const num_string), b'e' as i8);
    let needs_suffix = isfinite_rtf80(v);
    Format_string_const_i8_ptr_string_view(
        out,
        &FormatSpecTemplate_524292_262148_524292::new(c"%s%s%s".as_ptr()),
        &raw const num_string,
        if needs_decimal { c".".as_ptr() } else { rt::EMPTY.as_ptr() },
        &if needs_suffix { suffix } else { string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 } },
    );
}

impl IntegralPrinter {
    pub unsafe fn PrintUserValue_bool(this: *const Self, v: bool, out: FormatRawSink, p3: PrintMode) {
        Format_const_i8_ptr(
            out,
            &FormatSpecTemplate_262148::new(c"%s".as_ptr()),
            if v { c"true".as_ptr() } else { c"false".as_ptr() },
        );
    }

    pub unsafe fn PrintUserValue_uint128(this: *const Self, v: uint128, out: FormatRawSink, p3: PrintMode) {
        Format_uint128(out, &FormatSpecTemplate_655355::new(c"%d".as_ptr()), &raw const v);
    }

    pub unsafe fn PrintUserValue_int128(this: *const Self, v: int128, out: FormatRawSink, p3: PrintMode) {
        Format_int128(out, &FormatSpecTemplate_655355::new(c"%d".as_ptr()), &raw const v);
    }

    pub unsafe fn PrintUserValue(this: *const Self, v: i8, out: FormatRawSink, mode: PrintMode) {
        let unsigned_v = v as u8;
        match mode {
            print_mode::kHumanReadable => {
                if isprint(v as i32) != 0 {
                    Format_i8_i8(
                        out,
                        &FormatSpecTemplate_131067_131067::new(c"'%c' (%d)".as_ptr()),
                        &raw const v,
                        &raw const v,
                    );
                } else {
                    Format_u8_u8(
                        out,
                        &FormatSpecTemplate_655355_655355::new(c"0x%02x (%u)".as_ptr()),
                        &raw const unsigned_v,
                        &raw const unsigned_v,
                    );
                }
            }
            print_mode::kSourceCode => {
                if isprint(v as i32) != 0 {
                    Format_i8(out, &FormatSpecTemplate_131067::new(c"'%c'".as_ptr()), &raw const v);
                } else {
                    Format_u8(out, &FormatSpecTemplate_655355::new(c"'\\%03o'".as_ptr()), &raw const unsigned_v);
                }
            }
            _ => {}
        }
    }
}

pub unsafe fn PrintNonFinite(v: f64, nan: string_view, type_: string_view, out: FormatRawSink) {
    if isnan_f64(v) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"std::%s(\"\")".as_ptr()), &raw const nan);
    } else {
        Format_const_i8_ptr_string_view(
            out,
            &FormatSpecTemplate_262148_524292::new(c"%sstd::numeric_limits<%s>::infinity()".as_ptr()),
            if v > 0.0 { rt::EMPTY.as_ptr() } else { c"-".as_ptr() },
            &raw const type_,
        );
    }
}

impl FloatingPrinter {
    pub unsafe fn PrintUserValue(this: *const Self, v: f32, out: FormatRawSink, mode: PrintMode) {
        if mode == print_mode::kSourceCode && !isfinite(v) {
            PrintNonFinite(
                v as f64,
                string_view { __data_: c"nanf".as_ptr(), __size_: 4 },
                string_view { __data_: c"float".as_ptr(), __size_: 5 },
                out,
            );
            return;
        }
        PrintFloatingPointLiteral_f32(v, out, string_view { __data_: c"f".as_ptr(), __size_: 1 });
    }

    pub unsafe fn PrintUserValue_f64(this: *const Self, v: f64, out: FormatRawSink, mode: PrintMode) {
        if mode == print_mode::kSourceCode && !isfinite_f64(v) {
            PrintNonFinite(
                v,
                string_view { __data_: c"nan".as_ptr(), __size_: 3 },
                string_view { __data_: c"double".as_ptr(), __size_: 6 },
                out,
            );
            return;
        }
        PrintFloatingPointLiteral_f64(v, out, string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 });
    }

    pub unsafe fn PrintUserValue_rtf80(this: *const Self, v: rt::f80, out: FormatRawSink, mode: PrintMode) {
        if mode == print_mode::kSourceCode && !isfinite_rtf80(v) {
            PrintNonFinite(
                rt::f80_to_f64(v),
                string_view { __data_: c"nanl".as_ptr(), __size_: 4 },
                string_view { __data_: c"long double".as_ptr(), __size_: 11 },
                out,
            );
            return;
        }
        PrintFloatingPointLiteral_rtf80(v, out, string_view { __data_: c"L".as_ptr(), __size_: 1 });
    }
}

// Destroys `target` and constructs a new object of type `T` in place with
// `args`. This is useful for re-constructing objects in place when `T` is not
// assignable (e.g. tuples or variants containing non-assignable types).
pub unsafe fn ReconstructInPlace_ff54(
    target: *mut variant_ElementOfImplCorpusType_u32,
    args: variant_ElementOfImplCorpusType_u32,
) {
    rt::new_at(target, args);
}

pub unsafe fn ReconstructInPlace_0e92(target: *mut variant_09ab, args: *mut variant_09ab) { rt::new_at(target, *args); }

pub unsafe fn ReconstructInPlace_3e57(target: *mut variant_00fe, args: *mut variant_00fe) {
    destroy_at_4276(target);
    variant_00fe::__Cr_ctor_variant_00fe_ref_5fe48(target, args);
    target;
}

// If `prefix` is present in `name`, consume everything until the rightmost
// occurrence of `prefix` and return true. Otherwise, return false.
#[inline]
pub unsafe fn ConsumePrefixUntil(name: *mut string_view, prefix: string_view) -> bool {
    let pos: usize = (*name).rfind_string_view(prefix, usize::MAX);
    if usize::MAX == pos {
        return false;
    }
    string_view::__Cr_remove_prefix_usize_12681(name, pos.wrapping_add(prefix.__Cr_size_const_ed89c()));
    true
}

#[inline]
pub unsafe fn ConsumeUnnecessaryNamespacePrefix(name: *mut string_view) -> bool {
    let mut begin_1 = array_const_i8_ptr_4::begin(ConsumeUnnecessaryNamespacePrefix_prefixes.p());
    let end_1 = array_const_i8_ptr_4::end(ConsumeUnnecessaryNamespacePrefix_prefixes.p());
    while !op_eq___wrap_iter_const_i8_ptr_ptr_ref(begin_1, end_1) {
        let p = string_view::__Cr_new_i8_ptr_1bb49(*begin_1.op_deref());
        if ConsumePrefixUntil(name, p) {
            return true;
        }
        __wrap_iter_const_i8_ptr_ptr::op_inc(&raw mut begin_1);
    }
    false
}

pub static ConsumeUnnecessaryNamespacePrefix_prefixes: rt::Const<array_const_i8_ptr_4> =
    rt::Const::new(array_const_i8_ptr_4 {
        __elems_: [
            c"()::".as_ptr(),
            c"{anonymous}::".as_ptr(),
            c"(anonymous namespace)::".as_ptr(),
            c"<unnamed>::".as_ptr(),
        ],
    });

// Use a dedicated namespace so that GCC 12+'s __PRETTY_FUNCTION__ does not
// omit the `fuzztest::internal::` prefix for types defined in
// `fuzztest::internal`.
#[inline]
pub unsafe fn GetTypeName_Domain_Value() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<Json::Value>]".as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_Domain_vector_u8() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<std::vector<unsigned char>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_Domain_vector_u16() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<std::vector<unsigned short>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_Domain_vector_FuzzBinopOp() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<std::vector<v8::internal::wasm::FuzzBinopOp>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_Domain_Flags() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<v8::base::Flags<v8::internal::regexp::Flag>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_Domain_Float32() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<v8::internal::Float32>]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_Domain_Simd128() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<v8::internal::Simd128>]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_Domain_FuzzBinopOp() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<v8::internal::wasm::FuzzBinopOp>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_Domain_FuzzExtMulPairwiseTree() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<v8::internal::wasm::FuzzExtMulPairwiseTree>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_Domain_Module() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<v8::internal::wasm::test::Module>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_IndirectDomain_Value() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::DomainBuilder::IndirectDomain<Json::Value>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_OwningDomain_Value() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::DomainBuilder::OwningDomain<Json::Value>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_b217() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::array<int, 4>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_9a74() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_f9cb() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 2>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_2a2e() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 3>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_7c70() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 4>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_dee8() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::pair<std::string, Json::Value>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<std::string>, fuzztest::Domain<Json::Value>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_f8e1() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<int, int, std::vector<unsigned char>, bool>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::ArbitraryImpl<unsigned char>>, fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_3828() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<int, int, std::vector<unsigned char>>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::ArbitraryImpl<unsigned char>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_947d() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<int>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<int>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_a8c4() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::array<v8::internal::Simd128, 4>, v8::internal::wasm::FuzzExtMulPairwiseTree, int, bool>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 4>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>, fuzztest::Domain<v8::internal::wasm::FuzzExtMulPairwiseTree>, fuzztest::internal::InRangeImpl<int>, fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_d6c6() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::set<int>, std::set<int>>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::AssociativeContainerOfImpl<std::set<int>, fuzztest::internal::InRangeImpl<int>>, fuzztest::internal::AssociativeContainerOfImpl<std::set<int>, fuzztest::internal::InRangeImpl<int>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_a144() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::string, std::string>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::SequenceContainerOfImpl<std::string, fuzztest::internal::InRangeImpl<char>>, fuzztest::internal::SequenceContainerOfImpl<std::string, fuzztest::internal::InRangeImpl<char>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_b710() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::string, v8::base::Flags<v8::internal::regexp::Flag>, std::vector<unsigned char>>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::grammar::InGrammarImpl<fuzztest::internal::grammar::pattern::PatternNode>, fuzztest::Domain<v8::base::Flags<v8::internal::regexp::Flag>>, fuzztest::Domain<std::vector<unsigned char>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_6f6c() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::string, v8::base::Flags<v8::internal::regexp::Flag>, std::vector<unsigned short>>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::grammar::InGrammarImpl<fuzztest::internal::grammar::pattern::PatternNode>, fuzztest::Domain<v8::base::Flags<v8::internal::regexp::Flag>>, fuzztest::Domain<std::vector<unsigned short>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_3b7b() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::string>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<std::string>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_8f71() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::string>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::MapImpl<std::string (*)(const Json::Value &), fuzztest::Domain<Json::Value>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_599d() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::vector<int>, int>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::SequenceContainerOfImpl<std::vector<int>, fuzztest::internal::InRangeImpl<int>>, fuzztest::internal::InRangeImpl<int>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_f9e3() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::vector<v8::internal::wasm::test::Module>>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::Module>, fuzztest::Domain<v8::internal::wasm::test::Module>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ddab() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::(anonymous namespace)::ModuleGraphSpec>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ModuleGraphSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::SourceModuleSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::SourceModuleSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::EdgeSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::EdgeSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ArbitraryImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>>>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DefaultExportKind>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ThenExportSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::ThenSettleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::StmtSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::StmtSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::SyntheticModuleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::SyntheticModuleKind>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::DriverActionSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::DriverActionSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DriverActionKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_40f7() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::internal::wasm::WasmOpcode, std::array<v8::internal::Simd128, 3>, int, bool>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 3>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>, fuzztest::internal::InRangeImpl<int>, fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_9b97() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::Float32, v8::internal::Float32>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::Domain<v8::internal::Float32>, fuzztest::Domain<v8::internal::Float32>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_3711() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::Float32>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::Domain<v8::internal::Float32>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_a618() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::Simd128, std::vector<v8::internal::wasm::FuzzBinopOp>>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::internal::FilterImpl<std::vector<v8::internal::wasm::FuzzBinopOp>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_bc18() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, std::array<v8::internal::Simd128, 4>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, int, bool>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 4>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>, fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>, fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>, fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>, fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>, fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>, fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>, fuzztest::internal::InRangeImpl<int>, fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_6606() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, std::array<v8::internal::Simd128, 2>, int, unsigned char, int, bool>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 2>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<int>, fuzztest::internal::ArbitraryImpl<int>>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<int>, fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_b1a4() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::DriverActionSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DriverActionKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_554c() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::EdgeSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ArbitraryImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_0b2a() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ModuleGraphSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::SourceModuleSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::SourceModuleSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::EdgeSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::EdgeSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ArbitraryImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>>>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DefaultExportKind>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ThenExportSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::ThenSettleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::StmtSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::StmtSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::SyntheticModuleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::SyntheticModuleKind>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::DriverActionSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::DriverActionSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DriverActionKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_e534() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::SourceModuleSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::EdgeSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::EdgeSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ArbitraryImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>>>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DefaultExportKind>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ThenExportSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::ThenSettleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::StmtSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::StmtSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_2f93() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::StmtSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_22df() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ThenExportSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::ThenSettleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_5c0a() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_9b9d() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_e2c7() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_4889() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::Module, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::RecursionGroup>, fuzztest::internal::OneOfImpl<fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_6411() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_74f9() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_fc50() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ArbitraryImpl_bool() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<bool>]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ArbitraryImpl_i8() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<char>]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ArbitraryImpl_f64() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<double>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ArbitraryImpl_i32() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<int>]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ArbitraryImpl_u8() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<unsigned char>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ArbitraryImpl_u32() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<unsigned int>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ArbitraryImpl_u16() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<unsigned short>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_c9f3() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AssociativeContainerOfImpl<std::map<std::string, Json::Value>, fuzztest::internal::AggregateOfImpl<std::pair<std::string, Json::Value>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<std::string>, fuzztest::Domain<Json::Value>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_4ee3() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AssociativeContainerOfImpl<std::set<int>, fuzztest::internal::InRangeImpl<int>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_BitFlagCombinationOfImpl_Flag() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::BitFlagCombinationOfImpl<v8::internal::regexp::Flag>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_Value() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<Json::Value>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_bool() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<bool>]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_i8() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<char>]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_i32() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<int>]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_vector_u8() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<std::vector<unsigned char>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_vector_u16() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<std::vector<unsigned short>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_u32() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<unsigned int>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_DefaultExportKind() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DefaultExportKind>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_DriverActionKind() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DriverActionKind>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_EdgeKind() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_OpKind() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_bf56() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::SyntheticModuleKind>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_ThenSettleKind() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::ThenSettleKind>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_WrapperKind() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_SharedFlag() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_a996() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::internal::wasm::FuzzExtMulPairwiseTree>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_GenericKind() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_Nullability() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_ValueType() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_WasmOpcode() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_FilterImpl_vector_FuzzBinopOp() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::FilterImpl<std::vector<v8::internal::wasm::FuzzBinopOp>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_FilterImpl_Flags() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::FilterImpl<v8::base::Flags<v8::internal::regexp::Flag>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_InRangeImpl_i8() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::InRangeImpl<char>]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_InRangeImpl_i32() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::InRangeImpl<int>]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_InRangeImpl_u8() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::InRangeImpl<unsigned char>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_InRangeImpl_u32() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::InRangeImpl<unsigned int>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_InRegexpImpl() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::InRegexpImpl]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_d407() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/json/json-unittest.cc:63:24), fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_MapImpl_Lambda_ArbitraryImpl_f64() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/json/json-unittest.cc:63:24), fuzztest::internal::ArbitraryImpl<double>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_baf9() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/json/json-unittest.cc:63:24), fuzztest::internal::ArbitraryImpl<std::string>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_6abe() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:54:7), fuzztest::internal::OneOfImpl<fuzztest::internal::BitFlagCombinationOfImpl<v8::internal::regexp::Flag>, fuzztest::internal::BitFlagCombinationOfImpl<v8::internal::regexp::Flag>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn type_support_internal_GetTypeName_MapImpl_Lambda_InRangeImpl_i8_111_28da4() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::InRangeImpl<char>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn type_support_internal_GetTypeName_MapImpl_Lambda_InRangeImpl_i8_111_e63a1() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::InRangeImpl<char>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_4028() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_b65c() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_MapImpl_Lambda_InRangeImpl_i32() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc:1305:11), fuzztest::internal::InRangeImpl<int>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_9d98() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc:958:7), fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_6b0e() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_5e56() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::InRangeImpl<int>, fuzztest::internal::InRangeImpl<int>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc:1305:11), fuzztest::internal::InRangeImpl<int>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_f5dc() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_e239() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_c29a() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_1f41() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<Json::Value (*)(const std::map<std::string, Json::Value> &), fuzztest::internal::AssociativeContainerOfImpl<std::map<std::string, Json::Value>, fuzztest::internal::AggregateOfImpl<std::pair<std::string, Json::Value>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<std::string>, fuzztest::Domain<Json::Value>>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_978e() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<Json::Value (*)(const std::vector<Json::Value> &), fuzztest::internal::SequenceContainerOfImpl<std::vector<Json::Value>, fuzztest::Domain<Json::Value>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_MapImpl_fn_Domain_Value() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<std::string (*)(const Json::Value &), fuzztest::Domain<Json::Value>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_8517() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::Domain<Json::Value>, fuzztest::Domain<Json::Value>, fuzztest::Domain<Json::Value>, fuzztest::Domain<Json::Value>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_1b0d() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::Domain<Json::Value>, fuzztest::internal::MapImpl<Json::Value (*)(const std::vector<Json::Value> &), fuzztest::internal::SequenceContainerOfImpl<std::vector<Json::Value>, fuzztest::Domain<Json::Value>>>, fuzztest::internal::MapImpl<Json::Value (*)(const std::map<std::string, Json::Value> &), fuzztest::internal::AssociativeContainerOfImpl<std::map<std::string, Json::Value>, fuzztest::internal::AggregateOfImpl<std::pair<std::string, Json::Value>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<std::string>, fuzztest::Domain<Json::Value>>>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_22b2() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_aca0() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::BitFlagCombinationOfImpl<v8::internal::regexp::Flag>, fuzztest::internal::BitFlagCombinationOfImpl<v8::internal::regexp::Flag>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_f495() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<int>, fuzztest::internal::ArbitraryImpl<int>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_9aad() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<std::vector<unsigned char>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::InRangeImpl<char>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::ArbitraryImpl<unsigned char>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_13e2() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<std::vector<unsigned short>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned short>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned short>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::InRangeImpl<char>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned short>, fuzztest::internal::ArbitraryImpl<unsigned short>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_840c() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_bd72() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<v8::internal::wasm::FuzzExtMulPairwiseTree>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::FuzzExtMulPairwiseTree>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc:958:7), fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ArbitraryImpl<bool>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_572e() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_c117() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_00ee() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ReversibleMapImpl<(lambda at ../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc:277:7), (lambda at ../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc:279:7), fuzztest::internal::ArbitraryImpl<unsigned int>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_4c19() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ReversibleMapImpl<(lambda at ../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc:651:7), (lambda at ../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc:653:7), fuzztest::internal::AggregateOfImpl<std::array<int, 4>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ce2d() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::string, fuzztest::internal::ArbitraryImpl<char>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_cf9c() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::string, fuzztest::internal::InRangeImpl<char>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_dc59() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<Json::Value>, fuzztest::Domain<Json::Value>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_0a8a() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<int>, fuzztest::internal::InRangeImpl<int>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_a4a2() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::ArbitraryImpl<unsigned char>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_13ad() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::InRangeImpl<char>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_e473() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_414c() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned short>, fuzztest::internal::ArbitraryImpl<unsigned short>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_673f() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned short>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::InRangeImpl<char>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_e681() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned short>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_74c9() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::DriverActionSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::DriverActionSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DriverActionKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ed42() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::EdgeSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::EdgeSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ArbitraryImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_8081() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::SourceModuleSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::SourceModuleSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::EdgeSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::EdgeSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ArbitraryImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>>>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DefaultExportKind>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ThenExportSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::ThenSettleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::StmtSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::StmtSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_4d7a() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::StmtSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::StmtSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_2b1b() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::SyntheticModuleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::SyntheticModuleKind>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ad32() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::FuzzBinopOp>, fuzztest::Domain<v8::internal::wasm::FuzzBinopOp>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_b0e5() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_d476() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::Module>, fuzztest::Domain<v8::internal::wasm::test::Module>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_3766() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::RecursionGroup>, fuzztest::internal::OneOfImpl<fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_50cb() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_9311() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_UntypedDomainConcept() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::UntypedDomainConcept]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_0ff6() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_7d29() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_590a() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_InGrammarImpl_PatternNode() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::grammar::InGrammarImpl<fuzztest::internal::grammar::pattern::PatternNode>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_array_i32_4() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::array<int, 4>]".as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_array_u8_16() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::array<unsigned char, 16>]".as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_array_Simd128_2() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::array<v8::internal::Simd128, 2>]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_array_Simd128_3() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::array<v8::internal::Simd128, 3>]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_array_Simd128_4() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::array<v8::internal::Simd128, 4>]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_pair_string_Value() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::pair<std::string, Json::Value>]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_tuple_i32_i32_vector_u8_bool() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<int, int, std::vector<unsigned char>, bool>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_tuple_i32_i32_vector_u8() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<int, int, std::vector<unsigned char>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_tuple_i32() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<int>]".as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_d28a() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::array<v8::internal::Simd128, 4>, v8::internal::wasm::FuzzExtMulPairwiseTree, int, bool>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_tuple_set_i32_set_i32() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::set<int>, std::set<int>>]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_tuple_string_string() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::string, std::string>]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_tuple_string_Flags_vector_u8() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::string, v8::base::Flags<v8::internal::regexp::Flag>, std::vector<unsigned char>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_tuple_string_Flags_vector_u16() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::string, v8::base::Flags<v8::internal::regexp::Flag>, std::vector<unsigned short>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_tuple_string() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::string>]".as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_tuple_vector_i32_i32() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::vector<int>, int>]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_tuple_vector_Module() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::vector<v8::internal::wasm::test::Module>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_tuple_ModuleGraphSpec() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::(anonymous namespace)::ModuleGraphSpec>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_3749() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::internal::wasm::WasmOpcode, std::array<v8::internal::Simd128, 3>, int, bool>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_tuple_WasmOpcode_Float32_Float32() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::Float32, v8::internal::Float32>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_tuple_WasmOpcode_Float32() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::Float32>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_9335() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::Simd128, std::vector<v8::internal::wasm::FuzzBinopOp>>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_a732() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, std::array<v8::internal::Simd128, 4>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, int, bool>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_2deb() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, std::array<v8::internal::Simd128, 2>, int, unsigned char, int, bool>]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_DefaultExportKind() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::DefaultExportKind]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_DriverActionKind() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::DriverActionKind]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_DriverActionSpec() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::DriverActionSpec]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_EdgeKind() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::EdgeKind]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_EdgeSpec() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::EdgeSpec]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ModuleGraphSpec() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::ModuleGraphSpec]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_OpKind() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::OpKind]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_SourceModuleSpec() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::SourceModuleSpec]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_StmtSpec() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::StmtSpec]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_SyntheticModuleKind() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::SyntheticModuleKind]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ThenExportSpec() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::ThenExportSpec]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ThenSettleKind() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::ThenSettleKind]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_WrapperKind() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::WrapperKind]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_Flag() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::regexp::Flag]".as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_FuzzBinopOp() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::FuzzBinopOp]".as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_FuzzExtMulPairwiseOp() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::FuzzExtMulPairwiseOp]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_FuzzExtMulPairwiseTree() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::FuzzExtMulPairwiseTree]".as_ptr());
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_GenericKind() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::GenericKind]".as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_Nullability() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::Nullability]".as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ValueType() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::ValueType]".as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_WasmOpcode() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::WasmOpcode]".as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ArrayType() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::ArrayType]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_FieldType() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::FieldType]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_FunctionType() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::FunctionType]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_Module() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::Module]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_NumType() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::NumType]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_RecursionGroup() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::RecursionGroup]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_RefType() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::RefType]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_StructType() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::StructType]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_SubType() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::SubType]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ValType() -> string_view {
    let mut name = string_view::__Cr_new_41bb1();
    let mut prefix = string_view::__Cr_new_41bb1();
    let mut suffix = string_view::__Cr_new_41bb1();
    name = string_view::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::ValType]"
            .as_ptr(),
    );
    prefix = string_view { __data_: c"GetTypeName() [T = ".as_ptr(), __size_: 19 };
    suffix = string_view { __data_: c"]".as_ptr(), __size_: 1 };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

pub unsafe fn GetTypeNameIfUserDefined_array_i32_4() -> string_view {
    let type_name = GetTypeName_array_i32_4();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_array_u8_16() -> string_view {
    let type_name = GetTypeName_array_u8_16();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_array_Simd128_2() -> string_view {
    let type_name = GetTypeName_array_Simd128_2();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_array_Simd128_3() -> string_view {
    let type_name = GetTypeName_array_Simd128_3();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_array_Simd128_4() -> string_view {
    let type_name = GetTypeName_array_Simd128_4();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_pair_string_Value() -> string_view {
    let type_name = GetTypeName_pair_string_Value();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_tuple_i32_i32_vector_u8_bool() -> string_view {
    let type_name = GetTypeName_tuple_i32_i32_vector_u8_bool();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_tuple_i32_i32_vector_u8() -> string_view {
    let type_name = GetTypeName_tuple_i32_i32_vector_u8();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_tuple_i32() -> string_view {
    let type_name = GetTypeName_tuple_i32();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_3dd4() -> string_view {
    let type_name = GetTypeName_d28a();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_tuple_set_i32_set_i32() -> string_view {
    let type_name = GetTypeName_tuple_set_i32_set_i32();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_tuple_string_string() -> string_view {
    let type_name = GetTypeName_tuple_string_string();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_tuple_string_Flags_vector_u8() -> string_view {
    let type_name = GetTypeName_tuple_string_Flags_vector_u8();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_tuple_string_Flags_vector_u16() -> string_view {
    let type_name = GetTypeName_tuple_string_Flags_vector_u16();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_tuple_string() -> string_view {
    let type_name = GetTypeName_tuple_string();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_tuple_vector_i32_i32() -> string_view {
    let type_name = GetTypeName_tuple_vector_i32_i32();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_tuple_vector_Module() -> string_view {
    let type_name = GetTypeName_tuple_vector_Module();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_tuple_ModuleGraphSpec() -> string_view {
    let type_name = GetTypeName_tuple_ModuleGraphSpec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_9142() -> string_view {
    let type_name = GetTypeName_3749();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_tuple_WasmOpcode_Float32_Float32() -> string_view {
    let type_name = GetTypeName_tuple_WasmOpcode_Float32_Float32();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_tuple_WasmOpcode_Float32() -> string_view {
    let type_name = GetTypeName_tuple_WasmOpcode_Float32();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_b5d2() -> string_view {
    let type_name = GetTypeName_9335();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_6e8f() -> string_view {
    let type_name = GetTypeName_a732();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_0c81() -> string_view {
    let type_name = GetTypeName_2deb();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_DriverActionSpec() -> string_view {
    let type_name = GetTypeName_DriverActionSpec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_EdgeSpec() -> string_view {
    let type_name = GetTypeName_EdgeSpec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_ModuleGraphSpec() -> string_view {
    let type_name = GetTypeName_ModuleGraphSpec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_SourceModuleSpec() -> string_view {
    let type_name = GetTypeName_SourceModuleSpec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_StmtSpec() -> string_view {
    let type_name = GetTypeName_StmtSpec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_ThenExportSpec() -> string_view {
    let type_name = GetTypeName_ThenExportSpec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_FuzzBinopOp() -> string_view {
    let type_name = GetTypeName_FuzzBinopOp();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_FuzzExtMulPairwiseOp() -> string_view {
    let type_name = GetTypeName_FuzzExtMulPairwiseOp();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_FuzzExtMulPairwiseTree() -> string_view {
    let type_name = GetTypeName_FuzzExtMulPairwiseTree();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_ValueType() -> string_view {
    let type_name = GetTypeName_ValueType();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_ArrayType() -> string_view {
    let type_name = GetTypeName_ArrayType();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_FieldType() -> string_view {
    let type_name = GetTypeName_FieldType();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_FunctionType() -> string_view {
    let type_name = GetTypeName_FunctionType();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_Module() -> string_view {
    let type_name = GetTypeName_Module();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_NumType() -> string_view {
    let type_name = GetTypeName_NumType();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_RecursionGroup() -> string_view {
    let type_name = GetTypeName_RecursionGroup();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_StructType() -> string_view {
    let type_name = GetTypeName_StructType();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(type_name, string_view { __data_: c"<TYPE>".as_ptr(), __size_: 6 })
        || StartsWith(type_name, string_view { __data_: c"std::".as_ptr(), __size_: 5 })
    {
        return string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 };
    }
    type_name
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegralPrinter {
    pub _empty: u8,
}

impl IntegralPrinter {
    #[inline]
    pub unsafe fn PrintUserValue_i32(this: *const Self, v: i32, out: FormatRawSink, mode: PrintMode) {
        // Cast to [u]int128 to cover all integral types.
        Self::PrintUserValue_int128(this, int128::new(v), out, mode);
    }

    #[inline]
    pub unsafe fn PrintUserValue_u8(this: *const Self, v: u8, out: FormatRawSink, mode: PrintMode) {
        Self::PrintUserValue_uint128(this, uint128::new(v as i32), out, mode);
    }

    #[inline]
    pub unsafe fn PrintUserValue_u32(this: *const Self, v: u32, out: FormatRawSink, mode: PrintMode) {
        Self::PrintUserValue_uint128(this, uint128::new_u32(v), out, mode);
    }

    #[inline]
    pub unsafe fn PrintUserValue_u16(this: *const Self, v: u16, out: FormatRawSink, mode: PrintMode) {
        Self::PrintUserValue_uint128(this, uint128::new(v as i32), out, mode);
    }

    #[inline]
    pub unsafe fn PrintUserValue_DefaultExportKind(
        this: *const Self,
        v: DefaultExportKind,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            print_mode::kHumanReadable => {
                Format_string_view(
                    out,
                    &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
                    &GetTypeName_DefaultExportKind(),
                );
            }
            print_mode::kSourceCode => {
                Format_string_view(
                    out,
                    &FormatSpecTemplate_524292::new(c"static_cast<%s>(".as_ptr()),
                    &GetTypeName_DefaultExportKind(),
                );
            }
            _ => {}
        }
        Self::PrintUserValue_u8(this, v, out, mode);
        match mode {
            print_mode::kHumanReadable => {
                Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
            }
            print_mode::kSourceCode => {
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn PrintUserValue_DriverActionKind(
        this: *const Self,
        v: DriverActionKind,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            print_mode::kHumanReadable => {
                Format_string_view(
                    out,
                    &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
                    &GetTypeName_DriverActionKind(),
                );
            }
            print_mode::kSourceCode => {
                Format_string_view(
                    out,
                    &FormatSpecTemplate_524292::new(c"static_cast<%s>(".as_ptr()),
                    &GetTypeName_DriverActionKind(),
                );
            }
            _ => {}
        }
        Self::PrintUserValue_u8(this, v, out, mode);
        match mode {
            print_mode::kHumanReadable => {
                Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
            }
            print_mode::kSourceCode => {
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn PrintUserValue_EdgeKind(this: *const Self, v: EdgeKind, out: FormatRawSink, mode: PrintMode) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            print_mode::kHumanReadable => {
                Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s{".as_ptr()), &GetTypeName_EdgeKind());
            }
            print_mode::kSourceCode => {
                Format_string_view(
                    out,
                    &FormatSpecTemplate_524292::new(c"static_cast<%s>(".as_ptr()),
                    &GetTypeName_EdgeKind(),
                );
            }
            _ => {}
        }
        Self::PrintUserValue_u8(this, v, out, mode);
        match mode {
            print_mode::kHumanReadable => {
                Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
            }
            print_mode::kSourceCode => {
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn PrintUserValue_OpKind(this: *const Self, v: OpKind, out: FormatRawSink, mode: PrintMode) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            print_mode::kHumanReadable => {
                Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s{".as_ptr()), &GetTypeName_OpKind());
            }
            print_mode::kSourceCode => {
                Format_string_view(
                    out,
                    &FormatSpecTemplate_524292::new(c"static_cast<%s>(".as_ptr()),
                    &GetTypeName_OpKind(),
                );
            }
            _ => {}
        }
        Self::PrintUserValue_u8(this, v, out, mode);
        match mode {
            print_mode::kHumanReadable => {
                Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
            }
            print_mode::kSourceCode => {
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn PrintUserValue_SyntheticModuleKind(
        this: *const Self,
        v: SyntheticModuleKind,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            print_mode::kHumanReadable => {
                Format_string_view(
                    out,
                    &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
                    &GetTypeName_SyntheticModuleKind(),
                );
            }
            print_mode::kSourceCode => {
                Format_string_view(
                    out,
                    &FormatSpecTemplate_524292::new(c"static_cast<%s>(".as_ptr()),
                    &GetTypeName_SyntheticModuleKind(),
                );
            }
            _ => {}
        }
        Self::PrintUserValue_u8(this, v, out, mode);
        match mode {
            print_mode::kHumanReadable => {
                Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
            }
            print_mode::kSourceCode => {
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn PrintUserValue_ThenSettleKind(
        this: *const Self,
        v: ThenSettleKind,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            print_mode::kHumanReadable => {
                Format_string_view(
                    out,
                    &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
                    &GetTypeName_ThenSettleKind(),
                );
            }
            print_mode::kSourceCode => {
                Format_string_view(
                    out,
                    &FormatSpecTemplate_524292::new(c"static_cast<%s>(".as_ptr()),
                    &GetTypeName_ThenSettleKind(),
                );
            }
            _ => {}
        }
        Self::PrintUserValue_u8(this, v, out, mode);
        match mode {
            print_mode::kHumanReadable => {
                Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
            }
            print_mode::kSourceCode => {
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn PrintUserValue_WrapperKind(this: *const Self, v: WrapperKind, out: FormatRawSink, mode: PrintMode) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            print_mode::kHumanReadable => {
                Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s{".as_ptr()), &GetTypeName_WrapperKind());
            }
            print_mode::kSourceCode => {
                Format_string_view(
                    out,
                    &FormatSpecTemplate_524292::new(c"static_cast<%s>(".as_ptr()),
                    &GetTypeName_WrapperKind(),
                );
            }
            _ => {}
        }
        Self::PrintUserValue_u8(this, v, out, mode);
        match mode {
            print_mode::kHumanReadable => {
                Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
            }
            print_mode::kSourceCode => {
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn PrintUserValue_Flag(this: *const Self, v: Flag, out: FormatRawSink, mode: PrintMode) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            print_mode::kHumanReadable => {
                Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s{".as_ptr()), &GetTypeName_Flag());
            }
            print_mode::kSourceCode => {
                Format_string_view(
                    out,
                    &FormatSpecTemplate_524292::new(c"static_cast<%s>(".as_ptr()),
                    &GetTypeName_Flag(),
                );
            }
            _ => {}
        }
        Self::PrintUserValue_i32(this, v, out, mode);
        match mode {
            print_mode::kHumanReadable => {
                Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
            }
            print_mode::kSourceCode => {
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn PrintUserValue_GenericKind(this: *const Self, v: GenericKind, out: FormatRawSink, mode: PrintMode) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            print_mode::kHumanReadable => {
                Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s{".as_ptr()), &GetTypeName_GenericKind());
            }
            print_mode::kSourceCode => {
                Format_string_view(
                    out,
                    &FormatSpecTemplate_524292::new(c"static_cast<%s>(".as_ptr()),
                    &GetTypeName_GenericKind(),
                );
            }
            _ => {}
        }
        Self::PrintUserValue_u32(this, v, out, mode);
        match mode {
            print_mode::kHumanReadable => {
                Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
            }
            print_mode::kSourceCode => {
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn PrintUserValue_Nullability(this: *const Self, v: Nullability, out: FormatRawSink, mode: PrintMode) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            print_mode::kHumanReadable => {
                Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s{".as_ptr()), &GetTypeName_Nullability());
            }
            print_mode::kSourceCode => {
                Format_string_view(
                    out,
                    &FormatSpecTemplate_524292::new(c"static_cast<%s>(".as_ptr()),
                    &GetTypeName_Nullability(),
                );
            }
            _ => {}
        }
        Self::PrintUserValue_bool(this, v, out, mode);
        match mode {
            print_mode::kHumanReadable => {
                Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
            }
            print_mode::kSourceCode => {
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn PrintUserValue_WasmOpcode(this: *const Self, v: WasmOpcode, out: FormatRawSink, mode: PrintMode) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            print_mode::kHumanReadable => {
                Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s{".as_ptr()), &GetTypeName_WasmOpcode());
            }
            print_mode::kSourceCode => {
                Format_string_view(
                    out,
                    &FormatSpecTemplate_524292::new(c"static_cast<%s>(".as_ptr()),
                    &GetTypeName_WasmOpcode(),
                );
            }
            _ => {}
        }
        Self::PrintUserValue_u32(this, v, out, mode);
        match mode {
            print_mode::kHumanReadable => {
                Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
            }
            print_mode::kSourceCode => {
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatingPrinter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrinter {
    pub _empty: u8,
}

impl StringPrinter {
    pub const kMaxStringSize: i32 = 1000;

    #[inline]
    pub unsafe fn PrintUserValue_string(self, v: *const string, out: FormatRawSink, mode: PrintMode) {
        match mode {
            print_mode::kHumanReadable => {
                Format(out, &FormatSpecTemplate::new(c"\"".as_ptr()));
                let mut i: i32 = 0;
                for c in rt::values(string::begin_const(v).__i_, string::end_const(v).__i_) {
                    if isprint(c as i32) != 0 {
                        Format_i8(out, &FormatSpecTemplate_131067::new(c"%c".as_ptr()), &raw const c);
                    } else {
                        Format_i8(out, &FormatSpecTemplate_131067::new(c"\\%03o".as_ptr()), &raw const c);
                    }
                    i = i.wrapping_add(1);
                    if i >= Self::kMaxStringSize {
                        Format(out, &FormatSpecTemplate::new(c" ...".as_ptr()));
                        break;
                    }
                }
                Format(out, &FormatSpecTemplate::new(c"\"".as_ptr()));
            }
            print_mode::kSourceCode => {
                // Make sure to properly C-escape strings when printing source code, and
                // explicitly construct a std::string of the right length if there is an
                // embedded NULL character.
                let mut input = rt::room!(string);
                string::ctor_const_i8_ptr_0(
                    &raw mut input,
                    string::data_const(v),
                    string::data_const(v).add(string::size(v)),
                    rt::zeroed!(allocator_i8),
                );
                let _input = rt::guard(&raw mut input);
                let mut escaped = rt::room!(string);
                CEscape(&raw mut escaped, string::to_string_view(&raw const input));
                let _escaped = rt::guard(&raw mut escaped);
                if StrContains(string::to_string_view(&raw const input), 0) {
                    Format_string_usize(
                        out,
                        &FormatSpecTemplate_524292_655355::new(c"std::string(\"%s\", %d)".as_ptr()),
                        &raw const escaped,
                        &string::size(v),
                    );
                } else {
                    Format_string(out, &FormatSpecTemplate_524292::new(c"\"%s\"".as_ptr()), &raw const escaped);
                }
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn PrintUserValue_vector_u8(self, v: *const vector_u8, out: FormatRawSink, mode: PrintMode) {
        match mode {
            print_mode::kHumanReadable => {
                Format(out, &FormatSpecTemplate::new(c"\"".as_ptr()));
                let mut i: i32 = 0;
                let mut begin_1 = vector_u8::begin_const(v);
                let end_1 = vector_u8::end_const(v);
                while !op_eq___wrap_iter_const_u8_ptr_ref(begin_1, end_1) {
                    let c = *begin_1.op_deref() as i8;
                    if isprint(c as i32) != 0 {
                        Format_i8(out, &FormatSpecTemplate_131067::new(c"%c".as_ptr()), &raw const c);
                    } else {
                        Format_i8(out, &FormatSpecTemplate_131067::new(c"\\%03o".as_ptr()), &raw const c);
                    }
                    i = i.wrapping_add(1);
                    if i >= Self::kMaxStringSize {
                        Format(out, &FormatSpecTemplate::new(c" ...".as_ptr()));
                        break;
                    }
                    __wrap_iter_const_u8_ptr::op_inc(&raw mut begin_1);
                }
                Format(out, &FormatSpecTemplate::new(c"\"".as_ptr()));
            }
            print_mode::kSourceCode => {
                // Make sure to properly C-escape strings when printing source code, and
                // explicitly construct a std::string of the right length if there is an
                // embedded NULL character.
                let mut input = rt::room!(string);
                string::ctor_const_u8_ptr_0(
                    &raw mut input,
                    vector_u8::data_const(v),
                    vector_u8::data_const(v).add(vector_u8::size(v)),
                    rt::zeroed!(allocator_i8),
                );
                let _input = rt::guard(&raw mut input);
                let mut escaped = rt::room!(string);
                CEscape(&raw mut escaped, string::to_string_view(&raw const input));
                let _escaped = rt::guard(&raw mut escaped);
                Format_string_usize(
                    out,
                    &FormatSpecTemplate_524292_655355::new(c"fuzztest::ToByteArray(std::string(\"%s\", %d))".as_ptr()),
                    &raw const escaped,
                    &vector_u8::size(v),
                );
            }
            _ => {}
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomPrinter {
    pub _empty: u8,
}

impl CustomPrinter {
    #[inline]
    pub unsafe fn PrintUserValue_DriverActionSpec_void(
        this: *mut Self,
        v: *const DriverActionSpec,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        if mode == print_mode::kHumanReadable {
            // Prefer AbslStringify, fall back on source code printer.
            Format_DriverActionSpec(out, &FormatSpecTemplate_524288::new(c"%v".as_ptr()), v);
        } else {
            // Prefer source code printer, fall back on AbslStringify.
            Format_DriverActionSpec(out, &FormatSpecTemplate_524288::new(c"%v".as_ptr()), v);
        }
    }

    #[inline]
    pub unsafe fn PrintUserValue_EdgeSpec_void(
        this: *mut Self,
        v: *const EdgeSpec,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        if mode == print_mode::kHumanReadable {
            // Prefer AbslStringify, fall back on source code printer.
            Format_EdgeSpec(out, &FormatSpecTemplate_524288::new(c"%v".as_ptr()), v);
        } else {
            // Prefer source code printer, fall back on AbslStringify.
            Format_EdgeSpec(out, &FormatSpecTemplate_524288::new(c"%v".as_ptr()), v);
        }
    }

    #[inline]
    pub unsafe fn PrintUserValue_ModuleGraphSpec_void(
        this: *mut Self,
        v: *const ModuleGraphSpec,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        if mode == print_mode::kHumanReadable {
            // Prefer AbslStringify, fall back on source code printer.
            Format_ModuleGraphSpec(out, &FormatSpecTemplate_524288::new(c"%v".as_ptr()), v);
        } else {
            // Prefer source code printer, fall back on AbslStringify.
            Format_ModuleGraphSpec(out, &FormatSpecTemplate_524288::new(c"%v".as_ptr()), v);
        }
    }

    #[inline]
    pub unsafe fn PrintUserValue_SourceModuleSpec_void(
        this: *mut Self,
        v: *const SourceModuleSpec,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        if mode == print_mode::kHumanReadable {
            // Prefer AbslStringify, fall back on source code printer.
            Format_SourceModuleSpec(out, &FormatSpecTemplate_524288::new(c"%v".as_ptr()), v);
        } else {
            // Prefer source code printer, fall back on AbslStringify.
            Format_SourceModuleSpec(out, &FormatSpecTemplate_524288::new(c"%v".as_ptr()), v);
        }
    }

    #[inline]
    pub unsafe fn PrintUserValue_StmtSpec_void(
        this: *mut Self,
        v: *const StmtSpec,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        if mode == print_mode::kHumanReadable {
            // Prefer AbslStringify, fall back on source code printer.
            Format_StmtSpec(out, &FormatSpecTemplate_524288::new(c"%v".as_ptr()), v);
        } else {
            // Prefer source code printer, fall back on AbslStringify.
            Format_StmtSpec(out, &FormatSpecTemplate_524288::new(c"%v".as_ptr()), v);
        }
    }

    #[inline]
    pub unsafe fn PrintUserValue_ThenExportSpec_void(
        this: *mut Self,
        v: *const ThenExportSpec,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        if mode == print_mode::kHumanReadable {
            // Prefer AbslStringify, fall back on source code printer.
            Format_ThenExportSpec(out, &FormatSpecTemplate_524288::new(c"%v".as_ptr()), v);
        } else {
            // Prefer source code printer, fall back on AbslStringify.
            Format_ThenExportSpec(out, &FormatSpecTemplate_524288::new(c"%v".as_ptr()), v);
        }
    }

    #[inline]
    pub unsafe fn PrintUserValue_Float32_void(this: *mut Self, v: *const Float32, out: FormatRawSink, mode: PrintMode) {
        if mode == print_mode::kHumanReadable {
            // Prefer AbslStringify, fall back on source code printer.
            Format_Float32(out, &FormatSpecTemplate_524288::new(c"%v".as_ptr()), v);
        } else {
            // Prefer source code printer, fall back on AbslStringify.
            Format_Float32(out, &FormatSpecTemplate_524288::new(c"%v".as_ptr()), v);
        }
    }

    #[inline]
    pub unsafe fn PrintUserValue_Simd128_void(this: *mut Self, v: *const Simd128, out: FormatRawSink, mode: PrintMode) {
        if mode == print_mode::kHumanReadable {
            // Prefer AbslStringify, fall back on source code printer.
            Format_Simd128(out, &FormatSpecTemplate_524288::new(c"%v".as_ptr()), v);
        } else {
            // Prefer source code printer, fall back on AbslStringify.
            Format_Simd128(out, &FormatSpecTemplate_524288::new(c"%v".as_ptr()), v);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_166f {
    pub domain: *const AggregateOfImpl_array_i32_4_0_8b08,
    pub inner: *const tuple_b616,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_fd57 {
    pub domain: *const AggregateOfImpl_array_u8_16_0_89f1,
    pub inner: *const tuple_InRangeImpl_u8_6429,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_22ca {
    pub domain: *const AggregateOfImpl_array_Simd128_2_fa4c,
    pub inner: *const tuple_Domain_Simd128_Domain_Simd128,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_a05a {
    pub domain: *const AggregateOfImpl_array_Simd128_3_fe02,
    pub inner: *const tuple_Domain_Simd128_7bfc,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_da80 {
    pub domain: *const AggregateOfImpl_array_Simd128_4_f915,
    pub inner: *const tuple_Domain_Simd128_4860,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_5e45 {
    pub domain: *const AggregateOfImpl_22b7,
    pub inner: *const tuple_8e48,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_14a4 {
    pub domain: *const AggregateOfImpl_a415,
    pub inner: *const tuple_632e,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_0f92 {
    pub domain: *const AggregateOfImpl_daa3,
    pub inner: *const tuple_4a47,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_d3af {
    pub domain: *const AggregateOfImpl_tuple_i32_0_InRangeImpl_i32,
    pub inner: *const tuple_InRangeImpl_i32,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_4fe4 {
    pub domain: *const AggregateOfImpl_0eec,
    pub inner: *const tuple_b07b,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_4957 {
    pub domain: *const AggregateOfImpl_0700,
    pub inner: *const tuple_4141,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_69c2 {
    pub domain: *const AggregateOfImpl_ef16,
    pub inner: *const tuple_b943,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_2f23 {
    pub domain: *const AggregateOfImpl_fd18,
    pub inner: *const tuple_a93c,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_3236 {
    pub domain: *const AggregateOfImpl_6a30,
    pub inner: *const tuple_8976,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_41fb {
    pub domain: *const AggregateOfImpl_tuple_string_0_cf4a,
    pub inner: *const tuple_ArbitraryImpl_string,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_bb20 {
    pub domain: *const AggregateOfImpl_tuple_string_0_4be0,
    pub inner: *const tuple_MapImpl_fn_Domain_Value,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_70d8 {
    pub domain: *const AggregateOfImpl_85b5,
    pub inner: *const tuple_43c3,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_3a62 {
    pub domain: *const AggregateOfImpl_0512,
    pub inner: *const tuple_96b6,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_bcc3 {
    pub domain: *const AggregateOfImpl_c116,
    pub inner: *const tuple_c189,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_d1b5 {
    pub domain: *const AggregateOfImpl_a0e1,
    pub inner: *const tuple_47a8,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_59c2 {
    pub domain: *const AggregateOfImpl_fdc7,
    pub inner: *const tuple_d730,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_0c9f {
    pub domain: *const AggregateOfImpl_501d,
    pub inner: *const tuple_38d3,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_9136 {
    pub domain: *const AggregateOfImpl_860a,
    pub inner: *const tuple_e0ae,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_4064 {
    pub domain: *const AggregateOfImpl_aa58,
    pub inner: *const tuple_243e,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_9d32 {
    pub domain: *const AggregateOfImpl_0be6,
    pub inner: *const tuple_f4d3,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_3863 {
    pub domain: *const AggregateOfImpl_DriverActionSpec_3f17,
    pub inner: *const tuple_3ebf,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_fe15 {
    pub domain: *const AggregateOfImpl_EdgeSpec_1_4dbe,
    pub inner: *const tuple_ArbitraryImpl_u8_f46a,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_9fb8 {
    pub domain: *const AggregateOfImpl_ModuleGraphSpec_b23a,
    pub inner: *const tuple_2094,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_f425 {
    pub domain: *const AggregateOfImpl_SourceModuleSpec_d111,
    pub inner: *const tuple_ead1,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_4cc5 {
    pub domain: *const AggregateOfImpl_StmtSpec_1_041e,
    pub inner: *const tuple_e635,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_19d5 {
    pub domain: *const AggregateOfImpl_ThenExportSpec_1_e32b,
    pub inner: *const tuple_59cb,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_4080 {
    pub domain: *const AggregateOfImpl_ArrayType_1_e6c3,
    pub inner: *const tuple_cfb6,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_2943 {
    pub domain: *const AggregateOfImpl_FieldType_1_661c,
    pub inner: *const tuple_71c3,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_6002 {
    pub domain: *const AggregateOfImpl_FunctionType_1_8b68,
    pub inner: *const tuple_6aaf,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_9e05 {
    pub domain: *const AggregateOfImpl_Module_1_7774,
    pub inner: *const tuple_a17c,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_8164 {
    pub domain: *const AggregateOfImpl_NumType_1_7ad2,
    pub inner: *const tuple_ElementOfImpl_ValueType,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_2f53 {
    pub domain: *const AggregateOfImpl_RecursionGroup_1_5817,
    pub inner: *const tuple_4e98,
    pub type_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_f465 {
    pub domain: *const AggregateOfImpl_StructType_1_323a,
    pub inner: *const tuple_c0c3,
    pub type_name: string_view,
}

impl AggregatePrinter_166f {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, v: *const array_i32_4, out: FormatRawSink, mode: PrintMode) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_16750(
                &mut AggregatePrinter_166f_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_fd57 {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, v: *const array_u8_16, out: FormatRawSink, mode: PrintMode) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_17f35(
                &mut AggregatePrinter_fd57_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_22ca {
    #[inline]
    pub unsafe fn PrintCorpusValue(
        this: *const Self,
        v: *const tuple_CopyableAny_CopyableAny,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_33488(
                &mut AggregatePrinter_22ca_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_a05a {
    #[inline]
    pub unsafe fn PrintCorpusValue(
        this: *const Self,
        v: *const tuple_CopyableAny_aefe,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_f19d3(
                &mut AggregatePrinter_a05a_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_da80 {
    #[inline]
    pub unsafe fn PrintCorpusValue(
        this: *const Self,
        v: *const tuple_CopyableAny_7dda,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_3b730(
                &mut AggregatePrinter_da80_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_5e45 {
    #[inline]
    pub unsafe fn PrintCorpusValue(
        this: *const Self,
        v: *const tuple_string_CopyableAny,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_040e3(
                &mut AggregatePrinter_5e45_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_14a4 {
    #[inline]
    pub unsafe fn PrintCorpusValue(
        this: *const Self,
        v: *const tuple_i32_i32_vector_u8_bool,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_a812a(
                &mut AggregatePrinter_14a4_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_0f92 {
    #[inline]
    pub unsafe fn PrintCorpusValue(
        this: *const Self,
        v: *const tuple_i32_i32_vector_u8,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_90642(
                &mut AggregatePrinter_0f92_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_d3af {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, v: *const tuple_i32, out: FormatRawSink, mode: PrintMode) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_b69be(
                &mut AggregatePrinter_d3af_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_4fe4 {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, v: *const tuple_8356, out: FormatRawSink, mode: PrintMode) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_cfe5f(
                &mut AggregatePrinter_4fe4_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_4957 {
    #[inline]
    pub unsafe fn PrintCorpusValue(
        this: *const Self,
        v: *const tuple_list_i32_list_i32,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_b0509(
                &mut AggregatePrinter_4957_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_69c2 {
    #[inline]
    pub unsafe fn PrintCorpusValue(
        this: *const Self,
        v: *const tuple_string_string,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_e0b3b(
                &mut AggregatePrinter_69c2_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_2f23 {
    #[inline]
    pub unsafe fn PrintCorpusValue(
        this: *const Self,
        v: *const tuple_ASTNode_CopyableAny_CopyableAny,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_0ed15(
                &mut AggregatePrinter_2f23_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_3236 {
    #[inline]
    pub unsafe fn PrintCorpusValue(
        this: *const Self,
        v: *const tuple_ASTNode_CopyableAny_CopyableAny,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_2408a(
                &mut AggregatePrinter_3236_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_41fb {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, v: *const tuple_string, out: FormatRawSink, mode: PrintMode) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_0d27e(
                &mut AggregatePrinter_41fb_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_bb20 {
    #[inline]
    pub unsafe fn PrintCorpusValue(
        this: *const Self,
        v: *const tuple_tuple_CopyableAny,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_5ef59(
                &mut AggregatePrinter_bb20_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_70d8 {
    #[inline]
    pub unsafe fn PrintCorpusValue(
        this: *const Self,
        v: *const tuple_vector_i32_i32,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_e9af7(
                &mut AggregatePrinter_70d8_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_3a62 {
    #[inline]
    pub unsafe fn PrintCorpusValue(
        this: *const Self,
        v: *const tuple_list_CopyableAny,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_bc599(
                &mut AggregatePrinter_3a62_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_bcc3 {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, v: *const tuple_59d1, out: FormatRawSink, mode: PrintMode) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_592f2(
                &mut AggregatePrinter_bcc3_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_d1b5 {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, v: *const tuple_292b, out: FormatRawSink, mode: PrintMode) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_983c3(
                &mut AggregatePrinter_d1b5_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_59c2 {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, v: *const tuple_b38f, out: FormatRawSink, mode: PrintMode) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_4c34b(
                &mut AggregatePrinter_59c2_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_0c9f {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, v: *const tuple_1705, out: FormatRawSink, mode: PrintMode) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_71184(
                &mut AggregatePrinter_0c9f_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_9136 {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, v: *const tuple_c20e, out: FormatRawSink, mode: PrintMode) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_1db6a(
                &mut AggregatePrinter_9136_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_4064 {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, v: *const tuple_8723, out: FormatRawSink, mode: PrintMode) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_8ff5b(
                &mut AggregatePrinter_4064_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_9d32 {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, v: *const tuple_5abf, out: FormatRawSink, mode: PrintMode) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_1877d(
                &mut AggregatePrinter_9d32_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_3863 {
    #[inline]
    pub unsafe fn PrintCorpusValue(
        this: *const Self,
        v: *const tuple_ElementOfImplCorpusType_u8,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        // Prefer the custom printer if there is one.
        CustomPrinter::PrintUserValue_DriverActionSpec_void(
            &mut CustomPrinter { _empty: 0 },
            &AggregateOfImpl_DriverActionSpec_3f17::GetValue((*this).domain, v),
            out,
            mode,
        );
    }
}

impl AggregatePrinter_fe15 {
    #[inline]
    pub unsafe fn PrintCorpusValue(
        this: *const Self,
        v: *const tuple_u8_ElementOfImplCorpusType,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        // Prefer the custom printer if there is one.
        CustomPrinter::PrintUserValue_EdgeSpec_void(
            &mut CustomPrinter { _empty: 0 },
            &AggregateOfImpl_EdgeSpec_1_4dbe::GetValue((*this).domain, v),
            out,
            mode,
        );
    }
}

impl AggregatePrinter_9fb8 {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, v: *const tuple_fff1, out: FormatRawSink, mode: PrintMode) {
        // Prefer the custom printer if there is one.
        {
            rt::temp!(t_1, ModuleGraphSpec);
            CustomPrinter::PrintUserValue_ModuleGraphSpec_void(
                &mut CustomPrinter { _empty: 0 },
                {
                    AggregateOfImpl_ModuleGraphSpec_b23a::GetValue(t_1.p(), (*this).domain, v);
                    t_1.live()
                },
                out,
                mode,
            );
        }
    }
}

impl AggregatePrinter_f425 {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, v: *const tuple_5bd2, out: FormatRawSink, mode: PrintMode) {
        // Prefer the custom printer if there is one.
        {
            rt::temp!(t_1, SourceModuleSpec);
            CustomPrinter::PrintUserValue_SourceModuleSpec_void(
                &mut CustomPrinter { _empty: 0 },
                {
                    AggregateOfImpl_SourceModuleSpec_d111::GetValue(t_1.p(), (*this).domain, v);
                    t_1.live()
                },
                out,
                mode,
            );
        }
    }
}

impl AggregatePrinter_4cc5 {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, v: *const tuple_59c5, out: FormatRawSink, mode: PrintMode) {
        // Prefer the custom printer if there is one.
        CustomPrinter::PrintUserValue_StmtSpec_void(
            &mut CustomPrinter { _empty: 0 },
            &AggregateOfImpl_StmtSpec_1_041e::GetValue((*this).domain, v),
            out,
            mode,
        );
    }
}

impl AggregatePrinter_19d5 {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, v: *const tuple_225c, out: FormatRawSink, mode: PrintMode) {
        // Prefer the custom printer if there is one.
        CustomPrinter::PrintUserValue_ThenExportSpec_void(
            &mut CustomPrinter { _empty: 0 },
            &AggregateOfImpl_ThenExportSpec_1_e32b::GetValue((*this).domain, v),
            out,
            mode,
        );
    }
}

impl AggregatePrinter_4080 {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, v: *const tuple_07ea, out: FormatRawSink, mode: PrintMode) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_db03d(
                &mut AggregatePrinter_4080_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_2943 {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, v: *const tuple_f893, out: FormatRawSink, mode: PrintMode) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_e3b11(
                &mut AggregatePrinter_2943_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_6002 {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, v: *const tuple_4b37, out: FormatRawSink, mode: PrintMode) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_1b2ca(
                &mut AggregatePrinter_6002_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_9e05 {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, v: *const tuple_44cc, out: FormatRawSink, mode: PrintMode) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_75141(
                &mut AggregatePrinter_9e05_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_8164 {
    #[inline]
    pub unsafe fn PrintCorpusValue(
        this: *const Self,
        v: *const tuple_ElementOfImplCorpusType,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_99327(
                &mut AggregatePrinter_8164_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_2f53 {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, v: *const tuple_7018, out: FormatRawSink, mode: PrintMode) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_53acd(
                &mut AggregatePrinter_2f53_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

impl AggregatePrinter_f465 {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, v: *const tuple_a178, out: FormatRawSink, mode: PrintMode) {
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const (*this).type_name);
        Self::PrintFormattedAggregateValue(
            this,
            v,
            out,
            mode,
            string_view { __data_: c"{".as_ptr(), __size_: 1 },
            string_view { __data_: c"}".as_ptr(), __size_: 1 },
            absl_FunctionRef_fn_60d35::absl_new_Lambda_void_Lambda_ref_111_c8590(
                &mut AggregatePrinter_f465_PrintCorpusValue_Lambda { _empty: 0 },
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_8164_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_da80_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_4957_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_22ca_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_70d8_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_4fe4_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_4080_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_a05a_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_f465_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_9136_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_9d32_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_0f92_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_2f23_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_bcc3_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_3236_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_5e45_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_3a62_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_9e05_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_59c2_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_d1b5_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_4064_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_bb20_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_d3af_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_14a4_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_fd57_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_69c2_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_6002_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_166f_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_41fb_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_2f53_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_2943_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_0c9f_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

impl AggregatePrinter_166f_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_fd57_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_22ca_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_a05a_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_da80_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_5e45_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_14a4_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_0f92_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_d3af_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_4fe4_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_4957_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_69c2_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_2f23_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_3236_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_41fb_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_bb20_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_70d8_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_3a62_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_bcc3_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_d1b5_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_59c2_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_0c9f_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_9136_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_4064_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_9d32_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_4080_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_2943_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_6002_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_9e05_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_8164_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_2f53_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_f465_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter_166f {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const array_i32_4,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_const_array_i32_4(v, integral_constant_i32_4 { _empty: 0 });
        let print_one = AggregatePrinter_166f_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_4_Lambda_Lambda_54_28277(AggregatePrinter_166f_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_fd57 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const array_u8_16,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_const_array_u8_16(v, integral_constant_i32_16 { _empty: 0 });
        let print_one = AggregatePrinter_fd57_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_16_Lambda_Lambda_54_ba4d8(AggregatePrinter_fd57_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_22ca {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_CopyableAny_CopyableAny,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_5f15(v, integral_constant_i32_2 { _empty: 0 });
        let print_one = AggregatePrinter_22ca_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_2_Lambda_Lambda_54_6b8f4(AggregatePrinter_22ca_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_a05a {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_CopyableAny_aefe,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_de46(v, integral_constant_i32_3 { _empty: 0 });
        let print_one = AggregatePrinter_a05a_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_3_Lambda_Lambda_54_58e74(AggregatePrinter_a05a_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_da80 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_CopyableAny_7dda,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_1db7(v, integral_constant_i32_4 { _empty: 0 });
        let print_one = AggregatePrinter_da80_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_4_Lambda_Lambda_54_71fb7(AggregatePrinter_da80_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_5e45 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_string_CopyableAny,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_const_tuple_string_CopyableAny(v, integral_constant_i32_2 { _empty: 0 });
        let print_one = AggregatePrinter_5e45_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_2_Lambda_Lambda_54_f815c(AggregatePrinter_5e45_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_14a4 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_i32_i32_vector_u8_bool,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_3ff1(v, integral_constant_i32_4 { _empty: 0 });
        let print_one = AggregatePrinter_14a4_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_4_Lambda_Lambda_54_05674(AggregatePrinter_14a4_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_0f92 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_i32_i32_vector_u8,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_const_tuple_i32_i32_vector_u8(v, integral_constant_i32_3 { _empty: 0 });
        let print_one = AggregatePrinter_0f92_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_3_Lambda_Lambda_54_ed90f(AggregatePrinter_0f92_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_d3af {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_i32,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_const_tuple_i32(v, integral_constant_i32_1 { _empty: 0 });
        let print_one = AggregatePrinter_d3af_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_1_Lambda_Lambda_54_da6aa(AggregatePrinter_d3af_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_4fe4 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_8356,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_b403(v, integral_constant_i32_4 { _empty: 0 });
        let print_one = AggregatePrinter_4fe4_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_4_Lambda_Lambda_54_b163f(AggregatePrinter_4fe4_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_4957 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_list_i32_list_i32,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_const_tuple_list_i32_list_i32(v, integral_constant_i32_2 { _empty: 0 });
        let print_one = AggregatePrinter_4957_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_2_Lambda_Lambda_54_428e9(AggregatePrinter_4957_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_69c2 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_string_string,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_const_tuple_string_string(v, integral_constant_i32_2 { _empty: 0 });
        let print_one = AggregatePrinter_69c2_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_2_Lambda_Lambda_54_70810(AggregatePrinter_69c2_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_2f23 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_ASTNode_CopyableAny_CopyableAny,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_b4d9(v, integral_constant_i32_3 { _empty: 0 });
        let print_one = AggregatePrinter_2f23_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_3_Lambda_Lambda_54_99374(AggregatePrinter_2f23_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_3236 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_ASTNode_CopyableAny_CopyableAny,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_b4d9(v, integral_constant_i32_3 { _empty: 0 });
        let print_one = AggregatePrinter_3236_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_3_Lambda_Lambda_54_21ec6(AggregatePrinter_3236_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_41fb {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_string,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_const_tuple_string(v, integral_constant_i32_1 { _empty: 0 });
        let print_one = AggregatePrinter_41fb_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_1_Lambda_Lambda_54_99b51(AggregatePrinter_41fb_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_bb20 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_tuple_CopyableAny,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_const_tuple_tuple_CopyableAny(v, integral_constant_i32_1 { _empty: 0 });
        let print_one = AggregatePrinter_bb20_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_1_Lambda_Lambda_54_2498b(AggregatePrinter_bb20_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_70d8 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_vector_i32_i32,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_const_tuple_vector_i32_i32(v, integral_constant_i32_2 { _empty: 0 });
        let print_one = AggregatePrinter_70d8_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_2_Lambda_Lambda_54_c3959(AggregatePrinter_70d8_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_3a62 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_list_CopyableAny,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_const_tuple_list_CopyableAny(v, integral_constant_i32_1 { _empty: 0 });
        let print_one = AggregatePrinter_3a62_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_1_Lambda_Lambda_54_95c57(AggregatePrinter_3a62_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_bcc3 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_59d1,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_3da8(v, integral_constant_i32_1 { _empty: 0 });
        let print_one = AggregatePrinter_bcc3_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_1_Lambda_Lambda_54_42244(AggregatePrinter_bcc3_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_d1b5 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_292b,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_462a(v, integral_constant_i32_4 { _empty: 0 });
        let print_one = AggregatePrinter_d1b5_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_4_Lambda_Lambda_54_11432(AggregatePrinter_d1b5_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_59c2 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_b38f,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_79c4(v, integral_constant_i32_3 { _empty: 0 });
        let print_one = AggregatePrinter_59c2_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_3_Lambda_Lambda_54_59c5d(AggregatePrinter_59c2_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_0c9f {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_1705,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_9543(v, integral_constant_i32_2 { _empty: 0 });
        let print_one = AggregatePrinter_0c9f_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_2_Lambda_Lambda_54_e250a(AggregatePrinter_0c9f_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_9136 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_c20e,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_28a3(v, integral_constant_i32_4 { _empty: 0 });
        let print_one = AggregatePrinter_9136_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_4_Lambda_Lambda_54_3e25a(AggregatePrinter_9136_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_4064 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_8723,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_6214(v, integral_constant_i32_12 { _empty: 0 });
        let print_one = AggregatePrinter_4064_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_12_Lambda_Lambda_54_0612b(AggregatePrinter_4064_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_9d32 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_5abf,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_1cae(v, integral_constant_i32_9 { _empty: 0 });
        let print_one = AggregatePrinter_9d32_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_9_Lambda_Lambda_54_aecd6(AggregatePrinter_9d32_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_3863 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_ElementOfImplCorpusType_u8,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_1716(v, integral_constant_i32_2 { _empty: 0 });
        let print_one = AggregatePrinter_3863_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_2_Lambda_Lambda_54_8746f(AggregatePrinter_3863_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_fe15 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_u8_ElementOfImplCorpusType,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_8be5(v, integral_constant_i32_2 { _empty: 0 });
        let print_one = AggregatePrinter_fe15_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_2_Lambda_Lambda_54_7dc60(AggregatePrinter_fe15_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_9fb8 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_fff1,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_ca09(v, integral_constant_i32_3 { _empty: 0 });
        let print_one = AggregatePrinter_9fb8_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_3_Lambda_Lambda_54_f17e2(AggregatePrinter_9fb8_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_f425 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_5bd2,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_3b7f(v, integral_constant_i32_5 { _empty: 0 });
        let print_one = AggregatePrinter_f425_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_5_Lambda_Lambda_54_7088a(AggregatePrinter_f425_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_4cc5 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_59c5,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_6684(v, integral_constant_i32_4 { _empty: 0 });
        let print_one = AggregatePrinter_4cc5_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_4_Lambda_Lambda_54_170cf(AggregatePrinter_4cc5_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_19d5 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_225c,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_2c45(v, integral_constant_i32_3 { _empty: 0 });
        let print_one = AggregatePrinter_19d5_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_3_Lambda_Lambda_54_5335d(AggregatePrinter_19d5_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_4080 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_07ea,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_6cc3(v, integral_constant_i32_1 { _empty: 0 });
        let print_one = AggregatePrinter_4080_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_1_Lambda_Lambda_54_e7d40(AggregatePrinter_4080_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_2943 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_f893,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_41e1(v, integral_constant_i32_2 { _empty: 0 });
        let print_one = AggregatePrinter_2943_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_2_Lambda_Lambda_54_28438(AggregatePrinter_2943_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_6002 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_4b37,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_ca0a(v, integral_constant_i32_2 { _empty: 0 });
        let print_one = AggregatePrinter_6002_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_2_Lambda_Lambda_54_d1b40(AggregatePrinter_6002_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_9e05 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_44cc,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_5f1f(v, integral_constant_i32_1 { _empty: 0 });
        let print_one = AggregatePrinter_9e05_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_1_Lambda_Lambda_54_53d59(AggregatePrinter_9e05_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_8164 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_ElementOfImplCorpusType,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_91da(v, integral_constant_i32_1 { _empty: 0 });
        let print_one = AggregatePrinter_8164_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_1_Lambda_Lambda_54_7184c(AggregatePrinter_8164_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_2f53 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_7018,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_caa6(v, integral_constant_i32_2 { _empty: 0 });
        let print_one = AggregatePrinter_2f53_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_2_Lambda_Lambda_54_cd6df(AggregatePrinter_2f53_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter_f465 {
    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_a178,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        let mut bound = BindAggregate_b5f2(v, integral_constant_i32_1 { _empty: 0 });
        let print_one = AggregatePrinter_f465_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const prefix);
        internal_ApplyIndex_1_Lambda_Lambda_54_c71e1(AggregatePrinter_f465_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s".as_ptr()), &raw const suffix);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_da80_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_da80,
    pub bound: *mut tuple_CopyableAny_ref_6307,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_166f_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_166f,
    pub bound: *mut __Cr_tuple_i32_ref_i32_ref_i32_ref_i32_ref_6d381,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_0c9f_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_0c9f,
    pub bound: *mut tuple_e073,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_bb20_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_bb20,
    pub bound: *mut __Cr_tuple_tuple_CopyableAny_ref_ce4f7,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_fe15_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_fe15,
    pub bound: *mut tuple_u8_ref_a264,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_2f23_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_2f23,
    pub bound: *mut tuple_ASTNode_ref_5ca4,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_2f53_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_2f53,
    pub bound: *mut tuple_5667,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_6002_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_6002,
    pub bound: *mut tuple_434a,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_4fe4_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_4fe4,
    pub bound: *mut tuple_a185,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_4957_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_4957,
    pub bound: *mut __Cr_tuple_list_i32_ref_list_i32_ref_8ee58,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_d1b5_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_d1b5,
    pub bound: *mut tuple_96c9,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_41fb_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_41fb,
    pub bound: *mut __Cr_tuple_string_ref_3e9f0,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_3a62_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_3a62,
    pub bound: *mut __Cr_tuple_list_CopyableAny_ref_2e35e,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_9fb8_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_9fb8,
    pub bound: *mut tuple_8727,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_14a4_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_14a4,
    pub bound: *mut tuple_i32_ref_i32_ref_a331,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_bcc3_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_bcc3,
    pub bound: *mut tuple_ff2a,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_9e05_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_9e05,
    pub bound: *mut tuple_87ec,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_70d8_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_70d8,
    pub bound: *mut __Cr_tuple_vector_i32_ref_i32_ref_ba3ab,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_f425_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_f425,
    pub bound: *mut tuple_ff39,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_2943_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_2943,
    pub bound: *mut tuple_99fd,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_4080_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_4080,
    pub bound: *mut tuple_e5b3,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_f465_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_f465,
    pub bound: *mut tuple_60c5,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_9136_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_9136,
    pub bound: *mut tuple_6910,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_22ca_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_22ca,
    pub bound: *mut __Cr_tuple_CopyableAny_ref_CopyableAny_ref_72806,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_69c2_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_69c2,
    pub bound: *mut __Cr_tuple_string_ref_string_ref_63dea,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_3236_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_3236,
    pub bound: *mut tuple_ASTNode_ref_5ca4,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_59c2_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_59c2,
    pub bound: *mut tuple_a943,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_3863_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_3863,
    pub bound: *mut tuple_0a34,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_19d5_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_19d5,
    pub bound: *mut tuple_e6c2,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_d3af_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_d3af,
    pub bound: *mut __Cr_tuple_i32_ref_42602,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_4cc5_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_4cc5,
    pub bound: *mut tuple_b0ae,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_4064_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_4064,
    pub bound: *mut tuple_64ec,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_fd57_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_fd57,
    pub bound: *mut tuple_u8_ref_u8_ref_4417,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_a05a_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_a05a,
    pub bound: *mut tuple_CopyableAny_ref_c39a,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_0f92_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_0f92,
    pub bound: *mut __Cr_tuple_i32_ref_i32_ref_vector_u8_ref_78261,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_8164_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_8164,
    pub bound: *mut __Cr_tuple_ElementOfImplCorpusType_ref_997ef,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_9d32_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_9d32,
    pub bound: *mut tuple_17fb,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_5e45_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_5e45,
    pub bound: *mut __Cr_tuple_string_ref_CopyableAny_ref_92b4e,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut absl_FunctionRef_fn_60d35,
    pub out: *mut FormatRawSink,
}

impl AggregatePrinter_166f_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ArbitraryImpl_i32(
            get_0_552d((*(*this).this_).inner),
            *get_0_i32_ref_058d((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ArbitraryImpl_i32(
            get_1_2c28((*(*this).this_).inner),
            *get_1_i32_ref_6760((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ArbitraryImpl_i32(
            get_2_fe01((*(*this).this_).inner),
            *get_2_i32_ref_1849((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ArbitraryImpl_i32(
            get_3_ed03((*(*this).this_).inner),
            *get_3_i32_ref_9aa9((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_fd57_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_InRangeImpl_u8(
            get_0_InRangeImpl_u8_5ee8((*(*this).this_).inner),
            *get_0_u8_ref_u8_ref_6594((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_10(this: *const Self, I: integral_constant_usize_10) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_InRangeImpl_u8(
            get_10_d54d((*(*this).this_).inner),
            *get_10_u8_ref_u8_ref_7aca((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_11(this: *const Self, I: integral_constant_usize_11) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_InRangeImpl_u8(
            get_11_d33e((*(*this).this_).inner),
            *get_11_u8_ref_u8_ref_5b2b((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_12(this: *const Self, I: integral_constant_usize_12) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_InRangeImpl_u8(
            get_12_83e4((*(*this).this_).inner),
            *get_12_u8_ref_u8_ref_8123((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_13(this: *const Self, I: integral_constant_usize_13) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_InRangeImpl_u8(
            get_13_ee83((*(*this).this_).inner),
            *get_13_u8_ref_u8_ref_9dfa((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_14(this: *const Self, I: integral_constant_usize_14) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_InRangeImpl_u8(
            get_14_206e((*(*this).this_).inner),
            *get_14_u8_ref_u8_ref_f21f((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_15(this: *const Self, I: integral_constant_usize_15) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_InRangeImpl_u8(
            get_15_edc9((*(*this).this_).inner),
            *get_15_u8_ref_u8_ref_989d((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_InRangeImpl_u8(
            get_1_InRangeImpl_u8_2f51((*(*this).this_).inner),
            *get_1_u8_ref_u8_ref_3297((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_InRangeImpl_u8(
            get_2_InRangeImpl_u8_a0e7((*(*this).this_).inner),
            *get_2_u8_ref_u8_ref_1949((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_InRangeImpl_u8(
            get_3_InRangeImpl_u8_5c4f((*(*this).this_).inner),
            *get_3_u8_ref_u8_ref_9b2b((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_4(this: *const Self, I: integral_constant_usize_4) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_InRangeImpl_u8(
            get_4_InRangeImpl_u8_9efe((*(*this).this_).inner),
            *get_4_u8_ref_u8_ref_aa9f((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_5(this: *const Self, I: integral_constant_usize_5) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_InRangeImpl_u8(
            get_5_InRangeImpl_u8_04d3((*(*this).this_).inner),
            *get_5_u8_ref_u8_ref_91b5((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_6(this: *const Self, I: integral_constant_usize_6) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_InRangeImpl_u8(
            get_6_InRangeImpl_u8_41b1((*(*this).this_).inner),
            *get_6_u8_ref_u8_ref_35fa((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_7(this: *const Self, I: integral_constant_usize_7) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_InRangeImpl_u8(
            get_7_InRangeImpl_u8_66f1((*(*this).this_).inner),
            *get_7_u8_ref_u8_ref_e33a((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_8(this: *const Self, I: integral_constant_usize_8) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_InRangeImpl_u8(
            get_8_InRangeImpl_u8_3f14((*(*this).this_).inner),
            *get_8_u8_ref_u8_ref_bbf3((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_9(this: *const Self, I: integral_constant_usize_9) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_InRangeImpl_u8(
            get_9_InRangeImpl_u8_d66d((*(*this).this_).inner),
            *get_9_u8_ref_u8_ref_a742((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_22ca_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_Domain_Simd128(
            get_0_Domain_Simd128_Domain_Simd128_1094((*(*this).this_).inner),
            get_0_6229((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_Domain_Simd128(
            get_1_Domain_Simd128_Domain_Simd128_1094((*(*this).this_).inner),
            get_1_7125((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_a05a_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_Domain_Simd128(
            get_0_Domain_Simd128_1487((*(*this).this_).inner),
            get_0_2787((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_Domain_Simd128(
            get_1_Domain_Simd128_a72e((*(*this).this_).inner),
            get_1_4349((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_Domain_Simd128(
            get_2_Domain_Simd128_d6ff((*(*this).this_).inner),
            get_2_6d08((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_da80_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_Domain_Simd128(
            get_0_Domain_Simd128_d622((*(*this).this_).inner),
            get_0_8acb((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_Domain_Simd128(
            get_1_Domain_Simd128_03b1((*(*this).this_).inner),
            get_1_72c3((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_Domain_Simd128(
            get_2_Domain_Simd128_1e1c((*(*this).this_).inner),
            get_2_445c((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_Domain_Simd128(
            get_3_Domain_Simd128_d13d((*(*this).this_).inner),
            get_3_4b95((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_5e45_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ArbitraryImpl_string(
            get_0_8a2e((*(*this).this_).inner),
            __Cr_get_0_string_ref_CopyableAny_ref_tuple_string_ref_CopyableAny_ref_ref_1086_41b69((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_Domain_Value(
            get_1_898d((*(*this).this_).inner),
            __Cr_get_1_string_ref_CopyableAny_ref_tuple_string_ref_CopyableAny_ref_ref_1086_f876a((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_14a4_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ArbitraryImpl_i32(
            get_0_9988((*(*this).this_).inner),
            *get_0_i32_ref_effb((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ArbitraryImpl_i32(
            get_1_89ca((*(*this).this_).inner),
            *get_1_i32_ref_42b9((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_e095(
            get_2_2a77((*(*this).this_).inner),
            get_2_i32_ref_0384((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ArbitraryImpl_bool(
            get_3_732f((*(*this).this_).inner),
            *get_3_i32_ref_10d7((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_0f92_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ArbitraryImpl_i32(
            get_0_35c1((*(*this).this_).inner),
            *__Cr_get_0_i32_ref_i32_ref_vector_u8_ref_tuple_i32_ref_i32_ref_vector_u8_ref_ref_1086_1d839((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ArbitraryImpl_i32(
            get_1_69d9((*(*this).this_).inner),
            *__Cr_get_1_i32_ref_i32_ref_vector_u8_ref_tuple_i32_ref_i32_ref_vector_u8_ref_ref_1086_0c06c((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_e095(
            get_2_f5fe((*(*this).this_).inner),
            __Cr_get_2_i32_ref_i32_ref_vector_u8_ref_tuple_i32_ref_i32_ref_vector_u8_ref_ref_1086_5127e((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_d3af_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_InRangeImpl_i32(
            get_0_InRangeImpl_i32_1094((*(*this).this_).inner),
            *__Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_4fe4_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_d381(
            get_0_5d6d((*(*this).this_).inner),
            get_0_1f47((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_Domain_FuzzExtMulPairwiseTree(
            get_1_6af0((*(*this).this_).inner),
            get_1_525c((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_InRangeImpl_i32(
            get_2_a94e((*(*this).this_).inner),
            *get_2_41c7_tuple_a185_ref((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ArbitraryImpl_bool(
            get_3_2d1d((*(*this).this_).inner),
            *get_3_038d((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_4957_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_e06d(
            get_0_5284((*(*this).this_).inner),
            __Cr_get_0_list_i32_ref_list_i32_ref_tuple_list_i32_ref_list_i32_ref_ref_1086_075d7((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_e06d(
            get_1_c1e8((*(*this).this_).inner),
            __Cr_get_1_list_i32_ref_list_i32_ref_tuple_list_i32_ref_list_i32_ref_ref_1086_3b002((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_69c2_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_2e3b(
            get_0_d3c2((*(*this).this_).inner),
            __Cr_get_0_string_ref_string_ref_tuple_string_ref_string_ref_ref_1086_41930((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_2e3b(
            get_1_1e28((*(*this).this_).inner),
            __Cr_get_1_string_ref_string_ref_tuple_string_ref_string_ref_ref_1086_43507((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_2f23_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_InGrammarImpl_PatternNode(
            get_0_7066((*(*this).this_).inner),
            get_0_ASTNode_ref_920a((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_Domain_Flags(
            get_1_bdd0((*(*this).this_).inner),
            get_1_ASTNode_ref_0b53((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_Domain_vector_u8(
            get_2_0859((*(*this).this_).inner),
            get_2_ASTNode_ref_8005((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_3236_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_InGrammarImpl_PatternNode(
            get_0_bea3((*(*this).this_).inner),
            get_0_ASTNode_ref_920a((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_Domain_Flags(
            get_1_61b6((*(*this).this_).inner),
            get_1_ASTNode_ref_0b53((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_Domain_vector_u16(
            get_2_9ead((*(*this).this_).inner),
            get_2_ASTNode_ref_8005((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_41fb_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ArbitraryImpl_string(
            get_0_ArbitraryImpl_string_1094((*(*this).this_).inner),
            __Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_bb20_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_MapImpl_fn_Domain_Value(
            get_0_MapImpl_fn_Domain_Value_1094((*(*this).this_).inner),
            __Cr_get_0_tuple_CopyableAny_ref_tuple_tuple_CopyableAny_ref_ref_1086_29e62((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_70d8_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_d554(
            get_0_6eb7((*(*this).this_).inner),
            __Cr_get_0_vector_i32_ref_i32_ref_tuple_vector_i32_ref_i32_ref_ref_1086_f75dc((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_InRangeImpl_i32(
            get_1_3e2a((*(*this).this_).inner),
            *__Cr_get_1_vector_i32_ref_i32_ref_tuple_vector_i32_ref_i32_ref_ref_1086_385e7((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_3a62_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_3464(
            get_0_53bc((*(*this).this_).inner),
            __Cr_get_0_list_CopyableAny_ref_tuple_list_CopyableAny_ref_ref_1086_5119d((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_bcc3_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_fafb(
            get_0_5251((*(*this).this_).inner),
            get_0_3a48((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_d1b5_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ElementOfImpl_WasmOpcode(
            get_0_4cb4((*(*this).this_).inner),
            *get_0_26ed((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_0881(
            get_1_20a1((*(*this).this_).inner),
            get_1_cd7b((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_InRangeImpl_i32(
            get_2_4561((*(*this).this_).inner),
            *get_2_99ba((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ArbitraryImpl_bool(
            get_3_ae0a((*(*this).this_).inner),
            *get_3_5757((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_59c2_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ElementOfImpl_WasmOpcode(
            get_0_b09e((*(*this).this_).inner),
            *get_0_3726((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_Domain_Float32(
            get_1_61c8((*(*this).this_).inner),
            get_1_ffe4((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_Domain_Float32(
            get_2_d332((*(*this).this_).inner),
            get_2_833a((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_0c9f_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ElementOfImpl_WasmOpcode(
            get_0_61f6((*(*this).this_).inner),
            *get_0_4881((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_Domain_Float32(
            get_1_2199((*(*this).this_).inner),
            get_1_f3b4((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_9136_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ElementOfImpl_WasmOpcode(
            get_0_df2e((*(*this).this_).inner),
            *get_0_4df8((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ElementOfImpl_WasmOpcode(
            get_1_e1f2((*(*this).this_).inner),
            *get_1_900e((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_Domain_Simd128(
            get_2_0b3f((*(*this).this_).inner),
            get_2_4c60((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_FilterImpl_vector_FuzzBinopOp(
            get_3_c99d((*(*this).this_).inner),
            get_3_8c42((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_4064_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ElementOfImpl_WasmOpcode(
            get_0_0af7((*(*this).this_).inner),
            *get_0_c459((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_10(this: *const Self, I: integral_constant_usize_10) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_InRangeImpl_i32(
            get_10_d6cb((*(*this).this_).inner),
            *get_10_1421((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_11(this: *const Self, I: integral_constant_usize_11) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ArbitraryImpl_bool(
            get_11_334e((*(*this).this_).inner),
            *get_11_25e5((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ElementOfImpl_WasmOpcode(
            get_1_9afa((*(*this).this_).inner),
            *get_1_9340((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ElementOfImpl_WasmOpcode(
            get_2_1312((*(*this).this_).inner),
            *get_2_37e9((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_d381(
            get_3_aaa3((*(*this).this_).inner),
            get_3_f6e1((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_4(this: *const Self, I: integral_constant_usize_4) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_4ae1(
            get_4_831a((*(*this).this_).inner),
            get_4_6de1((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_5(this: *const Self, I: integral_constant_usize_5) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_4ae1(
            get_5_82a9((*(*this).this_).inner),
            get_5_8dce((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_6(this: *const Self, I: integral_constant_usize_6) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_4ae1(
            get_6_9ded((*(*this).this_).inner),
            get_6_76f6((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_7(this: *const Self, I: integral_constant_usize_7) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_4ae1(
            get_7_7e39((*(*this).this_).inner),
            get_7_8c5e((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_8(this: *const Self, I: integral_constant_usize_8) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_4ae1(
            get_8_9065((*(*this).this_).inner),
            get_8_0c45((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_9(this: *const Self, I: integral_constant_usize_9) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_4ae1(
            get_9_81a5((*(*this).this_).inner),
            get_9_711f((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_9d32_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ElementOfImpl_WasmOpcode(
            get_0_9799((*(*this).this_).inner),
            *get_0_ba62((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ElementOfImpl_WasmOpcode(
            get_1_b573((*(*this).this_).inner),
            *get_1_d30e((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ElementOfImpl_WasmOpcode(
            get_2_e3c6((*(*this).this_).inner),
            *get_2_636b((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ElementOfImpl_WasmOpcode(
            get_3_3721((*(*this).this_).inner),
            *get_3_13a4((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_4(this: *const Self, I: integral_constant_usize_4) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_98cb(
            get_4_4b1b((*(*this).this_).inner),
            get_4_6cfb((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_5(this: *const Self, I: integral_constant_usize_5) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_95aa(
            get_5_81ba((*(*this).this_).inner),
            get_5_eddc((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_6(this: *const Self, I: integral_constant_usize_6) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_InRangeImpl_u8(
            get_6_fc7d((*(*this).this_).inner),
            *get_6_e810((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_7(this: *const Self, I: integral_constant_usize_7) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_InRangeImpl_i32(
            get_7_fa9e((*(*this).this_).inner),
            *get_7_14d4((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_8(this: *const Self, I: integral_constant_usize_8) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ArbitraryImpl_bool(
            get_8_a351((*(*this).this_).inner),
            *get_8_760e((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_3863_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ElementOfImpl_DriverActionKind(
            get_0_b095((*(*this).this_).inner),
            *get_0_2497((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ArbitraryImpl_u8(
            get_1_0723((*(*this).this_).inner),
            *get_1_a96b((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_fe15_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ArbitraryImpl_u8(
            get_0_50cd((*(*this).this_).inner),
            *get_0_u8_ref_3691((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ElementOfImpl_EdgeKind(
            get_1_c00a((*(*this).this_).inner),
            *get_1_u8_ref_4756((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_9fb8_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_b673(
            get_0_ee87((*(*this).this_).inner),
            get_0_4872((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_7ff8(
            get_1_b668((*(*this).this_).inner),
            get_1_d745((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_1fe6(
            get_2_a6d9((*(*this).this_).inner),
            get_2_cae7((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_f425_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_aa23(
            get_0_25bd((*(*this).this_).inner),
            get_0_d864((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ElementOfImpl_DefaultExportKind(
            get_1_19e0((*(*this).this_).inner),
            *get_1_91c4((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_InRangeImpl_u8(
            get_2_39d7((*(*this).this_).inner),
            *get_2_1403((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_d939(
            get_3_a970((*(*this).this_).inner),
            get_3_845a((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_4(this: *const Self, I: integral_constant_usize_4) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_f392(
            get_4_285a((*(*this).this_).inner),
            get_4_5a17((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_4cc5_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ElementOfImpl_WrapperKind(
            get_0_f8ac((*(*this).this_).inner),
            *get_0_e5a1((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ElementOfImpl_OpKind(
            get_1_3fad((*(*this).this_).inner),
            *get_1_d641((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ElementOfImpl_OpKind(
            get_2_c3a2((*(*this).this_).inner),
            *get_2_c1b9((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ArbitraryImpl_u8(
            get_3_c155((*(*this).this_).inner),
            *get_3_c562((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_19d5_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ElementOfImpl_ThenSettleKind(
            get_0_53f6((*(*this).this_).inner),
            *get_0_5536((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ElementOfImpl_OpKind(
            get_1_6bed((*(*this).this_).inner),
            *get_1_0ff8((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ArbitraryImpl_u8(
            get_2_7695((*(*this).this_).inner),
            *get_2_7c18((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_4080_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_2363(
            get_0_b7ff((*(*this).this_).inner),
            get_0_e863((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_2943_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_63d7(
            get_0_b11b((*(*this).this_).inner),
            get_0_4779((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ArbitraryImpl_bool(
            get_1_ee9c((*(*this).this_).inner),
            *get_1_d24e((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_6002_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_727d(
            get_0_6e4e((*(*this).this_).inner),
            get_0_32ef((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_727d(
            get_1_449c((*(*this).this_).inner),
            get_1_cfd4((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_9e05_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_80eb(
            get_0_ad42((*(*this).this_).inner),
            get_0_5627((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_8164_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ElementOfImpl_ValueType(
            get_0_ElementOfImpl_ValueType_1094((*(*this).this_).inner),
            *__Cr_get_0_ElementOfImplCorpusType_ref_tuple_ElementOfImplCorpusType_ref_ref_1086_fc2ce((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_2f53_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_1cfb(
            get_0_f986((*(*this).this_).inner),
            get_0_afc7((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_ElementOfImpl_bool(
            get_1_899d((*(*this).this_).inner),
            *get_1_185f((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

impl AggregatePrinter_f465_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let mut str_out = rt::room!(string);
        string::ctor(&raw mut str_out);
        let _str_out = rt::guard(&raw mut str_out);
        PrintValue_c7f8(
            get_0_e185((*(*this).this_).inner),
            get_0_87c1((*this).bound),
            FormatRawSink::new_string_void(&raw mut str_out),
            *(*this).mode,
        );
        let a_1 = *(*this).out;
        let a_2 = string::to_string_view(&raw const str_out);
        (*(*this).element_formatter).call(a_1, I.to_usize(), a_2);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_2f53_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_2f53_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_bb20_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_bb20_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_166f_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_166f_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_bcc3_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_bcc3_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_59c2_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_59c2_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_41fb_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_41fb_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_9fb8_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_9fb8_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_9d32_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_9d32_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_9136_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_9136_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_a05a_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_a05a_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_70d8_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_70d8_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_3236_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_3236_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_3863_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_3863_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_0f92_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_0f92_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_f465_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_f465_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_da80_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_da80_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_9e05_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_9e05_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_4064_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_4064_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_69c2_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_69c2_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_0c9f_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_0c9f_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_d3af_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_d3af_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_6002_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_6002_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_d1b5_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_d1b5_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_2f23_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_2f23_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_22ca_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_22ca_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_4957_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_4957_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_5e45_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_5e45_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_3a62_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_3a62_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_8164_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_8164_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_f425_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_f425_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_4cc5_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_4cc5_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_19d5_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_19d5_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_2943_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_2943_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_14a4_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_14a4_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_4080_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_4080_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_fe15_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_fe15_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_4fe4_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_4fe4_PrintFormattedAggregateValue_Lambda_339,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_fd57_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_fd57_PrintFormattedAggregateValue_Lambda_339,
}

impl AggregatePrinter_166f_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_6804(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
        Is_4: integral_constant_usize_3,
    ) {
        AggregatePrinter_166f_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AggregatePrinter_166f_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AggregatePrinter_166f_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
        AggregatePrinter_166f_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_3(
            (*this).print_one,
            Is_4,
        );
    }
}

impl AggregatePrinter_fd57_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_c490(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
        Is_4: integral_constant_usize_3,
        Is_5: integral_constant_usize_4,
        Is_6: integral_constant_usize_5,
        Is_7: integral_constant_usize_6,
        Is_8: integral_constant_usize_7,
        Is_9: integral_constant_usize_8,
        Is_10: integral_constant_usize_9,
        Is_11: integral_constant_usize_10,
        Is_12: integral_constant_usize_11,
        Is_13: integral_constant_usize_12,
        Is_14: integral_constant_usize_13,
        Is_15: integral_constant_usize_14,
        Is_16: integral_constant_usize_15,
    ) {
        AggregatePrinter_fd57_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AggregatePrinter_fd57_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AggregatePrinter_fd57_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
        AggregatePrinter_fd57_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_3(
            (*this).print_one,
            Is_4,
        );
        AggregatePrinter_fd57_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_4(
            (*this).print_one,
            Is_5,
        );
        AggregatePrinter_fd57_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_5(
            (*this).print_one,
            Is_6,
        );
        AggregatePrinter_fd57_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_6(
            (*this).print_one,
            Is_7,
        );
        AggregatePrinter_fd57_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_7(
            (*this).print_one,
            Is_8,
        );
        AggregatePrinter_fd57_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_8(
            (*this).print_one,
            Is_9,
        );
        AggregatePrinter_fd57_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_9(
            (*this).print_one,
            Is_10,
        );
        AggregatePrinter_fd57_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_10(
            (*this).print_one,
            Is_11,
        );
        AggregatePrinter_fd57_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_11(
            (*this).print_one,
            Is_12,
        );
        AggregatePrinter_fd57_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_12(
            (*this).print_one,
            Is_13,
        );
        AggregatePrinter_fd57_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_13(
            (*this).print_one,
            Is_14,
        );
        AggregatePrinter_fd57_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_14(
            (*this).print_one,
            Is_15,
        );
        AggregatePrinter_fd57_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_15(
            (*this).print_one,
            Is_16,
        );
    }
}

impl AggregatePrinter_22ca_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_481a(this: *const Self, Is: integral_constant_usize_0, Is_2: integral_constant_usize_1) {
        AggregatePrinter_22ca_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AggregatePrinter_22ca_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
    }
}

impl AggregatePrinter_a05a_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_ce05(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
    ) {
        AggregatePrinter_a05a_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AggregatePrinter_a05a_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AggregatePrinter_a05a_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
    }
}

impl AggregatePrinter_da80_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_535e(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
        Is_4: integral_constant_usize_3,
    ) {
        AggregatePrinter_da80_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AggregatePrinter_da80_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AggregatePrinter_da80_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
        AggregatePrinter_da80_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_3(
            (*this).print_one,
            Is_4,
        );
    }
}

impl AggregatePrinter_5e45_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_1b76(this: *const Self, Is: integral_constant_usize_0, Is_2: integral_constant_usize_1) {
        AggregatePrinter_5e45_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AggregatePrinter_5e45_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
    }
}

impl AggregatePrinter_14a4_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_a6b9(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
        Is_4: integral_constant_usize_3,
    ) {
        AggregatePrinter_14a4_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AggregatePrinter_14a4_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AggregatePrinter_14a4_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
        AggregatePrinter_14a4_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_3(
            (*this).print_one,
            Is_4,
        );
    }
}

impl AggregatePrinter_0f92_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_9368(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
    ) {
        AggregatePrinter_0f92_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AggregatePrinter_0f92_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AggregatePrinter_0f92_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
    }
}

impl AggregatePrinter_d3af_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        AggregatePrinter_d3af_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
    }
}

impl AggregatePrinter_4fe4_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_47f8(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
        Is_4: integral_constant_usize_3,
    ) {
        AggregatePrinter_4fe4_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AggregatePrinter_4fe4_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AggregatePrinter_4fe4_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
        AggregatePrinter_4fe4_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_3(
            (*this).print_one,
            Is_4,
        );
    }
}

impl AggregatePrinter_4957_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_a116(this: *const Self, Is: integral_constant_usize_0, Is_2: integral_constant_usize_1) {
        AggregatePrinter_4957_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AggregatePrinter_4957_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
    }
}

impl AggregatePrinter_69c2_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_9a92(this: *const Self, Is: integral_constant_usize_0, Is_2: integral_constant_usize_1) {
        AggregatePrinter_69c2_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AggregatePrinter_69c2_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
    }
}

impl AggregatePrinter_2f23_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_1c44(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
    ) {
        AggregatePrinter_2f23_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AggregatePrinter_2f23_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AggregatePrinter_2f23_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
    }
}

impl AggregatePrinter_3236_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_2fee(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
    ) {
        AggregatePrinter_3236_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AggregatePrinter_3236_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AggregatePrinter_3236_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
    }
}

impl AggregatePrinter_41fb_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        AggregatePrinter_41fb_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
    }
}

impl AggregatePrinter_bb20_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        AggregatePrinter_bb20_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
    }
}

impl AggregatePrinter_70d8_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_7468(this: *const Self, Is: integral_constant_usize_0, Is_2: integral_constant_usize_1) {
        AggregatePrinter_70d8_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AggregatePrinter_70d8_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
    }
}

impl AggregatePrinter_3a62_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        AggregatePrinter_3a62_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
    }
}

impl AggregatePrinter_bcc3_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        AggregatePrinter_bcc3_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
    }
}

impl AggregatePrinter_d1b5_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_a912(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
        Is_4: integral_constant_usize_3,
    ) {
        AggregatePrinter_d1b5_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AggregatePrinter_d1b5_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AggregatePrinter_d1b5_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
        AggregatePrinter_d1b5_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_3(
            (*this).print_one,
            Is_4,
        );
    }
}

impl AggregatePrinter_59c2_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_d70c(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
    ) {
        AggregatePrinter_59c2_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AggregatePrinter_59c2_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AggregatePrinter_59c2_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
    }
}

impl AggregatePrinter_0c9f_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_05ab(this: *const Self, Is: integral_constant_usize_0, Is_2: integral_constant_usize_1) {
        AggregatePrinter_0c9f_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AggregatePrinter_0c9f_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
    }
}

impl AggregatePrinter_9136_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_40a4(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
        Is_4: integral_constant_usize_3,
    ) {
        AggregatePrinter_9136_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AggregatePrinter_9136_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AggregatePrinter_9136_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
        AggregatePrinter_9136_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_3(
            (*this).print_one,
            Is_4,
        );
    }
}

impl AggregatePrinter_4064_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_f180(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
        Is_4: integral_constant_usize_3,
        Is_5: integral_constant_usize_4,
        Is_6: integral_constant_usize_5,
        Is_7: integral_constant_usize_6,
        Is_8: integral_constant_usize_7,
        Is_9: integral_constant_usize_8,
        Is_10: integral_constant_usize_9,
        Is_11: integral_constant_usize_10,
        Is_12: integral_constant_usize_11,
    ) {
        AggregatePrinter_4064_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AggregatePrinter_4064_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AggregatePrinter_4064_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
        AggregatePrinter_4064_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_3(
            (*this).print_one,
            Is_4,
        );
        AggregatePrinter_4064_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_4(
            (*this).print_one,
            Is_5,
        );
        AggregatePrinter_4064_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_5(
            (*this).print_one,
            Is_6,
        );
        AggregatePrinter_4064_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_6(
            (*this).print_one,
            Is_7,
        );
        AggregatePrinter_4064_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_7(
            (*this).print_one,
            Is_8,
        );
        AggregatePrinter_4064_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_8(
            (*this).print_one,
            Is_9,
        );
        AggregatePrinter_4064_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_9(
            (*this).print_one,
            Is_10,
        );
        AggregatePrinter_4064_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_10(
            (*this).print_one,
            Is_11,
        );
        AggregatePrinter_4064_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_11(
            (*this).print_one,
            Is_12,
        );
    }
}

impl AggregatePrinter_9d32_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_49bc(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
        Is_4: integral_constant_usize_3,
        Is_5: integral_constant_usize_4,
        Is_6: integral_constant_usize_5,
        Is_7: integral_constant_usize_6,
        Is_8: integral_constant_usize_7,
        Is_9: integral_constant_usize_8,
    ) {
        AggregatePrinter_9d32_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AggregatePrinter_9d32_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AggregatePrinter_9d32_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
        AggregatePrinter_9d32_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_3(
            (*this).print_one,
            Is_4,
        );
        AggregatePrinter_9d32_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_4(
            (*this).print_one,
            Is_5,
        );
        AggregatePrinter_9d32_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_5(
            (*this).print_one,
            Is_6,
        );
        AggregatePrinter_9d32_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_6(
            (*this).print_one,
            Is_7,
        );
        AggregatePrinter_9d32_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_7(
            (*this).print_one,
            Is_8,
        );
        AggregatePrinter_9d32_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_8(
            (*this).print_one,
            Is_9,
        );
    }
}

impl AggregatePrinter_3863_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_6880(this: *const Self, Is: integral_constant_usize_0, Is_2: integral_constant_usize_1) {
        AggregatePrinter_3863_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AggregatePrinter_3863_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
    }
}

impl AggregatePrinter_fe15_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_7519(this: *const Self, Is: integral_constant_usize_0, Is_2: integral_constant_usize_1) {
        AggregatePrinter_fe15_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AggregatePrinter_fe15_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
    }
}

impl AggregatePrinter_9fb8_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_78a8(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
    ) {
        AggregatePrinter_9fb8_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AggregatePrinter_9fb8_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AggregatePrinter_9fb8_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
    }
}

impl AggregatePrinter_f425_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_4dc3(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
        Is_4: integral_constant_usize_3,
        Is_5: integral_constant_usize_4,
    ) {
        AggregatePrinter_f425_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AggregatePrinter_f425_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AggregatePrinter_f425_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
        AggregatePrinter_f425_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_3(
            (*this).print_one,
            Is_4,
        );
        AggregatePrinter_f425_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_4(
            (*this).print_one,
            Is_5,
        );
    }
}

impl AggregatePrinter_4cc5_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_27cf(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
        Is_4: integral_constant_usize_3,
    ) {
        AggregatePrinter_4cc5_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AggregatePrinter_4cc5_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AggregatePrinter_4cc5_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
        AggregatePrinter_4cc5_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_3(
            (*this).print_one,
            Is_4,
        );
    }
}

impl AggregatePrinter_19d5_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_7025(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
    ) {
        AggregatePrinter_19d5_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AggregatePrinter_19d5_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AggregatePrinter_19d5_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
    }
}

impl AggregatePrinter_4080_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        AggregatePrinter_4080_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
    }
}

impl AggregatePrinter_2943_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_55e5(this: *const Self, Is: integral_constant_usize_0, Is_2: integral_constant_usize_1) {
        AggregatePrinter_2943_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AggregatePrinter_2943_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
    }
}

impl AggregatePrinter_6002_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_219d(this: *const Self, Is: integral_constant_usize_0, Is_2: integral_constant_usize_1) {
        AggregatePrinter_6002_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AggregatePrinter_6002_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
    }
}

impl AggregatePrinter_9e05_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        AggregatePrinter_9e05_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
    }
}

impl AggregatePrinter_8164_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        AggregatePrinter_8164_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
    }
}

impl AggregatePrinter_2f53_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_f342(this: *const Self, Is: integral_constant_usize_0, Is_2: integral_constant_usize_1) {
        AggregatePrinter_2f53_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AggregatePrinter_2f53_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
    }
}

impl AggregatePrinter_f465_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        AggregatePrinter_f465_PrintFormattedAggregateValue_Lambda_339::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_Domain_Value_c3ea {
    pub inner: *const tuple_Domain_Value_85b8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_Domain_Value_ad88 {
    pub inner: *const tuple_Domain_Value_6703,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_fecb {
    pub inner: *const tuple_5087,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_70a0 {
    pub inner: *const tuple_4461,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_a002 {
    pub inner: *const tuple_3512,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_250b {
    pub inner: *const tuple_0142,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_e039 {
    pub inner: *const tuple_043d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_c13d {
    pub inner: *const tuple_28e7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_f640 {
    pub inner: *const tuple_e332,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_13de {
    pub inner: *const tuple_03e4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_1b4b {
    pub inner: *const tuple_8f7e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_456d {
    pub inner: *const tuple_fb12,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_InRangeImpl_i8_ElementOfImpl_i8 {
    pub inner: *const tuple_InRangeImpl_i8_ElementOfImpl_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_b0fb {
    pub inner: *const tuple_ea4e,
}

impl VariantPrinter_Domain_Value_c3ea {
    #[inline]
    pub unsafe fn PrintCorpusValue_1196(
        this: *const Self,
        v: *const variant_CopyableAny_dc04,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        // The source code version will work as long as the types are unambiguous.
        // Printing the whole variant type to call the explicit constructor might be
        // an issue.
        internal_Switch_4_Lambda_usize_Lambda_63_cce50(
            variant_CopyableAny_dc04::index(v),
            VariantPrinter_Domain_Value_c3ea_PrintCorpusValue_1196_Lambda {
                this_: this,
                v,
                out: &raw mut out,
                mode: &raw mut mode,
            },
        );
    }
}

impl VariantPrinter_Domain_Value_ad88 {
    #[inline]
    pub unsafe fn PrintCorpusValue_aef4(
        this: *const Self,
        v: *const variant_CopyableAny_f486,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        // The source code version will work as long as the types are unambiguous.
        // Printing the whole variant type to call the explicit constructor might be
        // an issue.
        internal_Switch_3_Lambda_usize_Lambda_63_54a05(
            variant_CopyableAny_f486::index(v),
            VariantPrinter_Domain_Value_ad88_PrintCorpusValue_aef4_Lambda {
                this_: this,
                v,
                out: &raw mut out,
                mode: &raw mut mode,
            },
        );
    }
}

impl VariantPrinter_fecb {
    #[inline]
    pub unsafe fn PrintCorpusValue_cdd1(
        this: *const Self,
        v: *const variant_00fe,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        // The source code version will work as long as the types are unambiguous.
        // Printing the whole variant type to call the explicit constructor might be
        // an issue.
        internal_Switch_3_Lambda_usize_Lambda_63_5f73d(
            variant_00fe::index(v),
            VariantPrinter_fecb_PrintCorpusValue_cdd1_Lambda { this_: this, v, out: &raw mut out, mode: &raw mut mode },
        );
    }
}

impl VariantPrinter_70a0 {
    #[inline]
    pub unsafe fn PrintCorpusValue_a76e(
        this: *const Self,
        v: *const variant_09ab,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        // The source code version will work as long as the types are unambiguous.
        // Printing the whole variant type to call the explicit constructor might be
        // an issue.
        internal_Switch_2_Lambda_usize_Lambda_63_3e003(
            variant_09ab::index(v),
            VariantPrinter_70a0_PrintCorpusValue_a76e_Lambda { this_: this, v, out: &raw mut out, mode: &raw mut mode },
        );
    }
}

impl VariantPrinter_a002 {
    #[inline]
    pub unsafe fn PrintCorpusValue_245b(
        this: *const Self,
        v: *const variant_37e9,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        // The source code version will work as long as the types are unambiguous.
        // Printing the whole variant type to call the explicit constructor might be
        // an issue.
        internal_Switch_2_Lambda_usize_Lambda_63_a2faa(
            variant_37e9::index(v),
            VariantPrinter_a002_PrintCorpusValue_245b_Lambda { this_: this, v, out: &raw mut out, mode: &raw mut mode },
        );
    }
}

impl VariantPrinter_250b {
    #[inline]
    pub unsafe fn PrintCorpusValue_variant_Flag_Flag(
        this: *const Self,
        v: *const variant_Flag_Flag,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        // The source code version will work as long as the types are unambiguous.
        // Printing the whole variant type to call the explicit constructor might be
        // an issue.
        internal_Switch_2_Lambda_usize_Lambda_63_b737e(
            (*v).index(),
            VariantPrinter_250b_PrintCorpusValue_variant_Flag_Flag_Lambda {
                this_: this,
                v,
                out: &raw mut out,
                mode: &raw mut mode,
            },
        );
    }
}

impl VariantPrinter_e039 {
    #[inline]
    pub unsafe fn PrintCorpusValue_eba5(
        this: *const Self,
        v: *const variant_ElementOfImplCorpusType_i32,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        // The source code version will work as long as the types are unambiguous.
        // Printing the whole variant type to call the explicit constructor might be
        // an issue.
        internal_Switch_2_Lambda_usize_Lambda_63_960de(
            (*v).index(),
            VariantPrinter_e039_PrintCorpusValue_eba5_Lambda { this_: this, v, out: &raw mut out, mode: &raw mut mode },
        );
    }
}

impl VariantPrinter_c13d {
    #[inline]
    pub unsafe fn PrintCorpusValue_7579(
        this: *const Self,
        v: *const variant_d3fa,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        // The source code version will work as long as the types are unambiguous.
        // Printing the whole variant type to call the explicit constructor might be
        // an issue.
        internal_Switch_4_Lambda_usize_Lambda_63_f7c87(
            variant_d3fa::index(v),
            VariantPrinter_c13d_PrintCorpusValue_7579_Lambda { this_: this, v, out: &raw mut out, mode: &raw mut mode },
        );
    }
}

impl VariantPrinter_f640 {
    #[inline]
    pub unsafe fn PrintCorpusValue_eba5(
        this: *const Self,
        v: *const variant_e1d0,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        // The source code version will work as long as the types are unambiguous.
        // Printing the whole variant type to call the explicit constructor might be
        // an issue.
        internal_Switch_4_Lambda_usize_Lambda_63_5b65e(
            variant_e1d0::index(v),
            VariantPrinter_f640_PrintCorpusValue_eba5_Lambda { this_: this, v, out: &raw mut out, mode: &raw mut mode },
        );
    }
}

impl VariantPrinter_13de {
    #[inline]
    pub unsafe fn PrintCorpusValue_c4f9(
        this: *const Self,
        v: *const variant_ElementOfImplCorpusType_u32,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        // The source code version will work as long as the types are unambiguous.
        // Printing the whole variant type to call the explicit constructor might be
        // an issue.
        internal_Switch_2_Lambda_usize_Lambda_63_ab148(
            (*v).index(),
            VariantPrinter_13de_PrintCorpusValue_c4f9_Lambda { this_: this, v, out: &raw mut out, mode: &raw mut mode },
        );
    }
}

impl VariantPrinter_1b4b {
    #[inline]
    pub unsafe fn PrintCorpusValue_e0ae(
        this: *const Self,
        v: *const variant_ede0,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        // The source code version will work as long as the types are unambiguous.
        // Printing the whole variant type to call the explicit constructor might be
        // an issue.
        internal_Switch_3_Lambda_usize_Lambda_63_d22d9(
            variant_ede0::index(v),
            VariantPrinter_1b4b_PrintCorpusValue_e0ae_Lambda { this_: this, v, out: &raw mut out, mode: &raw mut mode },
        );
    }
}

impl VariantPrinter_456d {
    #[inline]
    pub unsafe fn PrintCorpusValue_7041(
        this: *const Self,
        v: *const variant_ElementOfImplCorpusType_u32,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        // The source code version will work as long as the types are unambiguous.
        // Printing the whole variant type to call the explicit constructor might be
        // an issue.
        internal_Switch_2_Lambda_usize_Lambda_63_45b14(
            (*v).index(),
            VariantPrinter_456d_PrintCorpusValue_7041_Lambda { this_: this, v, out: &raw mut out, mode: &raw mut mode },
        );
    }
}

impl VariantPrinter_InRangeImpl_i8_ElementOfImpl_i8 {
    #[inline]
    pub unsafe fn PrintCorpusValue_aa45(
        this: *const Self,
        v: *const variant_i8_ElementOfImplCorpusType,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        // The source code version will work as long as the types are unambiguous.
        // Printing the whole variant type to call the explicit constructor might be
        // an issue.
        internal_Switch_2_Lambda_usize_Lambda_63_ad9a9(
            (*v).index(),
            VariantPrinter_InRangeImpl_i8_ElementOfImpl_i8_PrintCorpusValue_aa45_Lambda {
                this_: this,
                v,
                out: &raw mut out,
                mode: &raw mut mode,
            },
        );
    }
}

impl VariantPrinter_b0fb {
    #[inline]
    pub unsafe fn PrintCorpusValue_3969(
        this: *const Self,
        v: *const variant_1f78,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        // The source code version will work as long as the types are unambiguous.
        // Printing the whole variant type to call the explicit constructor might be
        // an issue.
        internal_Switch_2_Lambda_usize_Lambda_63_ebb1e(
            variant_1f78::index(v),
            VariantPrinter_b0fb_PrintCorpusValue_3969_Lambda { this_: this, v, out: &raw mut out, mode: &raw mut mode },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_InRangeImpl_i8_ElementOfImpl_i8_PrintCorpusValue_aa45_Lambda {
    pub this_: *const VariantPrinter_InRangeImpl_i8_ElementOfImpl_i8,
    pub v: *const variant_i8_ElementOfImplCorpusType,
    pub out: *mut FormatRawSink,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_Domain_Value_c3ea_PrintCorpusValue_1196_Lambda {
    pub this_: *const VariantPrinter_Domain_Value_c3ea,
    pub v: *const variant_CopyableAny_dc04,
    pub out: *mut FormatRawSink,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_fecb_PrintCorpusValue_cdd1_Lambda {
    pub this_: *const VariantPrinter_fecb,
    pub v: *const variant_00fe,
    pub out: *mut FormatRawSink,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_f640_PrintCorpusValue_eba5_Lambda {
    pub this_: *const VariantPrinter_f640,
    pub v: *const variant_e1d0,
    pub out: *mut FormatRawSink,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_e039_PrintCorpusValue_eba5_Lambda {
    pub this_: *const VariantPrinter_e039,
    pub v: *const variant_ElementOfImplCorpusType_i32,
    pub out: *mut FormatRawSink,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_b0fb_PrintCorpusValue_3969_Lambda {
    pub this_: *const VariantPrinter_b0fb,
    pub v: *const variant_1f78,
    pub out: *mut FormatRawSink,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_70a0_PrintCorpusValue_a76e_Lambda {
    pub this_: *const VariantPrinter_70a0,
    pub v: *const variant_09ab,
    pub out: *mut FormatRawSink,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_250b_PrintCorpusValue_variant_Flag_Flag_Lambda {
    pub this_: *const VariantPrinter_250b,
    pub v: *const variant_Flag_Flag,
    pub out: *mut FormatRawSink,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_456d_PrintCorpusValue_7041_Lambda {
    pub this_: *const VariantPrinter_456d,
    pub v: *const variant_ElementOfImplCorpusType_u32,
    pub out: *mut FormatRawSink,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_13de_PrintCorpusValue_c4f9_Lambda {
    pub this_: *const VariantPrinter_13de,
    pub v: *const variant_ElementOfImplCorpusType_u32,
    pub out: *mut FormatRawSink,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_Domain_Value_ad88_PrintCorpusValue_aef4_Lambda {
    pub this_: *const VariantPrinter_Domain_Value_ad88,
    pub v: *const variant_CopyableAny_f486,
    pub out: *mut FormatRawSink,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_c13d_PrintCorpusValue_7579_Lambda {
    pub this_: *const VariantPrinter_c13d,
    pub v: *const variant_d3fa,
    pub out: *mut FormatRawSink,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_a002_PrintCorpusValue_245b_Lambda {
    pub this_: *const VariantPrinter_a002,
    pub v: *const variant_37e9,
    pub out: *mut FormatRawSink,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_1b4b_PrintCorpusValue_e0ae_Lambda {
    pub this_: *const VariantPrinter_1b4b,
    pub v: *const variant_ede0,
    pub out: *mut FormatRawSink,
    pub mode: *mut PrintMode,
}

impl VariantPrinter_Domain_Value_c3ea_PrintCorpusValue_1196_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        PrintValue_Domain_Value(
            get_0_Domain_Value_5c01((*(*this).this_).inner),
            get_0_CopyableAny_fa7a((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        PrintValue_Domain_Value(
            get_1_Domain_Value_d1a0((*(*this).this_).inner),
            get_1_CopyableAny_e6b4((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        PrintValue_Domain_Value(
            get_2_Domain_Value_eee4((*(*this).this_).inner),
            get_2_CopyableAny_04f2((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        PrintValue_Domain_Value(
            get_3_Domain_Value_3fed((*(*this).this_).inner),
            get_3_CopyableAny_505c((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl VariantPrinter_Domain_Value_ad88_PrintCorpusValue_aef4_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        PrintValue_Domain_Value(
            get_0_Domain_Value_9943((*(*this).this_).inner),
            get_0_CopyableAny_7171((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        PrintValue_b264(
            get_1_Domain_Value_66cb((*(*this).this_).inner),
            get_1_CopyableAny_26f6((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        PrintValue_4342(
            get_2_Domain_Value_4779((*(*this).this_).inner),
            get_2_CopyableAny_60b2((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl VariantPrinter_fecb_PrintCorpusValue_cdd1_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        PrintValue_190b(get_0_77bb((*(*this).this_).inner), get_0_5dc2((*this).v), *(*this).out, *(*this).mode);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        PrintValue_3bc0(get_1_fbf6((*(*this).this_).inner), get_1_1c26((*this).v), *(*this).out, *(*this).mode);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        PrintValue_b206(get_2_0a6d((*(*this).this_).inner), get_2_5680((*this).v), *(*this).out, *(*this).mode);
    }
}

impl VariantPrinter_70a0_PrintCorpusValue_a76e_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        PrintValue_9354(get_0_9a9c((*(*this).this_).inner), get_0_96e7((*this).v), *(*this).out, *(*this).mode);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        PrintValue_3e57(get_1_f4eb((*(*this).this_).inner), get_1_5b72((*this).v), *(*this).out, *(*this).mode);
    }
}

impl VariantPrinter_a002_PrintCorpusValue_245b_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        PrintValue_5819(get_0_6ab7((*(*this).this_).inner), get_0_56a9((*this).v), *(*this).out, *(*this).mode);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        PrintValue_5819(get_1_e4cc((*(*this).this_).inner), get_1_3809((*this).v), *(*this).out, *(*this).mode);
    }
}

impl VariantPrinter_250b_PrintCorpusValue_variant_Flag_Flag_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        PrintValue_BitFlagCombinationOfImpl_Flag(
            get_0_3f3c((*(*this).this_).inner),
            *get_0_Flag_Flag_1378((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        PrintValue_BitFlagCombinationOfImpl_Flag(
            get_1_b1f6((*(*this).this_).inner),
            *get_1_Flag_Flag_1378((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl VariantPrinter_e039_PrintCorpusValue_eba5_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        PrintValue_ElementOfImpl_i32(
            get_0_0147((*(*this).this_).inner),
            *get_0_ElementOfImplCorpusType_i32_1378((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        PrintValue_ArbitraryImpl_i32(
            get_1_479c((*(*this).this_).inner),
            *get_1_ElementOfImplCorpusType_i32_1378((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl VariantPrinter_c13d_PrintCorpusValue_7579_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        PrintValue_ElementOfImpl_vector_u8(
            get_0_02d5((*(*this).this_).inner),
            *get_0_6e70((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        PrintValue_f6c0(get_1_3ebc((*(*this).this_).inner), get_1_090c((*this).v), *(*this).out, *(*this).mode);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        PrintValue_0b82(get_2_b233((*(*this).this_).inner), get_2_e205((*this).v), *(*this).out, *(*this).mode);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        PrintValue_e095(get_3_6ebc((*(*this).this_).inner), get_3_4e45((*this).v), *(*this).out, *(*this).mode);
    }
}

impl VariantPrinter_f640_PrintCorpusValue_eba5_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        PrintValue_ElementOfImpl_vector_u16(
            get_0_4746((*(*this).this_).inner),
            *get_0_a0e4((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        PrintValue_bdc6(get_1_c3d3((*(*this).this_).inner), get_1_1a8c((*this).v), *(*this).out, *(*this).mode);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        PrintValue_6287(get_2_9dac((*(*this).this_).inner), get_2_b3b2((*this).v), *(*this).out, *(*this).mode);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        PrintValue_71d4(get_3_461a((*(*this).this_).inner), get_3_019c((*this).v), *(*this).out, *(*this).mode);
    }
}

impl VariantPrinter_13de_PrintCorpusValue_c4f9_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        PrintValue_ElementOfImpl_u32(
            get_0_6dc3((*(*this).this_).inner),
            *get_0_ElementOfImplCorpusType_u32_1378((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        PrintValue_InRangeImpl_u32(
            get_1_a27b((*(*this).this_).inner),
            *get_1_ElementOfImplCorpusType_u32_1378((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl VariantPrinter_1b4b_PrintCorpusValue_e0ae_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        PrintValue_b9b8(get_0_6cd7((*(*this).this_).inner), *get_0_86fa((*this).v), *(*this).out, *(*this).mode);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        PrintValue_b9b8(get_1_73ea((*(*this).this_).inner), *get_1_29e2((*this).v), *(*this).out, *(*this).mode);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        PrintValue_9b4a(get_2_21da((*(*this).this_).inner), get_2_9d0d((*this).v), *(*this).out, *(*this).mode);
    }
}

impl VariantPrinter_456d_PrintCorpusValue_7041_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        PrintValue_ElementOfImpl_GenericKind(
            get_0_3c26((*(*this).this_).inner),
            *get_0_ElementOfImplCorpusType_u32_1378((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        PrintValue_InRangeImpl_u32(
            get_1_790e((*(*this).this_).inner),
            *get_1_ElementOfImplCorpusType_u32_1378((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl VariantPrinter_InRangeImpl_i8_ElementOfImpl_i8_PrintCorpusValue_aa45_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        PrintValue_InRangeImpl_i8(
            get_0_InRangeImpl_i8_7e27((*(*this).this_).inner),
            *get_0_i8_ElementOfImplCorpusType_1378((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        PrintValue_ElementOfImpl_i8(
            get_1_InRangeImpl_i8_e73b((*(*this).this_).inner),
            *get_1_i8_ElementOfImplCorpusType_1378((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl VariantPrinter_b0fb_PrintCorpusValue_3969_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        PrintValue_4044(get_0_0957((*(*this).this_).inner), get_0_e767((*this).v), *(*this).out, *(*this).mode);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        PrintValue_7941(get_1_e790((*(*this).this_).inner), get_1_cbca((*this).v), *(*this).out, *(*this).mode);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerPrinter_5806 {
    pub inner_domain: *const AggregateOfImpl_22b7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerPrinter_66ba {
    pub inner_domain: *const InRangeImpl_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerPrinter_0d2f {
    pub inner_domain: *const Domain_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerPrinter_c091 {
    pub inner_domain: *const InRangeImpl_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerPrinter_e6b8 {
    pub inner_domain: *const ArbitraryImpl_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerPrinter_93d4 {
    pub inner_domain: *const internal_MapImpl_Lambda_InRangeImpl_i8_ff510,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerPrinter_37a4 {
    pub inner_domain: *const MapImpl_Lambda_3ac6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerPrinter_0777 {
    pub inner_domain: *const AggregateOfImpl_DriverActionSpec_3f17,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerPrinter_d98b {
    pub inner_domain: *const AggregateOfImpl_EdgeSpec_1_4dbe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerPrinter_c77d {
    pub inner_domain: *const AggregateOfImpl_SourceModuleSpec_d111,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerPrinter_71f7 {
    pub inner_domain: *const AggregateOfImpl_StmtSpec_1_041e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerPrinter_c790 {
    pub inner_domain: *const ElementOfImpl_SyntheticModuleKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerPrinter_de26 {
    pub inner_domain: *const Domain_FuzzBinopOp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerPrinter_e6da {
    pub inner_domain: *const AggregateOfImpl_FieldType_1_661c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerPrinter_25f2 {
    pub inner_domain: *const Domain_Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerPrinter_f892 {
    pub inner_domain: *const OneOfImpl_8399,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerPrinter_b311 {
    pub inner_domain: *const MapImpl_Lambda_4042,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerPrinter_5d9e {
    pub inner_domain: *const MapImpl_Lambda_5faa,
}

impl ContainerPrinter_5806 {
    #[inline]
    pub unsafe fn PrintCorpusValue(
        this: *const Self,
        val: *const list_tuple_string_CopyableAny,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first: bool = true;
        let mut begin_1 = list_tuple_string_CopyableAny::begin_const(val);
        let end_1 = list_tuple_string_CopyableAny::end_const(val);
        while op_ne___list_const_iterator_86c4_ref(begin_1, end_1) {
            let v: *const tuple_string_CopyableAny = begin_1.op_deref();
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            PrintValue_1bbc((*this).inner_domain, v, out, mode);
            __list_const_iterator_86c4::op_inc(&raw mut begin_1);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

impl ContainerPrinter_66ba {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, val: *const list_i32, out: FormatRawSink, mode: PrintMode) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first: bool = true;
        let mut begin_1 = list_i32::begin_const(val);
        let end_1 = list_i32::end_const(val);
        while op_ne___list_const_iterator_i32_void_ptr_ref(begin_1, end_1) {
            let v: *const i32 = begin_1.op_deref();
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            PrintValue_InRangeImpl_i32((*this).inner_domain, *v, out, mode);
            __list_const_iterator_i32_void_ptr::op_inc(&raw mut begin_1);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

impl ContainerPrinter_0d2f {
    #[inline]
    pub unsafe fn PrintCorpusValue(
        this: *const Self,
        val: *const list_CopyableAny,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first: bool = true;
        let mut begin_1 = list_CopyableAny::begin_const(val);
        let end_1 = list_CopyableAny::end_const(val);
        while op_ne___list_const_iterator_CopyableAny_void_ptr_ref(begin_1, end_1) {
            let v: *const CopyableAny = begin_1.op_deref();
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            PrintValue_Domain_Value((*this).inner_domain, v, out, mode);
            __list_const_iterator_CopyableAny_void_ptr::op_inc(&raw mut begin_1);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

impl ContainerPrinter_c091 {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, val: *const vector_i32, out: FormatRawSink, mode: PrintMode) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first: bool = true;
        for v in rt::each(vector_i32::begin_const(val).__i_, vector_i32::end_const(val).__i_) {
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            PrintValue_InRangeImpl_i32((*this).inner_domain, *v, out, mode);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

impl ContainerPrinter_e6b8 {
    #[inline]
    pub unsafe fn PrintCorpusValue(
        this: *const Self,
        val: *const __Cr_vector_u16_afb8d,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first: bool = true;
        for v in rt::each(__Cr_vector_u16_afb8d::begin_const(val).__i_, __Cr_vector_u16_afb8d::end_const(val).__i_) {
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            PrintValue_ArbitraryImpl_u16((*this).inner_domain, *v, out, mode);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

impl ContainerPrinter_93d4 {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, val: *const list_tuple_i8, out: FormatRawSink, mode: PrintMode) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first: bool = true;
        let mut begin_1 = list_tuple_i8::begin_const(val);
        let end_1 = list_tuple_i8::end_const(val);
        while op_ne___list_const_iterator_tuple_i8_void_ptr_ref(begin_1, end_1) {
            let v: *const tuple_i8 = begin_1.op_deref();
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            domain_implementor_PrintValue_MapImpl_Lambda_InRangeImpl_i8_MapImpl_Lambda_InRangeImpl_i8_ref_tuple_i8_ref__0a69f((*this).inner_domain, v, out, mode);
            __list_const_iterator_tuple_i8_void_ptr::op_inc(&raw mut begin_1);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

impl ContainerPrinter_37a4 {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, val: *const list_ff33, out: FormatRawSink, mode: PrintMode) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first: bool = true;
        let mut begin_1 = list_ff33::begin_const(val);
        let end_1 = list_ff33::end_const(val);
        while op_ne___list_const_iterator_c0c8_ref(begin_1, end_1) {
            let v: *const tuple_e895 = begin_1.op_deref();
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            PrintValue_214f((*this).inner_domain, v, out, mode);
            __list_const_iterator_c0c8::op_inc(&raw mut begin_1);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

impl ContainerPrinter_0777 {
    #[inline]
    pub unsafe fn PrintCorpusValue(
        this: *const Self,
        val: *const list_tuple_ElementOfImplCorpusType_u8,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first: bool = true;
        let mut begin_1 = list_tuple_ElementOfImplCorpusType_u8::begin_const(val);
        let end_1 = list_tuple_ElementOfImplCorpusType_u8::end_const(val);
        while op_ne___list_const_iterator_23ee_ref(begin_1, end_1) {
            let v: *const tuple_ElementOfImplCorpusType_u8 = begin_1.op_deref();
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            PrintValue_46a0((*this).inner_domain, v, out, mode);
            __list_const_iterator_23ee::op_inc(&raw mut begin_1);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

impl ContainerPrinter_d98b {
    #[inline]
    pub unsafe fn PrintCorpusValue(
        this: *const Self,
        val: *const list_tuple_u8_ElementOfImplCorpusType,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first: bool = true;
        let mut begin_1 = list_tuple_u8_ElementOfImplCorpusType::begin_const(val);
        let end_1 = list_tuple_u8_ElementOfImplCorpusType::end_const(val);
        while op_ne___list_const_iterator_d148_ref(begin_1, end_1) {
            let v: *const tuple_u8_ElementOfImplCorpusType = begin_1.op_deref();
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            PrintValue_74c8((*this).inner_domain, v, out, mode);
            __list_const_iterator_d148::op_inc(&raw mut begin_1);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

impl ContainerPrinter_c77d {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, val: *const list_6dd3, out: FormatRawSink, mode: PrintMode) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first: bool = true;
        let mut begin_1 = list_6dd3::begin_const(val);
        let end_1 = list_6dd3::end_const(val);
        while op_ne___list_const_iterator_1e47_ref(begin_1, end_1) {
            let v: *const tuple_5bd2 = begin_1.op_deref();
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            PrintValue_27aa((*this).inner_domain, v, out, mode);
            __list_const_iterator_1e47::op_inc(&raw mut begin_1);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

impl ContainerPrinter_71f7 {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, val: *const list_db77, out: FormatRawSink, mode: PrintMode) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first: bool = true;
        let mut begin_1 = list_db77::begin_const(val);
        let end_1 = list_db77::end_const(val);
        while op_ne___list_const_iterator_c263_ref(begin_1, end_1) {
            let v: *const tuple_59c5 = begin_1.op_deref();
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            PrintValue_0945((*this).inner_domain, v, out, mode);
            __list_const_iterator_c263::op_inc(&raw mut begin_1);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

impl ContainerPrinter_c790 {
    #[inline]
    pub unsafe fn PrintCorpusValue(
        this: *const Self,
        val: *const list_ElementOfImplCorpusType,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first: bool = true;
        let mut begin_1 = list_ElementOfImplCorpusType::begin_const(val);
        let end_1 = list_ElementOfImplCorpusType::end_const(val);
        while op_ne___list_const_iterator_ElementOfImplCorpusType_void_ptr_ref(begin_1, end_1) {
            let v: *const ElementOfImplCorpusType = begin_1.op_deref();
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            PrintValue_c3ec((*this).inner_domain, *v, out, mode);
            __list_const_iterator_ElementOfImplCorpusType_void_ptr::op_inc(&raw mut begin_1);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

impl ContainerPrinter_de26 {
    #[inline]
    pub unsafe fn PrintCorpusValue(
        this: *const Self,
        val: *const list_CopyableAny,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first: bool = true;
        let mut begin_1 = list_CopyableAny::begin_const(val);
        let end_1 = list_CopyableAny::end_const(val);
        while op_ne___list_const_iterator_CopyableAny_void_ptr_ref(begin_1, end_1) {
            let v: *const CopyableAny = begin_1.op_deref();
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            PrintValue_Domain_FuzzBinopOp((*this).inner_domain, v, out, mode);
            __list_const_iterator_CopyableAny_void_ptr::op_inc(&raw mut begin_1);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

impl ContainerPrinter_e6da {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, val: *const list_c801, out: FormatRawSink, mode: PrintMode) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first: bool = true;
        let mut begin_1 = list_c801::begin_const(val);
        let end_1 = list_c801::end_const(val);
        while op_ne___list_const_iterator_efa4_ref(begin_1, end_1) {
            let v: *const tuple_f893 = begin_1.op_deref();
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            PrintValue_2363((*this).inner_domain, v, out, mode);
            __list_const_iterator_efa4::op_inc(&raw mut begin_1);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

impl ContainerPrinter_25f2 {
    #[inline]
    pub unsafe fn PrintCorpusValue(
        this: *const Self,
        val: *const list_CopyableAny,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first: bool = true;
        let mut begin_1 = list_CopyableAny::begin_const(val);
        let end_1 = list_CopyableAny::end_const(val);
        while op_ne___list_const_iterator_CopyableAny_void_ptr_ref(begin_1, end_1) {
            let v: *const CopyableAny = begin_1.op_deref();
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            PrintValue_Domain_Module((*this).inner_domain, v, out, mode);
            __list_const_iterator_CopyableAny_void_ptr::op_inc(&raw mut begin_1);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

impl ContainerPrinter_f892 {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, val: *const list_24c3, out: FormatRawSink, mode: PrintMode) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first: bool = true;
        let mut begin_1 = list_24c3::begin_const(val);
        let end_1 = list_24c3::end_const(val);
        while op_ne___list_const_iterator_5fba_ref(begin_1, end_1) {
            let v: *const variant_37e9 = begin_1.op_deref();
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            PrintValue_921a((*this).inner_domain, v, out, mode);
            __list_const_iterator_5fba::op_inc(&raw mut begin_1);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

impl ContainerPrinter_b311 {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, val: *const list_c7b7, out: FormatRawSink, mode: PrintMode) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first: bool = true;
        let mut begin_1 = list_c7b7::begin_const(val);
        let end_1 = list_c7b7::end_const(val);
        while op_ne___list_const_iterator_f75f_ref(begin_1, end_1) {
            let v: *const tuple_d73d = begin_1.op_deref();
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            PrintValue_4714((*this).inner_domain, v, out, mode);
            __list_const_iterator_f75f::op_inc(&raw mut begin_1);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

impl ContainerPrinter_5d9e {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, val: *const list_98dd, out: FormatRawSink, mode: PrintMode) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first: bool = true;
        let mut begin_1 = list_98dd::begin_const(val);
        let end_1 = list_98dd::end_const(val);
        while op_ne___list_const_iterator_f3ad_ref(begin_1, end_1) {
            let v: *const tuple_8365 = begin_1.op_deref();
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            PrintValue_4044((*this).inner_domain, v, out, mode);
            __list_const_iterator_f3ad::op_inc(&raw mut begin_1);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

#[inline]
pub unsafe fn ConsumeFileAndLineNumber(v: *mut string_view) {
    // We're essentially matching the regexp "[^:]\:\d+ ", but manually since we
    // don't want to introduce a dependency on RE2.
    let mut pos: usize = 0;
    while pos < (*v).__Cr_size_const_ed89c() {
        pos = (*v).find(b':' as i8, pos);
        if pos == usize::MAX {
            return;
        }
        // Skip the colon.
        pos = pos.wrapping_add(1);
        if pos >= (*v).__Cr_size_const_ed89c() || isdigit(*(*v).__Cr_op_index_usize_const_fff00(pos) as i32) == 0 {
            // Colon not followed by a digit. Skip any subsequent colons and continue.
            while pos < (*v).__Cr_size_const_ed89c() && *(*v).__Cr_op_index_usize_const_fff00(pos) as u8 == b':' {
                pos = pos.wrapping_add(1);
            }
            continue;
        }
        // Skip the digits.
        pos = pos.wrapping_add(1);
        while pos < (*v).__Cr_size_const_ed89c() && isdigit(*(*v).__Cr_op_index_usize_const_fff00(pos) as i32) != 0 {
            pos = pos.wrapping_add(1);
        }
        if pos >= (*v).__Cr_size_const_ed89c() || *(*v).__Cr_op_index_usize_const_fff00(pos) as u8 != b' ' {
            continue;
        }
        // Skip the space.
        pos = pos.wrapping_add(1);
        string_view::__Cr_remove_prefix_usize_12681(v, pos);
        return;
    }
}

pub unsafe fn internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_9ca8f(
    ret: *mut string,
    f: *const ArbitraryJsonPrimitive_string_Lambda,
    default_name: string_view,
) {
    string::ctor_string_view_0(ret, default_name, rt::zeroed!(allocator_i8));
}

pub unsafe fn internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_c9e6e(
    ret: *mut string,
    f: *const ArbitraryJsonPrimitive_bool_Lambda,
    default_name: string_view,
) {
    string::ctor_string_view_0(ret, default_name, rt::zeroed!(allocator_i8));
}

pub unsafe fn internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_ac589(
    ret: *mut string,
    f: *const ArbitraryJsonPrimitive_f64_Lambda,
    default_name: string_view,
) {
    string::ctor_string_view_0(ret, default_name, rt::zeroed!(allocator_i8));
}

pub unsafe fn internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_4dd99(
    ret: *mut string,
    f: *const ArbitraryFlags_Lambda_54,
    default_name: string_view,
) {
    string::ctor_string_view_0(ret, default_name, rt::zeroed!(allocator_i8));
}

pub unsafe fn internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_aa88f(
    ret: *mut string,
    f: *const ArbitraryBytes_u8_Lambda,
    default_name: string_view,
) {
    string::ctor_string_view_0(ret, default_name, rt::zeroed!(allocator_i8));
}

pub unsafe fn internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_34782(
    ret: *mut string,
    f: *const ArbitraryBytes_u16_Lambda,
    default_name: string_view,
) {
    string::ctor_string_view_0(ret, default_name, rt::zeroed!(allocator_i8));
}

pub unsafe fn internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_e7aa6(
    ret: *mut string,
    f: *const ArbitraryFloat32_Lambda_277,
    default_name: string_view,
) {
    string::ctor_string_view_0(ret, default_name, rt::zeroed!(allocator_i8));
}

pub unsafe fn internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_226ac(
    ret: *mut string,
    f: *const ArbitraryBinopStructure_Lambda,
    default_name: string_view,
) {
    string::ctor_string_view_0(ret, default_name, rt::zeroed!(allocator_i8));
}

pub unsafe fn internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_17ab5(
    ret: *mut string,
    f: *const ArbitrarySimd_Lambda_651,
    default_name: string_view,
) {
    string::ctor_string_view_0(ret, default_name, rt::zeroed!(allocator_i8));
}

pub unsafe fn internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_0d965(
    ret: *mut string,
    f: *const ExtMulPairwiseTree_Lambda,
    default_name: string_view,
) {
    string::ctor_string_view_0(ret, default_name, rt::zeroed!(allocator_i8));
}

pub unsafe fn internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_16774(
    ret: *mut string,
    f: *const ConstructorOf_FuzzBinopOp_6c6f_Lambda,
    default_name: string_view,
) {
    string::ctor_string_view_0(ret, default_name, rt::zeroed!(allocator_i8));
}

pub unsafe fn internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_769b6(
    ret: *mut string,
    f: *const ConstructorOf_RefType_d3ff_Lambda,
    default_name: string_view,
) {
    string::ctor_string_view_0(ret, default_name, rt::zeroed!(allocator_i8));
}

pub unsafe fn internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_6d7fe(
    ret: *mut string,
    f: *const ConstructorOf_SubType_ccc0_Lambda,
    default_name: string_view,
) {
    string::ctor_string_view_0(ret, default_name, rt::zeroed!(allocator_i8));
}

pub unsafe fn internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_5b06c(
    ret: *mut string,
    f: *const ConstructorOf_ValType_789e_Lambda,
    default_name: string_view,
) {
    string::ctor_string_view_0(ret, default_name, rt::zeroed!(allocator_i8));
}

pub unsafe fn internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_067a3(
    ret: *mut string,
    f: *const ConstructorOf_ValType_d1cd_Lambda,
    default_name: string_view,
) {
    string::ctor_string_view_0(ret, default_name, rt::zeroed!(allocator_i8));
}

pub unsafe fn internal_GetFunctionName_fn_fn_ref_string_view_482_7ebdb(
    ret: *mut string,
    f: Option<unsafe fn(*mut Value, *const map_string_Value)>,
    default_name: string_view,
) {
    {
        rt::large!(buffer, [i8; 1024]);
        if Symbolize(rt::fn_address(f) as *const rt::c_void, buffer as *mut i8, size_of::<[i8; 1024]>() as i32) {
            let mut v = string_view::__Cr_new_i8_ptr_1bb49(buffer as *const i8);
            ConsumeSuffix(&raw mut v, string_view { __data_: c"()".as_ptr(), __size_: 2 });
            ConsumeFileAndLineNumber(&raw mut v);
            ConsumeUnnecessaryNamespacePrefix(&raw mut v);
            string::ctor_string_view_0(ret, v, rt::zeroed!(allocator_i8));
            return;
        }
    }
    string::ctor_string_view_0(ret, default_name, rt::zeroed!(allocator_i8));
}

pub unsafe fn internal_GetFunctionName_fn_fn_ref_string_view_482_635c2(
    ret: *mut string,
    f: Option<unsafe fn(*mut Value, *const __Cr_vector_Value_e452e)>,
    default_name: string_view,
) {
    {
        rt::large!(buffer, [i8; 1024]);
        if Symbolize(rt::fn_address(f) as *const rt::c_void, buffer as *mut i8, size_of::<[i8; 1024]>() as i32) {
            let mut v = string_view::__Cr_new_i8_ptr_1bb49(buffer as *const i8);
            ConsumeSuffix(&raw mut v, string_view { __data_: c"()".as_ptr(), __size_: 2 });
            ConsumeFileAndLineNumber(&raw mut v);
            ConsumeUnnecessaryNamespacePrefix(&raw mut v);
            string::ctor_string_view_0(ret, v, rt::zeroed!(allocator_i8));
            return;
        }
    }
    string::ctor_string_view_0(ret, default_name, rt::zeroed!(allocator_i8));
}

pub unsafe fn internal_GetFunctionName_fn_fn_ref_string_view_482_16eb0(
    ret: *mut string,
    f: Option<unsafe fn(*mut string, *const Value)>,
    default_name: string_view,
) {
    {
        rt::large!(buffer, [i8; 1024]);
        if Symbolize(rt::fn_address(f) as *const rt::c_void, buffer as *mut i8, size_of::<[i8; 1024]>() as i32) {
            let mut v = string_view::__Cr_new_i8_ptr_1bb49(buffer as *const i8);
            ConsumeSuffix(&raw mut v, string_view { __data_: c"()".as_ptr(), __size_: 2 });
            ConsumeFileAndLineNumber(&raw mut v);
            ConsumeUnnecessaryNamespacePrefix(&raw mut v);
            string::ctor_string_view_0(ret, v, rt::zeroed!(allocator_i8));
            return;
        }
    }
    string::ctor_string_view_0(ret, default_name, rt::zeroed!(allocator_i8));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_ArbitraryImpl_bool {
    pub mapper: *const ArbitraryJsonPrimitive_bool_Lambda,
    pub inner: *const tuple_ArbitraryImpl_bool,
    pub map_fn_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_ArbitraryImpl_f64 {
    pub mapper: *const ArbitraryJsonPrimitive_f64_Lambda,
    pub inner: *const tuple_ArbitraryImpl_f64,
    pub map_fn_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_ArbitraryImpl_string {
    pub mapper: *const ArbitraryJsonPrimitive_string_Lambda,
    pub inner: *const tuple_ArbitraryImpl_string,
    pub map_fn_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_116f {
    pub mapper: *const ArbitraryFlags_Lambda_54,
    pub inner: *const tuple_993b,
    pub map_fn_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MappedPrinter_Lambda_InRangeImpl_i8_f3bdf {
    pub mapper: *const ArbitraryBytes_u8_Lambda,
    pub inner: *const tuple_InRangeImpl_i8,
    pub map_fn_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MappedPrinter_Lambda_InRangeImpl_i8_6c4ec {
    pub mapper: *const ArbitraryBytes_u16_Lambda,
    pub inner: *const tuple_InRangeImpl_i8,
    pub map_fn_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_9663 {
    pub mapper: *const ArbitraryBytes_u8_Lambda,
    pub inner: *const tuple_dfb1,
    pub map_fn_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_c74d {
    pub mapper: *const ArbitraryBytes_u16_Lambda,
    pub inner: *const tuple_dfb1,
    pub map_fn_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_ArbitraryImpl_u32 {
    pub mapper: *const ArbitraryFloat32_Lambda_277,
    pub inner: *const tuple_ArbitraryImpl_u32,
    pub map_fn_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_InRangeImpl_i32 {
    pub mapper: *const ArbitraryBinopStructure_Lambda,
    pub inner: *const tuple_InRangeImpl_i32,
    pub map_fn_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_a1cf {
    pub mapper: *const ArbitrarySimd_Lambda_651,
    pub inner: *const tuple_471e,
    pub map_fn_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_6af3 {
    pub mapper: *const ExtMulPairwiseTree_Lambda,
    pub inner: *const tuple_1b51,
    pub map_fn_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_83de {
    pub mapper: *const ConstructorOf_ValType_789e_Lambda,
    pub inner: *const tuple_774c,
    pub map_fn_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_8b28 {
    pub mapper: *const ConstructorOf_FuzzBinopOp_6c6f_Lambda,
    pub inner: *const tuple_InRangeImpl_i32_64c0,
    pub map_fn_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_4ce7 {
    pub mapper: *const ConstructorOf_RefType_d3ff_Lambda,
    pub inner: *const tuple_f5b0,
    pub map_fn_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_1552 {
    pub mapper: *const ConstructorOf_SubType_ccc0_Lambda,
    pub inner: *const tuple_0e87,
    pub map_fn_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_82ab {
    pub mapper: *const ConstructorOf_ValType_d1cd_Lambda,
    pub inner: *const tuple_9af5,
    pub map_fn_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_fn_b300 {
    pub mapper: *const Option<unsafe fn(*mut Value, *const map_string_Value)>,
    pub inner: *const tuple_6925,
    pub map_fn_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_fn_e17f {
    pub mapper: *const Option<unsafe fn(*mut Value, *const __Cr_vector_Value_e452e)>,
    pub inner: *const tuple_aa9f,
    pub map_fn_name: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_fn_Domain_Value {
    pub mapper: *const Option<unsafe fn(*mut string, *const Value)>,
    pub inner: *const tuple_Domain_Value,
    pub map_fn_name: string_view,
}

impl MappedPrinter_Lambda_ArbitraryImpl_bool {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_bool(
        this: *const Self,
        corpus_value: *const tuple_bool,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut value = rt::room!(Value);
        internal_ApplyIndex_1_Lambda_Lambda_54_190f3(
            &raw mut value,
            MappedPrinter_Lambda_ArbitraryImpl_bool_PrintCorpusValue_tuple_bool_Lambda_507 {
                this_: this,
                corpus_value,
            },
        );
        let _value = rt::guard(&raw mut value);
        match mode {
            print_mode::kHumanReadable => {
                // In human readable mode we try and print the user value.
                UnknownPrinter::PrintUserValue_Value(&mut AutodetectTypePrinter_Value(), &raw const value, out, mode);
            }
            print_mode::kSourceCode => {
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: string_view = if (*this).map_fn_name.__Cr_empty_const_13357() {
                    string_view { __data_: c"<MAPPING_FUNCTION>".as_ptr(), __size_: 18 }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(out, &FormatSpecTemplate_524292::new(c"%s(".as_ptr()), {
                        internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_c9e6e(
                            t_1.p(),
                            (*this).mapper,
                            default_name,
                        );
                        t_1.live()
                    })
                };
                let print_one = MappedPrinter_Lambda_ArbitraryImpl_bool_PrintCorpusValue_tuple_bool_Lambda_537 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                internal_ApplyIndex_1_Lambda_Lambda_54_60756(
                    MappedPrinter_Lambda_ArbitraryImpl_bool_PrintCorpusValue_tuple_bool_Lambda_542 {
                        print_one: &raw const print_one,
                    },
                );
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }
}

impl MappedPrinter_Lambda_ArbitraryImpl_f64 {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_f64(
        this: *const Self,
        corpus_value: *const tuple_f64,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut value = rt::room!(Value);
        internal_ApplyIndex_1_Lambda_Lambda_54_7a30c(
            &raw mut value,
            MappedPrinter_Lambda_ArbitraryImpl_f64_PrintCorpusValue_tuple_f64_Lambda_507 { this_: this, corpus_value },
        );
        let _value = rt::guard(&raw mut value);
        match mode {
            print_mode::kHumanReadable => {
                // In human readable mode we try and print the user value.
                UnknownPrinter::PrintUserValue_Value(&mut AutodetectTypePrinter_Value(), &raw const value, out, mode);
            }
            print_mode::kSourceCode => {
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: string_view = if (*this).map_fn_name.__Cr_empty_const_13357() {
                    string_view { __data_: c"<MAPPING_FUNCTION>".as_ptr(), __size_: 18 }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(out, &FormatSpecTemplate_524292::new(c"%s(".as_ptr()), {
                        internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_ac589(
                            t_1.p(),
                            (*this).mapper,
                            default_name,
                        );
                        t_1.live()
                    })
                };
                let print_one = MappedPrinter_Lambda_ArbitraryImpl_f64_PrintCorpusValue_tuple_f64_Lambda_537 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                internal_ApplyIndex_1_Lambda_Lambda_54_dc196(
                    MappedPrinter_Lambda_ArbitraryImpl_f64_PrintCorpusValue_tuple_f64_Lambda_542 {
                        print_one: &raw const print_one,
                    },
                );
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }
}

impl MappedPrinter_Lambda_ArbitraryImpl_string {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_string(
        this: *const Self,
        corpus_value: *const tuple_string,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut value = rt::room!(Value);
        internal_ApplyIndex_1_Lambda_Lambda_54_32ebc(
            &raw mut value,
            MappedPrinter_Lambda_ArbitraryImpl_string_PrintCorpusValue_tuple_string_Lambda_507 {
                this_: this,
                corpus_value,
            },
        );
        let _value = rt::guard(&raw mut value);
        match mode {
            print_mode::kHumanReadable => {
                // In human readable mode we try and print the user value.
                UnknownPrinter::PrintUserValue_Value(&mut AutodetectTypePrinter_Value(), &raw const value, out, mode);
            }
            print_mode::kSourceCode => {
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: string_view = if (*this).map_fn_name.__Cr_empty_const_13357() {
                    string_view { __data_: c"<MAPPING_FUNCTION>".as_ptr(), __size_: 18 }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(out, &FormatSpecTemplate_524292::new(c"%s(".as_ptr()), {
                        internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_9ca8f(
                            t_1.p(),
                            (*this).mapper,
                            default_name,
                        );
                        t_1.live()
                    })
                };
                let print_one = MappedPrinter_Lambda_ArbitraryImpl_string_PrintCorpusValue_tuple_string_Lambda_537 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                internal_ApplyIndex_1_Lambda_Lambda_54_4df8b(
                    MappedPrinter_Lambda_ArbitraryImpl_string_PrintCorpusValue_tuple_string_Lambda_542 {
                        print_one: &raw const print_one,
                    },
                );
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }
}

impl MappedPrinter_Lambda_116f {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_variant_Flag_Flag(
        this: *const Self,
        corpus_value: *const tuple_variant_Flag_Flag,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = internal_ApplyIndex_1_Lambda_Lambda_54_52feb(
            MappedPrinter_Lambda_116f_PrintCorpusValue_tuple_variant_Flag_Flag_Lambda_507 { this_: this, corpus_value },
        );
        match mode {
            print_mode::kHumanReadable => {
                // In human readable mode we try and print the user value.
                UnknownPrinter::PrintUserValue_Flags(&mut AutodetectTypePrinter_Flags(), &raw const value, out, mode);
            }
            print_mode::kSourceCode => {
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: string_view = if (*this).map_fn_name.__Cr_empty_const_13357() {
                    string_view { __data_: c"<MAPPING_FUNCTION>".as_ptr(), __size_: 18 }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(out, &FormatSpecTemplate_524292::new(c"%s(".as_ptr()), {
                        internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_4dd99(
                            t_1.p(),
                            (*this).mapper,
                            default_name,
                        );
                        t_1.live()
                    })
                };
                let print_one = MappedPrinter_Lambda_116f_PrintCorpusValue_tuple_variant_Flag_Flag_Lambda_537 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                internal_ApplyIndex_1_Lambda_Lambda_54_6e0de(
                    MappedPrinter_Lambda_116f_PrintCorpusValue_tuple_variant_Flag_Flag_Lambda_542 {
                        print_one: &raw const print_one,
                    },
                );
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }
}

impl internal_MappedPrinter_Lambda_InRangeImpl_i8_f3bdf {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_i8(
        this: *const Self,
        corpus_value: *const tuple_i8,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = internal_ApplyIndex_1_Lambda_Lambda_54_114f8(
            internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_507_c2072 {
                this_: this,
                corpus_value,
            },
        );
        match mode {
            print_mode::kHumanReadable => {
                // In human readable mode we try and print the user value.
                IntegralPrinter::PrintUserValue_u8(&AutodetectTypePrinter_u8(), value, out, mode);
            }
            print_mode::kSourceCode => 'switch: {
                if (*this).map_fn_name.__Cr_empty_const_13357() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    IntegralPrinter::PrintUserValue_u8(&AutodetectTypePrinter_u8(), value, out, mode);
                    break 'switch;
                }
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: string_view = if (*this).map_fn_name.__Cr_empty_const_13357() {
                    string_view { __data_: c"<MAPPING_FUNCTION>".as_ptr(), __size_: 18 }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(out, &FormatSpecTemplate_524292::new(c"%s(".as_ptr()), {
                        internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_aa88f(
                            t_1.p(),
                            (*this).mapper,
                            default_name,
                        );
                        t_1.live()
                    })
                };
                let print_one =
                    internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_537_b63f7 {
                        out: &raw mut out,
                        this_: this,
                        corpus_value,
                        mode: &raw mut mode,
                    };
                internal_ApplyIndex_1_Lambda_Lambda_54_ae87b(
                    internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_542_ecf74 {
                        print_one: &raw const print_one,
                    },
                );
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }
}

impl internal_MappedPrinter_Lambda_InRangeImpl_i8_6c4ec {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_i8(
        this: *const Self,
        corpus_value: *const tuple_i8,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = internal_ApplyIndex_1_Lambda_Lambda_54_fc064(
            internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_507_e1314 {
                this_: this,
                corpus_value,
            },
        );
        match mode {
            print_mode::kHumanReadable => {
                // In human readable mode we try and print the user value.
                IntegralPrinter::PrintUserValue_u16(&AutodetectTypePrinter_u16(), value, out, mode);
            }
            print_mode::kSourceCode => 'switch: {
                if (*this).map_fn_name.__Cr_empty_const_13357() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    IntegralPrinter::PrintUserValue_u16(&AutodetectTypePrinter_u16(), value, out, mode);
                    break 'switch;
                }
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: string_view = if (*this).map_fn_name.__Cr_empty_const_13357() {
                    string_view { __data_: c"<MAPPING_FUNCTION>".as_ptr(), __size_: 18 }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(out, &FormatSpecTemplate_524292::new(c"%s(".as_ptr()), {
                        internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_34782(
                            t_1.p(),
                            (*this).mapper,
                            default_name,
                        );
                        t_1.live()
                    })
                };
                let print_one =
                    internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_537_126e1 {
                        out: &raw mut out,
                        this_: this,
                        corpus_value,
                        mode: &raw mut mode,
                    };
                internal_ApplyIndex_1_Lambda_Lambda_54_cbee8(
                    internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_542_5a032 {
                        print_one: &raw const print_one,
                    },
                );
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }
}

impl MappedPrinter_Lambda_c74d {
    #[inline]
    pub unsafe fn PrintCorpusValue_24af(
        this: *const Self,
        corpus_value: *const tuple_e895,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value =
            internal_ApplyIndex_1_Lambda_Lambda_54_46f8e(MappedPrinter_Lambda_c74d_PrintCorpusValue_24af_Lambda_507 {
                this_: this,
                corpus_value,
            });
        match mode {
            print_mode::kHumanReadable => {
                // In human readable mode we try and print the user value.
                IntegralPrinter::PrintUserValue_u16(&AutodetectTypePrinter_u16(), value, out, mode);
            }
            print_mode::kSourceCode => 'switch: {
                if (*this).map_fn_name.__Cr_empty_const_13357() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    IntegralPrinter::PrintUserValue_u16(&AutodetectTypePrinter_u16(), value, out, mode);
                    break 'switch;
                }
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: string_view = if (*this).map_fn_name.__Cr_empty_const_13357() {
                    string_view { __data_: c"<MAPPING_FUNCTION>".as_ptr(), __size_: 18 }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(out, &FormatSpecTemplate_524292::new(c"%s(".as_ptr()), {
                        internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_34782(
                            t_1.p(),
                            (*this).mapper,
                            default_name,
                        );
                        t_1.live()
                    })
                };
                let print_one = MappedPrinter_Lambda_c74d_PrintCorpusValue_24af_Lambda_537 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                internal_ApplyIndex_1_Lambda_Lambda_54_4cc78(
                    MappedPrinter_Lambda_c74d_PrintCorpusValue_24af_Lambda_542 { print_one: &raw const print_one },
                );
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }
}

impl MappedPrinter_Lambda_9663 {
    #[inline]
    pub unsafe fn PrintCorpusValue_25f3(
        this: *const Self,
        corpus_value: *const tuple_e895,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value =
            internal_ApplyIndex_1_Lambda_Lambda_54_e24b8(MappedPrinter_Lambda_9663_PrintCorpusValue_25f3_Lambda_507 {
                this_: this,
                corpus_value,
            });
        match mode {
            print_mode::kHumanReadable => {
                // In human readable mode we try and print the user value.
                IntegralPrinter::PrintUserValue_u8(&AutodetectTypePrinter_u8(), value, out, mode);
            }
            print_mode::kSourceCode => 'switch: {
                if (*this).map_fn_name.__Cr_empty_const_13357() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    IntegralPrinter::PrintUserValue_u8(&AutodetectTypePrinter_u8(), value, out, mode);
                    break 'switch;
                }
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: string_view = if (*this).map_fn_name.__Cr_empty_const_13357() {
                    string_view { __data_: c"<MAPPING_FUNCTION>".as_ptr(), __size_: 18 }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(out, &FormatSpecTemplate_524292::new(c"%s(".as_ptr()), {
                        internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_aa88f(
                            t_1.p(),
                            (*this).mapper,
                            default_name,
                        );
                        t_1.live()
                    })
                };
                let print_one = MappedPrinter_Lambda_9663_PrintCorpusValue_25f3_Lambda_537 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                internal_ApplyIndex_1_Lambda_Lambda_54_c838f(
                    MappedPrinter_Lambda_9663_PrintCorpusValue_25f3_Lambda_542 { print_one: &raw const print_one },
                );
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }
}

impl MappedPrinter_Lambda_ArbitraryImpl_u32 {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_u32(
        this: *const Self,
        corpus_value: *const tuple_u32,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = internal_ApplyIndex_1_Lambda_Lambda_54_418de(
            MappedPrinter_Lambda_ArbitraryImpl_u32_PrintCorpusValue_tuple_u32_Lambda_507 { this_: this, corpus_value },
        );
        match mode {
            print_mode::kHumanReadable => {
                // In human readable mode we try and print the user value.
                CustomPrinter::PrintUserValue_Float32_void(
                    &mut AutodetectTypePrinter_Float32(),
                    &raw const value,
                    out,
                    mode,
                );
            }
            print_mode::kSourceCode => 'switch: {
                if (*this).map_fn_name.__Cr_empty_const_13357() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    CustomPrinter::PrintUserValue_Float32_void(
                        &mut AutodetectTypePrinter_Float32(),
                        &raw const value,
                        out,
                        mode,
                    );
                    break 'switch;
                }
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: string_view = if (*this).map_fn_name.__Cr_empty_const_13357() {
                    string_view { __data_: c"<MAPPING_FUNCTION>".as_ptr(), __size_: 18 }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(out, &FormatSpecTemplate_524292::new(c"%s(".as_ptr()), {
                        internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_e7aa6(
                            t_1.p(),
                            (*this).mapper,
                            default_name,
                        );
                        t_1.live()
                    })
                };
                let print_one = MappedPrinter_Lambda_ArbitraryImpl_u32_PrintCorpusValue_tuple_u32_Lambda_537 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                internal_ApplyIndex_1_Lambda_Lambda_54_2026f(
                    MappedPrinter_Lambda_ArbitraryImpl_u32_PrintCorpusValue_tuple_u32_Lambda_542 {
                        print_one: &raw const print_one,
                    },
                );
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }
}

impl MappedPrinter_Lambda_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_i32(
        this: *const Self,
        corpus_value: *const tuple_i32,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = internal_ApplyIndex_1_Lambda_Lambda_54_da31b(
            MappedPrinter_Lambda_InRangeImpl_i32_PrintCorpusValue_tuple_i32_Lambda_507 { this_: this, corpus_value },
        );
        match mode {
            print_mode::kHumanReadable => {
                // In human readable mode we try and print the user value.
                IntegralPrinter::PrintUserValue_bool(&AutodetectTypePrinter_bool(), value, out, mode);
            }
            print_mode::kSourceCode => 'switch: {
                if (*this).map_fn_name.__Cr_empty_const_13357() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    IntegralPrinter::PrintUserValue_bool(&AutodetectTypePrinter_bool(), value, out, mode);
                    break 'switch;
                }
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: string_view = if (*this).map_fn_name.__Cr_empty_const_13357() {
                    string_view { __data_: c"<MAPPING_FUNCTION>".as_ptr(), __size_: 18 }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(out, &FormatSpecTemplate_524292::new(c"%s(".as_ptr()), {
                        internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_226ac(
                            t_1.p(),
                            (*this).mapper,
                            default_name,
                        );
                        t_1.live()
                    })
                };
                let print_one = MappedPrinter_Lambda_InRangeImpl_i32_PrintCorpusValue_tuple_i32_Lambda_537 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                internal_ApplyIndex_1_Lambda_Lambda_54_31db3(
                    MappedPrinter_Lambda_InRangeImpl_i32_PrintCorpusValue_tuple_i32_Lambda_542 {
                        print_one: &raw const print_one,
                    },
                );
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }
}

impl MappedPrinter_Lambda_a1cf {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_array_i32_4(
        this: *const Self,
        corpus_value: *const tuple_array_i32_4,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = internal_ApplyIndex_1_Lambda_Lambda_54_19dae(
            MappedPrinter_Lambda_a1cf_PrintCorpusValue_tuple_array_i32_4_Lambda_507 { this_: this, corpus_value },
        );
        match mode {
            print_mode::kHumanReadable => {
                // In human readable mode we try and print the user value.
                CustomPrinter::PrintUserValue_Simd128_void(
                    &mut AutodetectTypePrinter_Simd128(),
                    &raw const value,
                    out,
                    mode,
                );
            }
            print_mode::kSourceCode => 'switch: {
                if (*this).map_fn_name.__Cr_empty_const_13357() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    CustomPrinter::PrintUserValue_Simd128_void(
                        &mut AutodetectTypePrinter_Simd128(),
                        &raw const value,
                        out,
                        mode,
                    );
                    break 'switch;
                }
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: string_view = if (*this).map_fn_name.__Cr_empty_const_13357() {
                    string_view { __data_: c"<MAPPING_FUNCTION>".as_ptr(), __size_: 18 }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(out, &FormatSpecTemplate_524292::new(c"%s(".as_ptr()), {
                        internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_17ab5(
                            t_1.p(),
                            (*this).mapper,
                            default_name,
                        );
                        t_1.live()
                    })
                };
                let print_one = MappedPrinter_Lambda_a1cf_PrintCorpusValue_tuple_array_i32_4_Lambda_537 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                internal_ApplyIndex_1_Lambda_Lambda_54_24c34(
                    MappedPrinter_Lambda_a1cf_PrintCorpusValue_tuple_array_i32_4_Lambda_542 {
                        print_one: &raw const print_one,
                    },
                );
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }
}

impl MappedPrinter_Lambda_6af3 {
    #[inline]
    pub unsafe fn PrintCorpusValue_de7b(
        this: *const Self,
        corpus_value: *const tuple_cefd,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value =
            internal_ApplyIndex_13_Lambda_Lambda_54_3e674(MappedPrinter_Lambda_6af3_PrintCorpusValue_de7b_Lambda_507 {
                this_: this,
                corpus_value,
            });
        match mode {
            print_mode::kHumanReadable => {
                // In human readable mode we try and print the user value.
                AutodetectAggregatePrinter::PrintUserValue_FuzzExtMulPairwiseTree(
                    &mut AutodetectTypePrinter_FuzzExtMulPairwiseTree(),
                    &raw const value,
                    out,
                    mode,
                );
            }
            print_mode::kSourceCode => 'switch: {
                if (*this).map_fn_name.__Cr_empty_const_13357() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    AutodetectAggregatePrinter::PrintUserValue_FuzzExtMulPairwiseTree(
                        &mut AutodetectTypePrinter_FuzzExtMulPairwiseTree(),
                        &raw const value,
                        out,
                        mode,
                    );
                    break 'switch;
                }
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: string_view = if (*this).map_fn_name.__Cr_empty_const_13357() {
                    string_view { __data_: c"<MAPPING_FUNCTION>".as_ptr(), __size_: 18 }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(out, &FormatSpecTemplate_524292::new(c"%s(".as_ptr()), {
                        internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_0d965(
                            t_1.p(),
                            (*this).mapper,
                            default_name,
                        );
                        t_1.live()
                    })
                };
                let print_one = MappedPrinter_Lambda_6af3_PrintCorpusValue_de7b_Lambda_537 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                internal_ApplyIndex_13_Lambda_Lambda_54_ea417(
                    MappedPrinter_Lambda_6af3_PrintCorpusValue_de7b_Lambda_542 { print_one: &raw const print_one },
                );
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }
}

impl MappedPrinter_Lambda_83de {
    #[inline]
    pub unsafe fn PrintCorpusValue_5263(
        this: *const Self,
        corpus_value: *const tuple_tuple_ElementOfImplCorpusType,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value =
            internal_ApplyIndex_1_Lambda_Lambda_54_ce686(MappedPrinter_Lambda_83de_PrintCorpusValue_5263_Lambda_507 {
                this_: this,
                corpus_value,
            });
        match mode {
            print_mode::kHumanReadable => {
                // In human readable mode we try and print the user value.
                UnknownPrinter::PrintUserValue_ValType(
                    &mut AutodetectTypePrinter_ValType(),
                    &raw const value,
                    out,
                    mode,
                );
            }
            print_mode::kSourceCode => {
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: string_view = if (*this).map_fn_name.__Cr_empty_const_13357() {
                    string_view { __data_: c"<MAPPING_FUNCTION>".as_ptr(), __size_: 18 }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(out, &FormatSpecTemplate_524292::new(c"%s(".as_ptr()), {
                        internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_5b06c(
                            t_1.p(),
                            (*this).mapper,
                            default_name,
                        );
                        t_1.live()
                    })
                };
                let print_one = MappedPrinter_Lambda_83de_PrintCorpusValue_5263_Lambda_537 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                internal_ApplyIndex_1_Lambda_Lambda_54_7943a(
                    MappedPrinter_Lambda_83de_PrintCorpusValue_5263_Lambda_542 { print_one: &raw const print_one },
                );
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }
}

impl MappedPrinter_Lambda_8b28 {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_i32_i32_tuple_i32(
        this: *const Self,
        corpus_value: *const tuple_i32_i32_tuple_i32,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = internal_ApplyIndex_3_Lambda_Lambda_54_7c1ce(
            MappedPrinter_Lambda_8b28_PrintCorpusValue_tuple_i32_i32_tuple_i32_Lambda_507 { this_: this, corpus_value },
        );
        match mode {
            print_mode::kHumanReadable => {
                // In human readable mode we try and print the user value.
                AutodetectAggregatePrinter::PrintUserValue_FuzzBinopOp(
                    &mut AutodetectTypePrinter_FuzzBinopOp(),
                    &raw const value,
                    out,
                    mode,
                );
            }
            print_mode::kSourceCode => 'switch: {
                if (*this).map_fn_name.__Cr_empty_const_13357() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    AutodetectAggregatePrinter::PrintUserValue_FuzzBinopOp(
                        &mut AutodetectTypePrinter_FuzzBinopOp(),
                        &raw const value,
                        out,
                        mode,
                    );
                    break 'switch;
                }
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: string_view = if (*this).map_fn_name.__Cr_empty_const_13357() {
                    string_view { __data_: c"<MAPPING_FUNCTION>".as_ptr(), __size_: 18 }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(out, &FormatSpecTemplate_524292::new(c"%s(".as_ptr()), {
                        internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_16774(
                            t_1.p(),
                            (*this).mapper,
                            default_name,
                        );
                        t_1.live()
                    })
                };
                let print_one = MappedPrinter_Lambda_8b28_PrintCorpusValue_tuple_i32_i32_tuple_i32_Lambda_537 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                internal_ApplyIndex_3_Lambda_Lambda_54_d625e(
                    MappedPrinter_Lambda_8b28_PrintCorpusValue_tuple_i32_i32_tuple_i32_Lambda_542 {
                        print_one: &raw const print_one,
                    },
                );
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }
}

impl MappedPrinter_Lambda_4ce7 {
    #[inline]
    pub unsafe fn PrintCorpusValue_ab1f(
        this: *const Self,
        corpus_value: *const tuple_7caf,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value =
            internal_ApplyIndex_3_Lambda_Lambda_54_1fb89(MappedPrinter_Lambda_4ce7_PrintCorpusValue_ab1f_Lambda_507 {
                this_: this,
                corpus_value,
            });
        match mode {
            print_mode::kHumanReadable => {
                // In human readable mode we try and print the user value.
                UnknownPrinter::PrintUserValue_RefType(
                    &mut AutodetectTypePrinter_RefType(),
                    &raw const value,
                    out,
                    mode,
                );
            }
            print_mode::kSourceCode => {
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: string_view = if (*this).map_fn_name.__Cr_empty_const_13357() {
                    string_view { __data_: c"<MAPPING_FUNCTION>".as_ptr(), __size_: 18 }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(out, &FormatSpecTemplate_524292::new(c"%s(".as_ptr()), {
                        internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_769b6(
                            t_1.p(),
                            (*this).mapper,
                            default_name,
                        );
                        t_1.live()
                    })
                };
                let print_one = MappedPrinter_Lambda_4ce7_PrintCorpusValue_ab1f_Lambda_537 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                internal_ApplyIndex_3_Lambda_Lambda_54_b7848(
                    MappedPrinter_Lambda_4ce7_PrintCorpusValue_ab1f_Lambda_542 { print_one: &raw const print_one },
                );
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }
}

impl MappedPrinter_Lambda_1552 {
    #[inline]
    pub unsafe fn PrintCorpusValue_c6f4(
        this: *const Self,
        corpus_value: *const tuple_d73d,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut value = rt::room!(SubType);
        internal_ApplyIndex_3_Lambda_Lambda_54_75ea9(
            &raw mut value,
            MappedPrinter_Lambda_1552_PrintCorpusValue_c6f4_Lambda_507 { this_: this, corpus_value },
        );
        let _value = rt::guard(&raw mut value);
        match mode {
            print_mode::kHumanReadable => {
                // In human readable mode we try and print the user value.
                UnknownPrinter::PrintUserValue_SubType(
                    &mut AutodetectTypePrinter_SubType(),
                    &raw const value,
                    out,
                    mode,
                );
            }
            print_mode::kSourceCode => {
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: string_view = if (*this).map_fn_name.__Cr_empty_const_13357() {
                    string_view { __data_: c"<MAPPING_FUNCTION>".as_ptr(), __size_: 18 }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(out, &FormatSpecTemplate_524292::new(c"%s(".as_ptr()), {
                        internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_6d7fe(
                            t_1.p(),
                            (*this).mapper,
                            default_name,
                        );
                        t_1.live()
                    })
                };
                let print_one = MappedPrinter_Lambda_1552_PrintCorpusValue_c6f4_Lambda_537 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                internal_ApplyIndex_3_Lambda_Lambda_54_4630b(
                    MappedPrinter_Lambda_1552_PrintCorpusValue_c6f4_Lambda_542 { print_one: &raw const print_one },
                );
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }
}

impl MappedPrinter_Lambda_82ab {
    #[inline]
    pub unsafe fn PrintCorpusValue_6e1b(
        this: *const Self,
        corpus_value: *const tuple_8365,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value =
            internal_ApplyIndex_1_Lambda_Lambda_54_69bbe(MappedPrinter_Lambda_82ab_PrintCorpusValue_6e1b_Lambda_507 {
                this_: this,
                corpus_value,
            });
        match mode {
            print_mode::kHumanReadable => {
                // In human readable mode we try and print the user value.
                UnknownPrinter::PrintUserValue_ValType(
                    &mut AutodetectTypePrinter_ValType(),
                    &raw const value,
                    out,
                    mode,
                );
            }
            print_mode::kSourceCode => {
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: string_view = if (*this).map_fn_name.__Cr_empty_const_13357() {
                    string_view { __data_: c"<MAPPING_FUNCTION>".as_ptr(), __size_: 18 }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(out, &FormatSpecTemplate_524292::new(c"%s(".as_ptr()), {
                        internal_GetFunctionName_Lambda_Lambda_ref_string_view_482_067a3(
                            t_1.p(),
                            (*this).mapper,
                            default_name,
                        );
                        t_1.live()
                    })
                };
                let print_one = MappedPrinter_Lambda_82ab_PrintCorpusValue_6e1b_Lambda_537 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                internal_ApplyIndex_1_Lambda_Lambda_54_4ea64(
                    MappedPrinter_Lambda_82ab_PrintCorpusValue_6e1b_Lambda_542 { print_one: &raw const print_one },
                );
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }
}

impl MappedPrinter_fn_b300 {
    #[inline]
    pub unsafe fn PrintCorpusValue_6629(
        this: *const Self,
        corpus_value: *const tuple_list_tuple_string_CopyableAny,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut value = rt::room!(Value);
        internal_ApplyIndex_1_Lambda_Lambda_54_a63da(
            &raw mut value,
            MappedPrinter_fn_b300_PrintCorpusValue_6629_Lambda_507 { this_: this, corpus_value },
        );
        let _value = rt::guard(&raw mut value);
        match mode {
            print_mode::kHumanReadable => {
                // In human readable mode we try and print the user value.
                UnknownPrinter::PrintUserValue_Value(&mut AutodetectTypePrinter_Value(), &raw const value, out, mode);
            }
            print_mode::kSourceCode => {
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: string_view = if (*this).map_fn_name.__Cr_empty_const_13357() {
                    string_view { __data_: c"<MAPPING_FUNCTION>".as_ptr(), __size_: 18 }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(out, &FormatSpecTemplate_524292::new(c"%s(".as_ptr()), {
                        internal_GetFunctionName_fn_fn_ref_string_view_482_7ebdb(
                            t_1.p(),
                            *(*this).mapper,
                            default_name,
                        );
                        t_1.live()
                    })
                };
                let print_one = MappedPrinter_fn_b300_PrintCorpusValue_6629_Lambda_537 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                internal_ApplyIndex_1_Lambda_Lambda_54_651ac(MappedPrinter_fn_b300_PrintCorpusValue_6629_Lambda_542 {
                    print_one: &raw const print_one,
                });
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }
}

impl MappedPrinter_fn_e17f {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_list_CopyableAny(
        this: *const Self,
        corpus_value: *const tuple_list_CopyableAny,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut value = rt::room!(Value);
        internal_ApplyIndex_1_Lambda_Lambda_54_4f8ef(
            &raw mut value,
            MappedPrinter_fn_e17f_PrintCorpusValue_tuple_list_CopyableAny_Lambda_507 { this_: this, corpus_value },
        );
        let _value = rt::guard(&raw mut value);
        match mode {
            print_mode::kHumanReadable => {
                // In human readable mode we try and print the user value.
                UnknownPrinter::PrintUserValue_Value(&mut AutodetectTypePrinter_Value(), &raw const value, out, mode);
            }
            print_mode::kSourceCode => {
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: string_view = if (*this).map_fn_name.__Cr_empty_const_13357() {
                    string_view { __data_: c"<MAPPING_FUNCTION>".as_ptr(), __size_: 18 }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(out, &FormatSpecTemplate_524292::new(c"%s(".as_ptr()), {
                        internal_GetFunctionName_fn_fn_ref_string_view_482_635c2(
                            t_1.p(),
                            *(*this).mapper,
                            default_name,
                        );
                        t_1.live()
                    })
                };
                let print_one = MappedPrinter_fn_e17f_PrintCorpusValue_tuple_list_CopyableAny_Lambda_537 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                internal_ApplyIndex_1_Lambda_Lambda_54_de5d5(
                    MappedPrinter_fn_e17f_PrintCorpusValue_tuple_list_CopyableAny_Lambda_542 {
                        print_one: &raw const print_one,
                    },
                );
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }
}

impl MappedPrinter_fn_Domain_Value {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_CopyableAny(
        this: *const Self,
        corpus_value: *const tuple_CopyableAny,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut value = rt::room!(string);
        internal_ApplyIndex_1_Lambda_Lambda_54_ba1de(
            &raw mut value,
            MappedPrinter_fn_Domain_Value_PrintCorpusValue_tuple_CopyableAny_Lambda_507 { this_: this, corpus_value },
        );
        let _value = rt::guard(&raw mut value);
        match mode {
            print_mode::kHumanReadable => {
                // In human readable mode we try and print the user value.
                AutodetectTypePrinter_string().PrintUserValue_string(&raw const value, out, mode);
            }
            print_mode::kSourceCode => {
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: string_view = if (*this).map_fn_name.__Cr_empty_const_13357() {
                    string_view { __data_: c"<MAPPING_FUNCTION>".as_ptr(), __size_: 18 }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(out, &FormatSpecTemplate_524292::new(c"%s(".as_ptr()), {
                        internal_GetFunctionName_fn_fn_ref_string_view_482_16eb0(
                            t_1.p(),
                            *(*this).mapper,
                            default_name,
                        );
                        t_1.live()
                    })
                };
                let print_one = MappedPrinter_fn_Domain_Value_PrintCorpusValue_tuple_CopyableAny_Lambda_537 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                internal_ApplyIndex_1_Lambda_Lambda_54_ad818(
                    MappedPrinter_fn_Domain_Value_PrintCorpusValue_tuple_CopyableAny_Lambda_542 {
                        print_one: &raw const print_one,
                    },
                );
                Format(out, &FormatSpecTemplate::new(c")".as_ptr()));
            }
            _ => {}
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_c74d_PrintCorpusValue_24af_Lambda_507 {
    pub this_: *const MappedPrinter_Lambda_c74d,
    pub corpus_value: *const tuple_e895,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_9663_PrintCorpusValue_25f3_Lambda_507 {
    pub this_: *const MappedPrinter_Lambda_9663,
    pub corpus_value: *const tuple_e895,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_4ce7_PrintCorpusValue_ab1f_Lambda_507 {
    pub this_: *const MappedPrinter_Lambda_4ce7,
    pub corpus_value: *const tuple_7caf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_ArbitraryImpl_u32_PrintCorpusValue_tuple_u32_Lambda_507 {
    pub this_: *const MappedPrinter_Lambda_ArbitraryImpl_u32,
    pub corpus_value: *const tuple_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_82ab_PrintCorpusValue_6e1b_Lambda_507 {
    pub this_: *const MappedPrinter_Lambda_82ab,
    pub corpus_value: *const tuple_8365,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_507_c2072 {
    pub this_: *const internal_MappedPrinter_Lambda_InRangeImpl_i8_f3bdf,
    pub corpus_value: *const tuple_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_507_e1314 {
    pub this_: *const internal_MappedPrinter_Lambda_InRangeImpl_i8_6c4ec,
    pub corpus_value: *const tuple_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_fn_Domain_Value_PrintCorpusValue_tuple_CopyableAny_Lambda_507 {
    pub this_: *const MappedPrinter_fn_Domain_Value,
    pub corpus_value: *const tuple_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_6af3_PrintCorpusValue_de7b_Lambda_507 {
    pub this_: *const MappedPrinter_Lambda_6af3,
    pub corpus_value: *const tuple_cefd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_fn_b300_PrintCorpusValue_6629_Lambda_507 {
    pub this_: *const MappedPrinter_fn_b300,
    pub corpus_value: *const tuple_list_tuple_string_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_83de_PrintCorpusValue_5263_Lambda_507 {
    pub this_: *const MappedPrinter_Lambda_83de,
    pub corpus_value: *const tuple_tuple_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_116f_PrintCorpusValue_tuple_variant_Flag_Flag_Lambda_507 {
    pub this_: *const MappedPrinter_Lambda_116f,
    pub corpus_value: *const tuple_variant_Flag_Flag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_fn_e17f_PrintCorpusValue_tuple_list_CopyableAny_Lambda_507 {
    pub this_: *const MappedPrinter_fn_e17f,
    pub corpus_value: *const tuple_list_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_InRangeImpl_i32_PrintCorpusValue_tuple_i32_Lambda_507 {
    pub this_: *const MappedPrinter_Lambda_InRangeImpl_i32,
    pub corpus_value: *const tuple_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_ArbitraryImpl_string_PrintCorpusValue_tuple_string_Lambda_507 {
    pub this_: *const MappedPrinter_Lambda_ArbitraryImpl_string,
    pub corpus_value: *const tuple_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_1552_PrintCorpusValue_c6f4_Lambda_507 {
    pub this_: *const MappedPrinter_Lambda_1552,
    pub corpus_value: *const tuple_d73d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_8b28_PrintCorpusValue_tuple_i32_i32_tuple_i32_Lambda_507 {
    pub this_: *const MappedPrinter_Lambda_8b28,
    pub corpus_value: *const tuple_i32_i32_tuple_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_ArbitraryImpl_bool_PrintCorpusValue_tuple_bool_Lambda_507 {
    pub this_: *const MappedPrinter_Lambda_ArbitraryImpl_bool,
    pub corpus_value: *const tuple_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_a1cf_PrintCorpusValue_tuple_array_i32_4_Lambda_507 {
    pub this_: *const MappedPrinter_Lambda_a1cf,
    pub corpus_value: *const tuple_array_i32_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_ArbitraryImpl_f64_PrintCorpusValue_tuple_f64_Lambda_507 {
    pub this_: *const MappedPrinter_Lambda_ArbitraryImpl_f64,
    pub corpus_value: *const tuple_f64,
}

impl MappedPrinter_Lambda_ArbitraryImpl_bool_PrintCorpusValue_tuple_bool_Lambda_507 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut Value, this: *const Self, I: integral_constant_usize_0) {
        ArbitraryJsonPrimitive_bool_Lambda::call(
            ret,
            (*(*this).this_).mapper,
            DomainBase_ArbitraryImpl_bool_bool::GetValue(
                get_0_ArbitraryImpl_bool_1094((*(*this).this_).inner) as *const DomainBase_ArbitraryImpl_bool_bool,
                *get_0_bool_1094((*this).corpus_value),
            ),
        );
    }
}

impl MappedPrinter_Lambda_ArbitraryImpl_f64_PrintCorpusValue_tuple_f64_Lambda_507 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut Value, this: *const Self, I: integral_constant_usize_0) {
        ArbitraryJsonPrimitive_f64_Lambda::call(
            ret,
            (*(*this).this_).mapper,
            DomainBase_ArbitraryImpl_f64_f64::GetValue(
                get_0_ArbitraryImpl_f64_1094((*(*this).this_).inner) as *const DomainBase_ArbitraryImpl_f64_f64,
                *get_0_f64_1094((*this).corpus_value),
            ),
        );
    }
}

impl MappedPrinter_Lambda_ArbitraryImpl_string_PrintCorpusValue_tuple_string_Lambda_507 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut Value, this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, string);
            ArbitraryJsonPrimitive_string_Lambda::call(ret, (*(*this).this_).mapper, {
                ContainerOfImplBase_80f1::GetValue(
                    t_1.p(),
                    get_0_ArbitraryImpl_string_1094((*(*this).this_).inner) as *const ContainerOfImplBase_80f1,
                    get_0_string_1094((*this).corpus_value),
                );
                t_1.live()
            });
        }
    }
}

impl MappedPrinter_Lambda_116f_PrintCorpusValue_tuple_variant_Flag_Flag_Lambda_507 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> Flags {
        ArbitraryFlags_Lambda_54::call_Flag(
            (*(*this).this_).mapper,
            OneOfImpl_9ab7::GetValue(
                get_0_daad((*(*this).this_).inner),
                get_0_variant_Flag_Flag_1094((*this).corpus_value),
            ),
        )
    }
}

impl internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_507_e1314 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> u16 {
        ArbitraryBytes_u16_Lambda::call(
            (*(*this).this_).mapper,
            DomainBase_InRangeImpl_i8_i8::GetValue(
                get_0_InRangeImpl_i8_1094((*(*this).this_).inner) as *const DomainBase_InRangeImpl_i8_i8,
                *get_0_i8_1094((*this).corpus_value),
            ),
        )
    }
}

impl internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_507_c2072 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> u8 {
        ArbitraryBytes_u8_Lambda::call(
            (*(*this).this_).mapper,
            DomainBase_InRangeImpl_i8_i8::GetValue(
                get_0_InRangeImpl_i8_1094((*(*this).this_).inner) as *const DomainBase_InRangeImpl_i8_i8,
                *get_0_i8_1094((*this).corpus_value),
            ),
        )
    }
}

impl MappedPrinter_Lambda_9663_PrintCorpusValue_25f3_Lambda_507 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> u8 {
        ArbitraryBytes_u8_Lambda::call(
            (*(*this).this_).mapper,
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8::GetValue(
                get_0_c635((*(*this).this_).inner),
                get_0_7dbe((*this).corpus_value),
            ),
        )
    }
}

impl MappedPrinter_Lambda_c74d_PrintCorpusValue_24af_Lambda_507 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> u16 {
        ArbitraryBytes_u16_Lambda::call(
            (*(*this).this_).mapper,
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8::GetValue(
                get_0_c635((*(*this).this_).inner),
                get_0_7dbe((*this).corpus_value),
            ),
        )
    }
}

impl MappedPrinter_Lambda_ArbitraryImpl_u32_PrintCorpusValue_tuple_u32_Lambda_507 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> Float32 {
        ArbitraryFloat32_Lambda_277::call(
            (*(*this).this_).mapper,
            DomainBase_ArbitraryImpl_u32_u32::GetValue(
                get_0_ArbitraryImpl_u32_1094((*(*this).this_).inner) as *const DomainBase_ArbitraryImpl_u32_u32,
                *get_0_u32_1094((*this).corpus_value),
            ),
        )
    }
}

impl MappedPrinter_Lambda_InRangeImpl_i32_PrintCorpusValue_tuple_i32_Lambda_507 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> bool {
        ArbitraryBinopStructure_Lambda::call(
            (*(*this).this_).mapper,
            DomainBase_InRangeImpl_i32_i32::GetValue(
                get_0_InRangeImpl_i32_1094((*(*this).this_).inner) as *const DomainBase_InRangeImpl_i32_i32,
                *get_0_i32_1094((*this).corpus_value),
            ),
        )
    }
}

impl MappedPrinter_Lambda_a1cf_PrintCorpusValue_tuple_array_i32_4_Lambda_507 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> Simd128 {
        ArbitrarySimd_Lambda_651::call(
            (*(*this).this_).mapper,
            AggregateOfImpl_array_i32_4_0_8b08::GetValue(
                get_0_7208((*(*this).this_).inner),
                *get_0_array_i32_4_1094((*this).corpus_value),
            ),
        )
    }
}

impl MappedPrinter_Lambda_6af3_PrintCorpusValue_de7b_Lambda_507 {
    #[inline]
    pub unsafe fn call_ed9b(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
        I_4: integral_constant_usize_3,
        I_5: integral_constant_usize_4,
        I_6: integral_constant_usize_5,
        I_7: integral_constant_usize_6,
        I_8: integral_constant_usize_7,
        I_9: integral_constant_usize_8,
        I_10: integral_constant_usize_9,
        I_11: integral_constant_usize_10,
        I_12: integral_constant_usize_11,
        I_13: integral_constant_usize_12,
    ) -> FuzzExtMulPairwiseTree {
        ExtMulPairwiseTree_Lambda::call(
            (*(*this).this_).mapper,
            ElementOfImpl_WasmOpcode::GetValue(get_0_3260((*(*this).this_).inner), *get_0_59d6((*this).corpus_value)),
            ElementOfImpl_WasmOpcode::GetValue(get_1_ab47((*(*this).this_).inner), *get_1_7298((*this).corpus_value)),
            DomainBase_InRangeImpl_u8_u8::GetValue(
                get_2_ae75((*(*this).this_).inner) as *const DomainBase_InRangeImpl_u8_u8,
                *get_2_025d((*this).corpus_value),
            ),
            DomainBase_InRangeImpl_u8_u8::GetValue(
                get_3_b773((*(*this).this_).inner) as *const DomainBase_InRangeImpl_u8_u8,
                *get_3_1b65((*this).corpus_value),
            ),
            ElementOfImpl_WasmOpcode::GetValue(get_4_3452((*(*this).this_).inner), *get_4_c576((*this).corpus_value)),
            ElementOfImpl_WasmOpcode::GetValue(get_5_cf17((*(*this).this_).inner), *get_5_c81b((*this).corpus_value)),
            DomainBase_InRangeImpl_u8_u8::GetValue(
                get_6_da95((*(*this).this_).inner) as *const DomainBase_InRangeImpl_u8_u8,
                *get_6_fbc9((*this).corpus_value),
            ),
            DomainBase_InRangeImpl_u8_u8::GetValue(
                get_7_b030((*(*this).this_).inner) as *const DomainBase_InRangeImpl_u8_u8,
                *get_7_e085((*this).corpus_value),
            ),
            ElementOfImpl_WasmOpcode::GetValue(get_8_2551((*(*this).this_).inner), *get_8_62d7((*this).corpus_value)),
            DomainBase_InRangeImpl_u8_u8::GetValue(
                get_9_2ea2((*(*this).this_).inner) as *const DomainBase_InRangeImpl_u8_u8,
                *get_9_2301((*this).corpus_value),
            ),
            DomainBase_ArbitraryImpl_bool_bool::GetValue(
                get_10_8879((*(*this).this_).inner) as *const DomainBase_ArbitraryImpl_bool_bool,
                *get_10_d1a0((*this).corpus_value),
            ),
            ElementOfImpl_WasmOpcode::GetValue(get_11_4729((*(*this).this_).inner), *get_11_9edb((*this).corpus_value)),
            DomainBase_ArbitraryImpl_bool_bool::GetValue(
                get_12_f33a((*(*this).this_).inner) as *const DomainBase_ArbitraryImpl_bool_bool,
                *get_12_0558((*this).corpus_value),
            ),
        )
    }
}

impl MappedPrinter_Lambda_83de_PrintCorpusValue_5263_Lambda_507 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> ValType {
        ConstructorOf_ValType_789e_Lambda::call_NumType(
            (*(*this).this_).mapper,
            AggregateOfImpl_NumType_1_7ad2::GetValue(
                get_0_02e6((*(*this).this_).inner),
                get_0_tuple_ElementOfImplCorpusType_1094((*this).corpus_value),
            ),
        )
    }
}

impl MappedPrinter_Lambda_8b28_PrintCorpusValue_tuple_i32_i32_tuple_i32_Lambda_507 {
    #[inline]
    pub unsafe fn call_6a82(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) -> FuzzBinopOp {
        ConstructorOf_FuzzBinopOp_6c6f_Lambda::call_i32_i32_bool(
            (*(*this).this_).mapper,
            DomainBase_InRangeImpl_i32_i32::GetValue(
                get_0_e134((*(*this).this_).inner) as *const DomainBase_InRangeImpl_i32_i32,
                *get_0_i32_i32_tuple_i32_1094((*this).corpus_value),
            ),
            DomainBase_InRangeImpl_i32_i32::GetValue(
                get_1_fd32((*(*this).this_).inner) as *const DomainBase_InRangeImpl_i32_i32,
                *get_1_i32_i32_tuple_i32_1094((*this).corpus_value),
            ),
            MapImpl_Lambda_InRangeImpl_i32::GetValue(
                get_2_a49b((*(*this).this_).inner),
                get_2_i32_i32_tuple_i32_1094((*this).corpus_value),
            ),
        )
    }
}

impl MappedPrinter_Lambda_4ce7_PrintCorpusValue_ab1f_Lambda_507 {
    #[inline]
    pub unsafe fn call_d605(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) -> RefType {
        ConstructorOf_RefType_d3ff_Lambda::call_7cf8(
            (*(*this).this_).mapper,
            VariantOfImpl_53a7::GetValue(get_0_1319((*(*this).this_).inner), get_0_e12d((*this).corpus_value)),
            ElementOfImpl_SharedFlag::GetValue(get_1_6275((*(*this).this_).inner), *get_1_f527((*this).corpus_value)),
            ElementOfImpl_Nullability::GetValue(get_2_8a2d((*(*this).this_).inner), *get_2_b0b8((*this).corpus_value)),
        )
    }
}

impl MappedPrinter_Lambda_1552_PrintCorpusValue_c6f4_Lambda_507 {
    #[inline]
    pub unsafe fn call_a8ff(
        ret: *mut SubType,
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) {
        {
            rt::temp!(t_1, variant_FunctionType_a37b);
            ConstructorOf_SubType_ccc0_Lambda::call_0dbb(
                ret,
                (*(*this).this_).mapper,
                {
                    VariantOfImpl_fd79::GetValue(
                        t_1.p(),
                        get_0_7aeb((*(*this).this_).inner),
                        get_0_a029((*this).corpus_value),
                    );
                    t_1.live()
                },
                &mut DomainBase_ArbitraryImpl_bool_bool::GetValue(
                    get_1_5fd1((*(*this).this_).inner) as *const DomainBase_ArbitraryImpl_bool_bool,
                    *get_1_827e((*this).corpus_value),
                ),
                &mut OneOfImpl_bebd::GetValue(get_2_fa6f((*(*this).this_).inner), get_2_9c2a((*this).corpus_value)),
            );
        }
    }
}

impl MappedPrinter_Lambda_82ab_PrintCorpusValue_6e1b_Lambda_507 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> ValType {
        ConstructorOf_ValType_d1cd_Lambda::call_variant_NumType_RefType(
            (*(*this).this_).mapper,
            &mut VariantOfImpl_8c94::GetValue(get_0_c0c3((*(*this).this_).inner), get_0_d9c5((*this).corpus_value)),
        )
    }
}

impl MappedPrinter_fn_b300_PrintCorpusValue_6629_Lambda_507 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut Value, this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, map_string_Value);
            rt::known(*(*(*this).this_).mapper)(ret, {
                ContainerOfImplBase_7ef9::GetValue(
                    t_1.p(),
                    get_0_4475((*(*this).this_).inner) as *const ContainerOfImplBase_7ef9,
                    get_0_list_tuple_string_CopyableAny_1094((*this).corpus_value),
                );
                t_1.live()
            });
        }
    }
}

impl MappedPrinter_fn_e17f_PrintCorpusValue_tuple_list_CopyableAny_Lambda_507 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut Value, this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, __Cr_vector_Value_e452e);
            rt::known(*(*(*this).this_).mapper)(ret, {
                ContainerOfImplBase_69ee::GetValue(
                    t_1.p(),
                    get_0_a250((*(*this).this_).inner) as *const ContainerOfImplBase_69ee,
                    get_0_list_CopyableAny_1094((*this).corpus_value),
                );
                t_1.live()
            });
        }
    }
}

impl MappedPrinter_fn_Domain_Value_PrintCorpusValue_tuple_CopyableAny_Lambda_507 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut string, this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, Value);
            rt::known(*(*(*this).this_).mapper)(ret, {
                Domain_Value::GetValue(
                    t_1.p(),
                    get_0_Domain_Value_1094((*(*this).this_).inner),
                    get_0_CopyableAny_1094((*this).corpus_value),
                );
                t_1.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_c74d_PrintCorpusValue_24af_Lambda_537 {
    pub out: *mut FormatRawSink,
    pub this_: *const MappedPrinter_Lambda_c74d,
    pub corpus_value: *const tuple_e895,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_9663_PrintCorpusValue_25f3_Lambda_537 {
    pub out: *mut FormatRawSink,
    pub this_: *const MappedPrinter_Lambda_9663,
    pub corpus_value: *const tuple_e895,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_4ce7_PrintCorpusValue_ab1f_Lambda_537 {
    pub out: *mut FormatRawSink,
    pub this_: *const MappedPrinter_Lambda_4ce7,
    pub corpus_value: *const tuple_7caf,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_ArbitraryImpl_u32_PrintCorpusValue_tuple_u32_Lambda_537 {
    pub out: *mut FormatRawSink,
    pub this_: *const MappedPrinter_Lambda_ArbitraryImpl_u32,
    pub corpus_value: *const tuple_u32,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_82ab_PrintCorpusValue_6e1b_Lambda_537 {
    pub out: *mut FormatRawSink,
    pub this_: *const MappedPrinter_Lambda_82ab,
    pub corpus_value: *const tuple_8365,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_537_b63f7 {
    pub out: *mut FormatRawSink,
    pub this_: *const internal_MappedPrinter_Lambda_InRangeImpl_i8_f3bdf,
    pub corpus_value: *const tuple_i8,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_537_126e1 {
    pub out: *mut FormatRawSink,
    pub this_: *const internal_MappedPrinter_Lambda_InRangeImpl_i8_6c4ec,
    pub corpus_value: *const tuple_i8,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_fn_Domain_Value_PrintCorpusValue_tuple_CopyableAny_Lambda_537 {
    pub out: *mut FormatRawSink,
    pub this_: *const MappedPrinter_fn_Domain_Value,
    pub corpus_value: *const tuple_CopyableAny,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_6af3_PrintCorpusValue_de7b_Lambda_537 {
    pub out: *mut FormatRawSink,
    pub this_: *const MappedPrinter_Lambda_6af3,
    pub corpus_value: *const tuple_cefd,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_fn_b300_PrintCorpusValue_6629_Lambda_537 {
    pub out: *mut FormatRawSink,
    pub this_: *const MappedPrinter_fn_b300,
    pub corpus_value: *const tuple_list_tuple_string_CopyableAny,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_83de_PrintCorpusValue_5263_Lambda_537 {
    pub out: *mut FormatRawSink,
    pub this_: *const MappedPrinter_Lambda_83de,
    pub corpus_value: *const tuple_tuple_ElementOfImplCorpusType,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_116f_PrintCorpusValue_tuple_variant_Flag_Flag_Lambda_537 {
    pub out: *mut FormatRawSink,
    pub this_: *const MappedPrinter_Lambda_116f,
    pub corpus_value: *const tuple_variant_Flag_Flag,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_fn_e17f_PrintCorpusValue_tuple_list_CopyableAny_Lambda_537 {
    pub out: *mut FormatRawSink,
    pub this_: *const MappedPrinter_fn_e17f,
    pub corpus_value: *const tuple_list_CopyableAny,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_InRangeImpl_i32_PrintCorpusValue_tuple_i32_Lambda_537 {
    pub out: *mut FormatRawSink,
    pub this_: *const MappedPrinter_Lambda_InRangeImpl_i32,
    pub corpus_value: *const tuple_i32,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_ArbitraryImpl_string_PrintCorpusValue_tuple_string_Lambda_537 {
    pub out: *mut FormatRawSink,
    pub this_: *const MappedPrinter_Lambda_ArbitraryImpl_string,
    pub corpus_value: *const tuple_string,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_1552_PrintCorpusValue_c6f4_Lambda_537 {
    pub out: *mut FormatRawSink,
    pub this_: *const MappedPrinter_Lambda_1552,
    pub corpus_value: *const tuple_d73d,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_8b28_PrintCorpusValue_tuple_i32_i32_tuple_i32_Lambda_537 {
    pub out: *mut FormatRawSink,
    pub this_: *const MappedPrinter_Lambda_8b28,
    pub corpus_value: *const tuple_i32_i32_tuple_i32,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_ArbitraryImpl_bool_PrintCorpusValue_tuple_bool_Lambda_537 {
    pub out: *mut FormatRawSink,
    pub this_: *const MappedPrinter_Lambda_ArbitraryImpl_bool,
    pub corpus_value: *const tuple_bool,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_a1cf_PrintCorpusValue_tuple_array_i32_4_Lambda_537 {
    pub out: *mut FormatRawSink,
    pub this_: *const MappedPrinter_Lambda_a1cf,
    pub corpus_value: *const tuple_array_i32_4,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_ArbitraryImpl_f64_PrintCorpusValue_tuple_f64_Lambda_537 {
    pub out: *mut FormatRawSink,
    pub this_: *const MappedPrinter_Lambda_ArbitraryImpl_f64,
    pub corpus_value: *const tuple_f64,
    pub mode: *mut PrintMode,
}

impl MappedPrinter_Lambda_ArbitraryImpl_bool_PrintCorpusValue_tuple_bool_Lambda_537 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_ArbitraryImpl_bool(
            get_0_ArbitraryImpl_bool_1094((*(*this).this_).inner),
            *get_0_bool_1094((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinter_Lambda_ArbitraryImpl_f64_PrintCorpusValue_tuple_f64_Lambda_537 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_ArbitraryImpl_f64(
            get_0_ArbitraryImpl_f64_1094((*(*this).this_).inner),
            *get_0_f64_1094((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinter_Lambda_ArbitraryImpl_string_PrintCorpusValue_tuple_string_Lambda_537 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_ArbitraryImpl_string(
            get_0_ArbitraryImpl_string_1094((*(*this).this_).inner),
            get_0_string_1094((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinter_Lambda_116f_PrintCorpusValue_tuple_variant_Flag_Flag_Lambda_537 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_6e67(
            get_0_daad((*(*this).this_).inner),
            get_0_variant_Flag_Flag_1094((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_537_b63f7 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_InRangeImpl_i8(
            get_0_InRangeImpl_i8_1094((*(*this).this_).inner),
            *get_0_i8_1094((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_537_126e1 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_InRangeImpl_i8(
            get_0_InRangeImpl_i8_1094((*(*this).this_).inner),
            *get_0_i8_1094((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinter_Lambda_9663_PrintCorpusValue_25f3_Lambda_537 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_461f(
            get_0_c635((*(*this).this_).inner),
            get_0_7dbe((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinter_Lambda_c74d_PrintCorpusValue_24af_Lambda_537 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_461f(
            get_0_c635((*(*this).this_).inner),
            get_0_7dbe((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinter_Lambda_ArbitraryImpl_u32_PrintCorpusValue_tuple_u32_Lambda_537 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_ArbitraryImpl_u32(
            get_0_ArbitraryImpl_u32_1094((*(*this).this_).inner),
            *get_0_u32_1094((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinter_Lambda_InRangeImpl_i32_PrintCorpusValue_tuple_i32_Lambda_537 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_InRangeImpl_i32(
            get_0_InRangeImpl_i32_1094((*(*this).this_).inner),
            *get_0_i32_1094((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinter_Lambda_a1cf_PrintCorpusValue_tuple_array_i32_4_Lambda_537 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_1277(
            get_0_7208((*(*this).this_).inner),
            get_0_array_i32_4_1094((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinter_Lambda_6af3_PrintCorpusValue_de7b_Lambda_537 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_ElementOfImpl_WasmOpcode(
            get_0_3260((*(*this).this_).inner),
            *get_0_59d6((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_10(this: *const Self, I: integral_constant_usize_10) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_ArbitraryImpl_bool(
            get_10_8879((*(*this).this_).inner),
            *get_10_d1a0((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_11(this: *const Self, I: integral_constant_usize_11) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_ElementOfImpl_WasmOpcode(
            get_11_4729((*(*this).this_).inner),
            *get_11_9edb((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_12(this: *const Self, I: integral_constant_usize_12) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_ArbitraryImpl_bool(
            get_12_f33a((*(*this).this_).inner),
            *get_12_0558((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_ElementOfImpl_WasmOpcode(
            get_1_ab47((*(*this).this_).inner),
            *get_1_7298((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_InRangeImpl_u8(
            get_2_ae75((*(*this).this_).inner),
            *get_2_025d((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_InRangeImpl_u8(
            get_3_b773((*(*this).this_).inner),
            *get_3_1b65((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_4(this: *const Self, I: integral_constant_usize_4) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_ElementOfImpl_WasmOpcode(
            get_4_3452((*(*this).this_).inner),
            *get_4_c576((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_5(this: *const Self, I: integral_constant_usize_5) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_ElementOfImpl_WasmOpcode(
            get_5_cf17((*(*this).this_).inner),
            *get_5_c81b((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_6(this: *const Self, I: integral_constant_usize_6) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_InRangeImpl_u8(
            get_6_da95((*(*this).this_).inner),
            *get_6_fbc9((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_7(this: *const Self, I: integral_constant_usize_7) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_InRangeImpl_u8(
            get_7_b030((*(*this).this_).inner),
            *get_7_e085((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_8(this: *const Self, I: integral_constant_usize_8) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_ElementOfImpl_WasmOpcode(
            get_8_2551((*(*this).this_).inner),
            *get_8_62d7((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_9(this: *const Self, I: integral_constant_usize_9) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_InRangeImpl_u8(
            get_9_2ea2((*(*this).this_).inner),
            *get_9_2301((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinter_Lambda_83de_PrintCorpusValue_5263_Lambda_537 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_9354(
            get_0_02e6((*(*this).this_).inner),
            get_0_tuple_ElementOfImplCorpusType_1094((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinter_Lambda_8b28_PrintCorpusValue_tuple_i32_i32_tuple_i32_Lambda_537 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_InRangeImpl_i32(
            get_0_e134((*(*this).this_).inner),
            *get_0_i32_i32_tuple_i32_1094((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_InRangeImpl_i32(
            get_1_fd32((*(*this).this_).inner),
            *get_1_i32_i32_tuple_i32_1094((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_MapImpl_Lambda_InRangeImpl_i32(
            get_2_a49b((*(*this).this_).inner),
            get_2_i32_i32_tuple_i32_1094((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinter_Lambda_4ce7_PrintCorpusValue_ab1f_Lambda_537 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_811d(
            get_0_1319((*(*this).this_).inner),
            get_0_e12d((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_ElementOfImpl_SharedFlag(
            get_1_6275((*(*this).this_).inner),
            *get_1_f527((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_ElementOfImpl_Nullability(
            get_2_8a2d((*(*this).this_).inner),
            *get_2_b0b8((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinter_Lambda_1552_PrintCorpusValue_c6f4_Lambda_537 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_8540(
            get_0_7aeb((*(*this).this_).inner),
            get_0_a029((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_ArbitraryImpl_bool(
            get_1_5fd1((*(*this).this_).inner),
            *get_1_827e((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_4e5a(
            get_2_fa6f((*(*this).this_).inner),
            get_2_9c2a((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinter_Lambda_82ab_PrintCorpusValue_6e1b_Lambda_537 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_6041(
            get_0_c0c3((*(*this).this_).inner),
            get_0_d9c5((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinter_fn_b300_PrintCorpusValue_6629_Lambda_537 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_ba5f(
            get_0_4475((*(*this).this_).inner),
            get_0_list_tuple_string_CopyableAny_1094((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinter_fn_e17f_PrintCorpusValue_tuple_list_CopyableAny_Lambda_537 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_507a(
            get_0_a250((*(*this).this_).inner),
            get_0_list_CopyableAny_1094((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinter_fn_Domain_Value_PrintCorpusValue_tuple_CopyableAny_Lambda_537 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_Domain_Value(
            get_0_Domain_Value_1094((*(*this).this_).inner),
            get_0_CopyableAny_1094((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_542_ecf74 {
    pub print_one: *const internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_537_b63f7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_fn_b300_PrintCorpusValue_6629_Lambda_542 {
    pub print_one: *const MappedPrinter_fn_b300_PrintCorpusValue_6629_Lambda_537,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_8b28_PrintCorpusValue_tuple_i32_i32_tuple_i32_Lambda_542 {
    pub print_one: *const MappedPrinter_Lambda_8b28_PrintCorpusValue_tuple_i32_i32_tuple_i32_Lambda_537,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_ArbitraryImpl_bool_PrintCorpusValue_tuple_bool_Lambda_542 {
    pub print_one: *const MappedPrinter_Lambda_ArbitraryImpl_bool_PrintCorpusValue_tuple_bool_Lambda_537,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_ArbitraryImpl_string_PrintCorpusValue_tuple_string_Lambda_542 {
    pub print_one: *const MappedPrinter_Lambda_ArbitraryImpl_string_PrintCorpusValue_tuple_string_Lambda_537,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_82ab_PrintCorpusValue_6e1b_Lambda_542 {
    pub print_one: *const MappedPrinter_Lambda_82ab_PrintCorpusValue_6e1b_Lambda_537,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_ArbitraryImpl_f64_PrintCorpusValue_tuple_f64_Lambda_542 {
    pub print_one: *const MappedPrinter_Lambda_ArbitraryImpl_f64_PrintCorpusValue_tuple_f64_Lambda_537,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_fn_e17f_PrintCorpusValue_tuple_list_CopyableAny_Lambda_542 {
    pub print_one: *const MappedPrinter_fn_e17f_PrintCorpusValue_tuple_list_CopyableAny_Lambda_537,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_116f_PrintCorpusValue_tuple_variant_Flag_Flag_Lambda_542 {
    pub print_one: *const MappedPrinter_Lambda_116f_PrintCorpusValue_tuple_variant_Flag_Flag_Lambda_537,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_InRangeImpl_i32_PrintCorpusValue_tuple_i32_Lambda_542 {
    pub print_one: *const MappedPrinter_Lambda_InRangeImpl_i32_PrintCorpusValue_tuple_i32_Lambda_537,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_9663_PrintCorpusValue_25f3_Lambda_542 {
    pub print_one: *const MappedPrinter_Lambda_9663_PrintCorpusValue_25f3_Lambda_537,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_4ce7_PrintCorpusValue_ab1f_Lambda_542 {
    pub print_one: *const MappedPrinter_Lambda_4ce7_PrintCorpusValue_ab1f_Lambda_537,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_542_5a032 {
    pub print_one: *const internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_537_126e1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_a1cf_PrintCorpusValue_tuple_array_i32_4_Lambda_542 {
    pub print_one: *const MappedPrinter_Lambda_a1cf_PrintCorpusValue_tuple_array_i32_4_Lambda_537,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_83de_PrintCorpusValue_5263_Lambda_542 {
    pub print_one: *const MappedPrinter_Lambda_83de_PrintCorpusValue_5263_Lambda_537,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_ArbitraryImpl_u32_PrintCorpusValue_tuple_u32_Lambda_542 {
    pub print_one: *const MappedPrinter_Lambda_ArbitraryImpl_u32_PrintCorpusValue_tuple_u32_Lambda_537,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_c74d_PrintCorpusValue_24af_Lambda_542 {
    pub print_one: *const MappedPrinter_Lambda_c74d_PrintCorpusValue_24af_Lambda_537,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_1552_PrintCorpusValue_c6f4_Lambda_542 {
    pub print_one: *const MappedPrinter_Lambda_1552_PrintCorpusValue_c6f4_Lambda_537,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_6af3_PrintCorpusValue_de7b_Lambda_542 {
    pub print_one: *const MappedPrinter_Lambda_6af3_PrintCorpusValue_de7b_Lambda_537,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_fn_Domain_Value_PrintCorpusValue_tuple_CopyableAny_Lambda_542 {
    pub print_one: *const MappedPrinter_fn_Domain_Value_PrintCorpusValue_tuple_CopyableAny_Lambda_537,
}

impl MappedPrinter_Lambda_ArbitraryImpl_bool_PrintCorpusValue_tuple_bool_Lambda_542 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        MappedPrinter_Lambda_ArbitraryImpl_bool_PrintCorpusValue_tuple_bool_Lambda_537::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
    }
}

impl MappedPrinter_Lambda_ArbitraryImpl_f64_PrintCorpusValue_tuple_f64_Lambda_542 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        MappedPrinter_Lambda_ArbitraryImpl_f64_PrintCorpusValue_tuple_f64_Lambda_537::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
    }
}

impl MappedPrinter_Lambda_ArbitraryImpl_string_PrintCorpusValue_tuple_string_Lambda_542 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        MappedPrinter_Lambda_ArbitraryImpl_string_PrintCorpusValue_tuple_string_Lambda_537::call_integral_constant_usize_0((*this).print_one, Is);
    }
}

impl MappedPrinter_Lambda_116f_PrintCorpusValue_tuple_variant_Flag_Flag_Lambda_542 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        MappedPrinter_Lambda_116f_PrintCorpusValue_tuple_variant_Flag_Flag_Lambda_537::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
    }
}

impl internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_542_ecf74 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_537_b63f7::call_integral_constant_usize_0((*this).print_one, Is);
    }
}

impl internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_542_5a032 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_537_126e1::call_integral_constant_usize_0((*this).print_one, Is);
    }
}

impl MappedPrinter_Lambda_9663_PrintCorpusValue_25f3_Lambda_542 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        MappedPrinter_Lambda_9663_PrintCorpusValue_25f3_Lambda_537::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
    }
}

impl MappedPrinter_Lambda_c74d_PrintCorpusValue_24af_Lambda_542 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        MappedPrinter_Lambda_c74d_PrintCorpusValue_24af_Lambda_537::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
    }
}

impl MappedPrinter_Lambda_ArbitraryImpl_u32_PrintCorpusValue_tuple_u32_Lambda_542 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        MappedPrinter_Lambda_ArbitraryImpl_u32_PrintCorpusValue_tuple_u32_Lambda_537::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
    }
}

impl MappedPrinter_Lambda_InRangeImpl_i32_PrintCorpusValue_tuple_i32_Lambda_542 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        MappedPrinter_Lambda_InRangeImpl_i32_PrintCorpusValue_tuple_i32_Lambda_537::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
    }
}

impl MappedPrinter_Lambda_a1cf_PrintCorpusValue_tuple_array_i32_4_Lambda_542 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        MappedPrinter_Lambda_a1cf_PrintCorpusValue_tuple_array_i32_4_Lambda_537::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
    }
}

impl MappedPrinter_Lambda_6af3_PrintCorpusValue_de7b_Lambda_542 {
    #[inline]
    pub unsafe fn call_27f6(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
        Is_4: integral_constant_usize_3,
        Is_5: integral_constant_usize_4,
        Is_6: integral_constant_usize_5,
        Is_7: integral_constant_usize_6,
        Is_8: integral_constant_usize_7,
        Is_9: integral_constant_usize_8,
        Is_10: integral_constant_usize_9,
        Is_11: integral_constant_usize_10,
        Is_12: integral_constant_usize_11,
        Is_13: integral_constant_usize_12,
    ) {
        MappedPrinter_Lambda_6af3_PrintCorpusValue_de7b_Lambda_537::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        MappedPrinter_Lambda_6af3_PrintCorpusValue_de7b_Lambda_537::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        MappedPrinter_Lambda_6af3_PrintCorpusValue_de7b_Lambda_537::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
        MappedPrinter_Lambda_6af3_PrintCorpusValue_de7b_Lambda_537::call_integral_constant_usize_3(
            (*this).print_one,
            Is_4,
        );
        MappedPrinter_Lambda_6af3_PrintCorpusValue_de7b_Lambda_537::call_integral_constant_usize_4(
            (*this).print_one,
            Is_5,
        );
        MappedPrinter_Lambda_6af3_PrintCorpusValue_de7b_Lambda_537::call_integral_constant_usize_5(
            (*this).print_one,
            Is_6,
        );
        MappedPrinter_Lambda_6af3_PrintCorpusValue_de7b_Lambda_537::call_integral_constant_usize_6(
            (*this).print_one,
            Is_7,
        );
        MappedPrinter_Lambda_6af3_PrintCorpusValue_de7b_Lambda_537::call_integral_constant_usize_7(
            (*this).print_one,
            Is_8,
        );
        MappedPrinter_Lambda_6af3_PrintCorpusValue_de7b_Lambda_537::call_integral_constant_usize_8(
            (*this).print_one,
            Is_9,
        );
        MappedPrinter_Lambda_6af3_PrintCorpusValue_de7b_Lambda_537::call_integral_constant_usize_9(
            (*this).print_one,
            Is_10,
        );
        MappedPrinter_Lambda_6af3_PrintCorpusValue_de7b_Lambda_537::call_integral_constant_usize_10(
            (*this).print_one,
            Is_11,
        );
        MappedPrinter_Lambda_6af3_PrintCorpusValue_de7b_Lambda_537::call_integral_constant_usize_11(
            (*this).print_one,
            Is_12,
        );
        MappedPrinter_Lambda_6af3_PrintCorpusValue_de7b_Lambda_537::call_integral_constant_usize_12(
            (*this).print_one,
            Is_13,
        );
    }
}

impl MappedPrinter_Lambda_83de_PrintCorpusValue_5263_Lambda_542 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        MappedPrinter_Lambda_83de_PrintCorpusValue_5263_Lambda_537::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
    }
}

impl MappedPrinter_Lambda_8b28_PrintCorpusValue_tuple_i32_i32_tuple_i32_Lambda_542 {
    #[inline]
    pub unsafe fn call_9f7a(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
    ) {
        MappedPrinter_Lambda_8b28_PrintCorpusValue_tuple_i32_i32_tuple_i32_Lambda_537::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        MappedPrinter_Lambda_8b28_PrintCorpusValue_tuple_i32_i32_tuple_i32_Lambda_537::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        MappedPrinter_Lambda_8b28_PrintCorpusValue_tuple_i32_i32_tuple_i32_Lambda_537::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
    }
}

impl MappedPrinter_Lambda_4ce7_PrintCorpusValue_ab1f_Lambda_542 {
    #[inline]
    pub unsafe fn call_25ae(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
    ) {
        MappedPrinter_Lambda_4ce7_PrintCorpusValue_ab1f_Lambda_537::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        MappedPrinter_Lambda_4ce7_PrintCorpusValue_ab1f_Lambda_537::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        MappedPrinter_Lambda_4ce7_PrintCorpusValue_ab1f_Lambda_537::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
    }
}

impl MappedPrinter_Lambda_1552_PrintCorpusValue_c6f4_Lambda_542 {
    #[inline]
    pub unsafe fn call_f6fd(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
    ) {
        MappedPrinter_Lambda_1552_PrintCorpusValue_c6f4_Lambda_537::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        MappedPrinter_Lambda_1552_PrintCorpusValue_c6f4_Lambda_537::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        MappedPrinter_Lambda_1552_PrintCorpusValue_c6f4_Lambda_537::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
    }
}

impl MappedPrinter_Lambda_82ab_PrintCorpusValue_6e1b_Lambda_542 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        MappedPrinter_Lambda_82ab_PrintCorpusValue_6e1b_Lambda_537::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
    }
}

impl MappedPrinter_fn_b300_PrintCorpusValue_6629_Lambda_542 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        MappedPrinter_fn_b300_PrintCorpusValue_6629_Lambda_537::call_integral_constant_usize_0((*this).print_one, Is);
    }
}

impl MappedPrinter_fn_e17f_PrintCorpusValue_tuple_list_CopyableAny_Lambda_542 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        MappedPrinter_fn_e17f_PrintCorpusValue_tuple_list_CopyableAny_Lambda_537::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
    }
}

impl MappedPrinter_fn_Domain_Value_PrintCorpusValue_tuple_CopyableAny_Lambda_542 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        MappedPrinter_fn_Domain_Value_PrintCorpusValue_tuple_CopyableAny_Lambda_537::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter {
    pub _empty: u8,
}

impl AutodetectAggregatePrinter {
    #[inline]
    pub unsafe fn PrintUserValue_array_i32_4(
        this: *mut Self,
        v: *const array_i32_4,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_array_i32_4_4(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_array_i32_4_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(
            out,
            &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_array_i32_4(),
        );
        internal_ApplyIndex_4_Lambda_Lambda_54_e0569(
            AutodetectAggregatePrinter_PrintUserValue_array_i32_4_Lambda_618 { print_one: &raw const print_one },
        );
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_array_u8_16(
        this: *mut Self,
        v: *const array_u8_16,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_array_u8_16_16(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(
            out,
            &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_array_u8_16(),
        );
        internal_ApplyIndex_16_Lambda_Lambda_54_f3a97(
            AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_618 { print_one: &raw const print_one },
        );
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_array_Simd128_2(
        this: *mut Self,
        v: *const array_Simd128_2,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_array_Simd128_2_2(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_array_Simd128_2_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(
            out,
            &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_array_Simd128_2(),
        );
        internal_ApplyIndex_2_Lambda_Lambda_54_5b1f1(
            AutodetectAggregatePrinter_PrintUserValue_array_Simd128_2_Lambda_618 { print_one: &raw const print_one },
        );
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_array_Simd128_3(
        this: *mut Self,
        v: *const array_Simd128_3,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_array_Simd128_3_3(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_array_Simd128_3_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(
            out,
            &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_array_Simd128_3(),
        );
        internal_ApplyIndex_3_Lambda_Lambda_54_b82a9(
            AutodetectAggregatePrinter_PrintUserValue_array_Simd128_3_Lambda_618 { print_one: &raw const print_one },
        );
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_array_Simd128_4(
        this: *mut Self,
        v: *const array_Simd128_4,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_array_Simd128_4_4(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_array_Simd128_4_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(
            out,
            &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_array_Simd128_4(),
        );
        internal_ApplyIndex_4_Lambda_Lambda_54_2b483(
            AutodetectAggregatePrinter_PrintUserValue_array_Simd128_4_Lambda_618 { print_one: &raw const print_one },
        );
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_pair_string_Value(
        this: *mut Self,
        v: *const pair_string_Value,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_pair_string_Value_2(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_pair_string_Value_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(
            out,
            &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_pair_string_Value(),
        );
        internal_ApplyIndex_2_Lambda_Lambda_54_f4c3e(
            AutodetectAggregatePrinter_PrintUserValue_pair_string_Value_Lambda_618 { print_one: &raw const print_one },
        );
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_tuple_i32_i32_vector_u8_bool(
        this: *mut Self,
        v: *const tuple_i32_i32_vector_u8_bool,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_f6dc(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_tuple_i32_i32_vector_u8_bool_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(
            out,
            &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_tuple_i32_i32_vector_u8_bool(),
        );
        internal_ApplyIndex_4_Lambda_Lambda_54_9ec5d(
            AutodetectAggregatePrinter_PrintUserValue_tuple_i32_i32_vector_u8_bool_Lambda_618 {
                print_one: &raw const print_one,
            },
        );
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_tuple_i32_i32_vector_u8(
        this: *mut Self,
        v: *const tuple_i32_i32_vector_u8,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_tuple_i32_i32_vector_u8_3(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_tuple_i32_i32_vector_u8_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(
            out,
            &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_tuple_i32_i32_vector_u8(),
        );
        internal_ApplyIndex_3_Lambda_Lambda_54_4d24e(
            AutodetectAggregatePrinter_PrintUserValue_tuple_i32_i32_vector_u8_Lambda_618 {
                print_one: &raw const print_one,
            },
        );
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_tuple_i32(
        this: *mut Self,
        v: *const tuple_i32,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_tuple_i32_1(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_tuple_i32_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(
            out,
            &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_tuple_i32(),
        );
        internal_ApplyIndex_1_Lambda_Lambda_54_40e7c(AutodetectAggregatePrinter_PrintUserValue_tuple_i32_Lambda_618 {
            print_one: &raw const print_one,
        });
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_d3ad(
        this: *mut Self,
        v: *const tuple_array_Simd128_4_a123,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_d35a(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_d3ad_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s{".as_ptr()), &GetTypeNameIfUserDefined_3dd4());
        internal_ApplyIndex_4_Lambda_Lambda_54_2acd1(AutodetectAggregatePrinter_PrintUserValue_d3ad_Lambda_618 {
            print_one: &raw const print_one,
        });
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_tuple_set_i32_set_i32(
        this: *mut Self,
        v: *const tuple_set_i32_set_i32,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_tuple_set_i32_set_i32_2(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_tuple_set_i32_set_i32_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(
            out,
            &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_tuple_set_i32_set_i32(),
        );
        internal_ApplyIndex_2_Lambda_Lambda_54_914bf(
            AutodetectAggregatePrinter_PrintUserValue_tuple_set_i32_set_i32_Lambda_618 {
                print_one: &raw const print_one,
            },
        );
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_tuple_string_string(
        this: *mut Self,
        v: *const tuple_string_string,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_tuple_string_string_2(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_tuple_string_string_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(
            out,
            &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_tuple_string_string(),
        );
        internal_ApplyIndex_2_Lambda_Lambda_54_79b65(
            AutodetectAggregatePrinter_PrintUserValue_tuple_string_string_Lambda_618 {
                print_one: &raw const print_one,
            },
        );
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_tuple_string_Flags_vector_u8(
        this: *mut Self,
        v: *const tuple_string_Flags_vector_u8,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_89ac(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_tuple_string_Flags_vector_u8_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(
            out,
            &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_tuple_string_Flags_vector_u8(),
        );
        internal_ApplyIndex_3_Lambda_Lambda_54_e573a(
            AutodetectAggregatePrinter_PrintUserValue_tuple_string_Flags_vector_u8_Lambda_618 {
                print_one: &raw const print_one,
            },
        );
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_tuple_string_Flags_vector_u16(
        this: *mut Self,
        v: *const tuple_string_Flags_vector_u16,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_93e4(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_tuple_string_Flags_vector_u16_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(
            out,
            &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_tuple_string_Flags_vector_u16(),
        );
        internal_ApplyIndex_3_Lambda_Lambda_54_b3777(
            AutodetectAggregatePrinter_PrintUserValue_tuple_string_Flags_vector_u16_Lambda_618 {
                print_one: &raw const print_one,
            },
        );
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_tuple_string(
        this: *mut Self,
        v: *const tuple_string,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_tuple_string_1(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_tuple_string_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(
            out,
            &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_tuple_string(),
        );
        internal_ApplyIndex_1_Lambda_Lambda_54_d12f2(
            AutodetectAggregatePrinter_PrintUserValue_tuple_string_Lambda_618 { print_one: &raw const print_one },
        );
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_tuple_vector_i32_i32(
        this: *mut Self,
        v: *const tuple_vector_i32_i32,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_tuple_vector_i32_i32_2(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_tuple_vector_i32_i32_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(
            out,
            &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_tuple_vector_i32_i32(),
        );
        internal_ApplyIndex_2_Lambda_Lambda_54_86235(
            AutodetectAggregatePrinter_PrintUserValue_tuple_vector_i32_i32_Lambda_618 {
                print_one: &raw const print_one,
            },
        );
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_tuple_vector_Module(
        this: *mut Self,
        v: *const tuple_vector_Module,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_tuple_vector_Module_1(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_tuple_vector_Module_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(
            out,
            &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_tuple_vector_Module(),
        );
        internal_ApplyIndex_1_Lambda_Lambda_54_285f0(
            AutodetectAggregatePrinter_PrintUserValue_tuple_vector_Module_Lambda_618 {
                print_one: &raw const print_one,
            },
        );
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_tuple_ModuleGraphSpec(
        this: *mut Self,
        v: *const tuple_ModuleGraphSpec,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_tuple_ModuleGraphSpec_1(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_tuple_ModuleGraphSpec_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(
            out,
            &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_tuple_ModuleGraphSpec(),
        );
        internal_ApplyIndex_1_Lambda_Lambda_54_954e0(
            AutodetectAggregatePrinter_PrintUserValue_tuple_ModuleGraphSpec_Lambda_618 {
                print_one: &raw const print_one,
            },
        );
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_403c(
        this: *mut Self,
        v: *const tuple_WasmOpcode_7741,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_c94d(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_403c_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s{".as_ptr()), &GetTypeNameIfUserDefined_9142());
        internal_ApplyIndex_4_Lambda_Lambda_54_6046e(AutodetectAggregatePrinter_PrintUserValue_403c_Lambda_618 {
            print_one: &raw const print_one,
        });
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_tuple_WasmOpcode_Float32_Float32(
        this: *mut Self,
        v: *const tuple_WasmOpcode_Float32_Float32,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_524e(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_tuple_WasmOpcode_Float32_Float32_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(
            out,
            &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_tuple_WasmOpcode_Float32_Float32(),
        );
        internal_ApplyIndex_3_Lambda_Lambda_54_11796(
            AutodetectAggregatePrinter_PrintUserValue_tuple_WasmOpcode_Float32_Float32_Lambda_618 {
                print_one: &raw const print_one,
            },
        );
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_tuple_WasmOpcode_Float32(
        this: *mut Self,
        v: *const tuple_WasmOpcode_Float32,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_tuple_WasmOpcode_Float32_2(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_tuple_WasmOpcode_Float32_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(
            out,
            &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_tuple_WasmOpcode_Float32(),
        );
        internal_ApplyIndex_2_Lambda_Lambda_54_235c1(
            AutodetectAggregatePrinter_PrintUserValue_tuple_WasmOpcode_Float32_Lambda_618 {
                print_one: &raw const print_one,
            },
        );
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_664a(
        this: *mut Self,
        v: *const tuple_WasmOpcode_ca5a,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_d853(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_664a_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s{".as_ptr()), &GetTypeNameIfUserDefined_b5d2());
        internal_ApplyIndex_4_Lambda_Lambda_54_41f18(AutodetectAggregatePrinter_PrintUserValue_664a_Lambda_618 {
            print_one: &raw const print_one,
        });
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_1ae5(
        this: *mut Self,
        v: *const tuple_WasmOpcode_913c,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_11f1(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_1ae5_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s{".as_ptr()), &GetTypeNameIfUserDefined_6e8f());
        internal_ApplyIndex_12_Lambda_Lambda_54_dbfd4(AutodetectAggregatePrinter_PrintUserValue_1ae5_Lambda_618 {
            print_one: &raw const print_one,
        });
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_781a(
        this: *mut Self,
        v: *const tuple_WasmOpcode_25df,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_42b5(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_781a_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s{".as_ptr()), &GetTypeNameIfUserDefined_0c81());
        internal_ApplyIndex_9_Lambda_Lambda_54_1188b(AutodetectAggregatePrinter_PrintUserValue_781a_Lambda_618 {
            print_one: &raw const print_one,
        });
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_FuzzBinopOp(
        this: *mut Self,
        v: *const FuzzBinopOp,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_FuzzBinopOp_3(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_FuzzBinopOp_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(
            out,
            &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_FuzzBinopOp(),
        );
        internal_ApplyIndex_3_Lambda_Lambda_54_bc1e8(
            AutodetectAggregatePrinter_PrintUserValue_FuzzBinopOp_Lambda_618 { print_one: &raw const print_one },
        );
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_FuzzExtMulPairwiseOp(
        this: *mut Self,
        v: *const FuzzExtMulPairwiseOp,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_FuzzExtMulPairwiseOp_4(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_FuzzExtMulPairwiseOp_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(
            out,
            &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_FuzzExtMulPairwiseOp(),
        );
        internal_ApplyIndex_4_Lambda_Lambda_54_e8306(
            AutodetectAggregatePrinter_PrintUserValue_FuzzExtMulPairwiseOp_Lambda_618 {
                print_one: &raw const print_one,
            },
        );
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_FuzzExtMulPairwiseTree(
        this: *mut Self,
        v: *const FuzzExtMulPairwiseTree,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_FuzzExtMulPairwiseTree_7(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_FuzzExtMulPairwiseTree_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(
            out,
            &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_FuzzExtMulPairwiseTree(),
        );
        internal_ApplyIndex_7_Lambda_Lambda_54_85ac9(
            AutodetectAggregatePrinter_PrintUserValue_FuzzExtMulPairwiseTree_Lambda_618 {
                print_one: &raw const print_one,
            },
        );
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_ValueType(
        this: *mut Self,
        v: *const ValueType,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_ValueType_0(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_ValueType_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(
            out,
            &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_ValueType(),
        );
        ApplyIndex_0_Lambda(AutodetectAggregatePrinter_PrintUserValue_ValueType_Lambda_618 {
            print_one: &raw const print_one,
        });
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_ArrayType(
        this: *mut Self,
        v: *const ArrayType,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_ArrayType_1(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_ArrayType_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(
            out,
            &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_ArrayType(),
        );
        internal_ApplyIndex_1_Lambda_Lambda_54_59e34(AutodetectAggregatePrinter_PrintUserValue_ArrayType_Lambda_618 {
            print_one: &raw const print_one,
        });
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_FieldType(
        this: *mut Self,
        v: *const FieldType,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_FieldType_2(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_FieldType_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(
            out,
            &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_FieldType(),
        );
        internal_ApplyIndex_2_Lambda_Lambda_54_1847e(AutodetectAggregatePrinter_PrintUserValue_FieldType_Lambda_618 {
            print_one: &raw const print_one,
        });
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_FunctionType(
        this: *mut Self,
        v: *const FunctionType,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_FunctionType_2(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_FunctionType_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(
            out,
            &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_FunctionType(),
        );
        internal_ApplyIndex_2_Lambda_Lambda_54_224fe(
            AutodetectAggregatePrinter_PrintUserValue_FunctionType_Lambda_618 { print_one: &raw const print_one },
        );
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_Module(
        this: *mut Self,
        v: *const Module,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_Module_1(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_Module_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s{".as_ptr()), &GetTypeNameIfUserDefined_Module());
        internal_ApplyIndex_1_Lambda_Lambda_54_b5ba1(AutodetectAggregatePrinter_PrintUserValue_Module_Lambda_618 {
            print_one: &raw const print_one,
        });
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_NumType(
        this: *mut Self,
        v: *const NumType,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_NumType_1(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_NumType_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(out, &FormatSpecTemplate_524292::new(c"%s{".as_ptr()), &GetTypeNameIfUserDefined_NumType());
        internal_ApplyIndex_1_Lambda_Lambda_54_c4e27(AutodetectAggregatePrinter_PrintUserValue_NumType_Lambda_618 {
            print_one: &raw const print_one,
        });
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_RecursionGroup(
        this: *mut Self,
        v: *const RecursionGroup,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_RecursionGroup_2(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_RecursionGroup_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(
            out,
            &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_RecursionGroup(),
        );
        internal_ApplyIndex_2_Lambda_Lambda_54_06aa3(
            AutodetectAggregatePrinter_PrintUserValue_RecursionGroup_Lambda_618 { print_one: &raw const print_one },
        );
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_StructType(
        this: *mut Self,
        v: *const StructType,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_StructType_1(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_StructType_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
        };
        Format_string_view(
            out,
            &FormatSpecTemplate_524292::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_StructType(),
        );
        internal_ApplyIndex_1_Lambda_Lambda_54_5f16c(AutodetectAggregatePrinter_PrintUserValue_StructType_Lambda_618 {
            print_one: &raw const print_one,
        });
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_tuple_string_Flags_vector_u8_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut tuple_string_ref_85d2,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_tuple_i32_i32_vector_u8_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut __Cr_tuple_i32_ref_i32_ref_vector_u8_ref_78261,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_tuple_set_i32_set_i32_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut tuple_set_i32_ref_set_i32_ref,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut tuple_u8_ref_u8_ref_4417,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_tuple_string_Flags_vector_u16_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut tuple_string_ref_4e6b,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_tuple_i32_i32_vector_u8_bool_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut tuple_i32_ref_i32_ref_a331,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_StructType_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut tuple_vector_FieldType_ref,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_Module_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut tuple_vector_RecursionGroup_ref,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_ArrayType_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut tuple_FieldType_ref,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_tuple_WasmOpcode_Float32_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut tuple_WasmOpcode_ref_Float32_ref,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_FieldType_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut tuple_ValType_ref_bool_ref,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_array_Simd128_4_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut tuple_Simd128_ref_efc2,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_tuple_string_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut __Cr_tuple_string_ref_3e9f0,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_pair_string_Value_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut tuple_string_ref_Value_ref,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_tuple_string_string_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut __Cr_tuple_string_ref_string_ref_63dea,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_array_Simd128_3_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut tuple_Simd128_ref_c67b,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_d3ad_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut tuple_cdce,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_FuzzBinopOp_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut tuple_u8_ref_u8_ref_bool_ref,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_array_i32_4_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut __Cr_tuple_i32_ref_i32_ref_i32_ref_i32_ref_6d381,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_664a_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut tuple_WasmOpcode_ref_f45b,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_781a_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut tuple_WasmOpcode_ref_d830,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_array_Simd128_2_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut tuple_Simd128_ref_Simd128_ref,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_403c_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut tuple_WasmOpcode_ref_8bdb,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_1ae5_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut tuple_WasmOpcode_ref_eda1,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_NumType_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut tuple_ValueType_ref,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_tuple_vector_i32_i32_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut __Cr_tuple_vector_i32_ref_i32_ref_ba3ab,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_tuple_ModuleGraphSpec_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut tuple_ModuleGraphSpec_ref,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_tuple_vector_Module_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut tuple_vector_Module_ref,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_FuzzExtMulPairwiseTree_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut tuple_6b53,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_tuple_i32_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut __Cr_tuple_i32_ref_42602,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_FuzzExtMulPairwiseOp_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut tuple_WasmOpcode_ref_2ed7,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_RecursionGroup_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut tuple_vector_SubType_ref_bool_ref,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_ValueType_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut tuple,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_tuple_WasmOpcode_Float32_Float32_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut tuple_WasmOpcode_ref_b009,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_FunctionType_Lambda_610 {
    pub out: *mut FormatRawSink,
    pub bound: *mut tuple_7b50,
    pub mode: *mut PrintMode,
}

impl AutodetectAggregatePrinter_PrintUserValue_array_i32_4_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_i32(
            &AutodetectTypePrinter_const_i32(),
            *get_0_i32_ref_058d((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_i32(
            &AutodetectTypePrinter_const_i32(),
            *get_1_i32_ref_6760((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_i32(
            &AutodetectTypePrinter_const_i32(),
            *get_2_i32_ref_1849((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_i32(
            &AutodetectTypePrinter_const_i32(),
            *get_3_i32_ref_9aa9((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &AutodetectTypePrinter_const_u8(),
            *get_0_u8_ref_u8_ref_6594((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_10(this: *const Self, I: integral_constant_usize_10) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &AutodetectTypePrinter_const_u8(),
            *get_10_u8_ref_u8_ref_7aca((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_11(this: *const Self, I: integral_constant_usize_11) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &AutodetectTypePrinter_const_u8(),
            *get_11_u8_ref_u8_ref_5b2b((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_12(this: *const Self, I: integral_constant_usize_12) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &AutodetectTypePrinter_const_u8(),
            *get_12_u8_ref_u8_ref_8123((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_13(this: *const Self, I: integral_constant_usize_13) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &AutodetectTypePrinter_const_u8(),
            *get_13_u8_ref_u8_ref_9dfa((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_14(this: *const Self, I: integral_constant_usize_14) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &AutodetectTypePrinter_const_u8(),
            *get_14_u8_ref_u8_ref_f21f((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_15(this: *const Self, I: integral_constant_usize_15) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &AutodetectTypePrinter_const_u8(),
            *get_15_u8_ref_u8_ref_989d((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &AutodetectTypePrinter_const_u8(),
            *get_1_u8_ref_u8_ref_3297((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &AutodetectTypePrinter_const_u8(),
            *get_2_u8_ref_u8_ref_1949((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &AutodetectTypePrinter_const_u8(),
            *get_3_u8_ref_u8_ref_9b2b((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_4(this: *const Self, I: integral_constant_usize_4) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &AutodetectTypePrinter_const_u8(),
            *get_4_u8_ref_u8_ref_aa9f((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_5(this: *const Self, I: integral_constant_usize_5) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &AutodetectTypePrinter_const_u8(),
            *get_5_u8_ref_u8_ref_91b5((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_6(this: *const Self, I: integral_constant_usize_6) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &AutodetectTypePrinter_const_u8(),
            *get_6_u8_ref_u8_ref_35fa((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_7(this: *const Self, I: integral_constant_usize_7) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &AutodetectTypePrinter_const_u8(),
            *get_7_u8_ref_u8_ref_e33a((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_8(this: *const Self, I: integral_constant_usize_8) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &AutodetectTypePrinter_const_u8(),
            *get_8_u8_ref_u8_ref_bbf3((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_9(this: *const Self, I: integral_constant_usize_9) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &AutodetectTypePrinter_const_u8(),
            *get_9_u8_ref_u8_ref_a742((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_array_Simd128_2_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::PrintUserValue_Simd128_void(
            &mut AutodetectTypePrinter_const_Simd128(),
            get_0_Simd128_ref_Simd128_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::PrintUserValue_Simd128_void(
            &mut AutodetectTypePrinter_const_Simd128(),
            get_1_Simd128_ref_Simd128_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_array_Simd128_3_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::PrintUserValue_Simd128_void(
            &mut AutodetectTypePrinter_const_Simd128(),
            get_0_Simd128_ref_4ad5((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::PrintUserValue_Simd128_void(
            &mut AutodetectTypePrinter_const_Simd128(),
            get_1_Simd128_ref_d4a3((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::PrintUserValue_Simd128_void(
            &mut AutodetectTypePrinter_const_Simd128(),
            get_2_Simd128_ref_f029((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_array_Simd128_4_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::PrintUserValue_Simd128_void(
            &mut AutodetectTypePrinter_const_Simd128(),
            get_0_Simd128_ref_6a53((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::PrintUserValue_Simd128_void(
            &mut AutodetectTypePrinter_const_Simd128(),
            get_1_Simd128_ref_0a22((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::PrintUserValue_Simd128_void(
            &mut AutodetectTypePrinter_const_Simd128(),
            get_2_Simd128_ref_e1e5((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::PrintUserValue_Simd128_void(
            &mut AutodetectTypePrinter_const_Simd128(),
            get_3_Simd128_ref_9a09((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_pair_string_Value_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectTypePrinter_const_string().PrintUserValue_string(
            get_0_string_ref_Value_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue_Value(
            &mut AutodetectTypePrinter_const_Value(),
            get_1_string_ref_Value_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_i32_i32_vector_u8_bool_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_i32(
            &AutodetectTypePrinter_const_i32(),
            *get_0_i32_ref_effb((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_i32(
            &AutodetectTypePrinter_const_i32(),
            *get_1_i32_ref_42b9((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue_vector_u8(
            &mut AutodetectTypePrinter_const_vector_u8(),
            get_2_i32_ref_0384((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_bool(
            &AutodetectTypePrinter_const_bool(),
            *get_3_i32_ref_10d7((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_i32_i32_vector_u8_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_i32(
            &AutodetectTypePrinter_const_i32(),
            *__Cr_get_0_i32_ref_i32_ref_vector_u8_ref_tuple_i32_ref_i32_ref_vector_u8_ref_ref_1086_1d839((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_i32(
            &AutodetectTypePrinter_const_i32(),
            *__Cr_get_1_i32_ref_i32_ref_vector_u8_ref_tuple_i32_ref_i32_ref_vector_u8_ref_ref_1086_0c06c((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue_vector_u8(
            &mut AutodetectTypePrinter_const_vector_u8(),
            __Cr_get_2_i32_ref_i32_ref_vector_u8_ref_tuple_i32_ref_i32_ref_vector_u8_ref_ref_1086_5127e((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_i32_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_i32(
            &AutodetectTypePrinter_const_i32(),
            *__Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_d3ad_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::PrintUserValue_array_Simd128_4(
            &mut AutodetectTypePrinter_const_array_Simd128_4(),
            get_0_671b((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::PrintUserValue_FuzzExtMulPairwiseTree(
            &mut AutodetectTypePrinter_const_FuzzExtMulPairwiseTree(),
            get_1_6625((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_i32(
            &AutodetectTypePrinter_const_i32(),
            *get_2_19fa((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_bool(
            &AutodetectTypePrinter_const_bool(),
            *get_3_a41f((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_set_i32_set_i32_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue_set_i32(
            &mut AutodetectTypePrinter_const_set_i32(),
            get_0_set_i32_ref_set_i32_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue_set_i32(
            &mut AutodetectTypePrinter_const_set_i32(),
            get_1_set_i32_ref_set_i32_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_string_string_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectTypePrinter_const_string().PrintUserValue_string(
            __Cr_get_0_string_ref_string_ref_tuple_string_ref_string_ref_ref_1086_41930((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectTypePrinter_const_string().PrintUserValue_string(
            __Cr_get_1_string_ref_string_ref_tuple_string_ref_string_ref_ref_1086_43507((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_string_Flags_vector_u8_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectTypePrinter_const_string().PrintUserValue_string(
            get_0_string_ref_a898((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue_Flags(
            &mut AutodetectTypePrinter_const_Flags(),
            get_1_string_ref_e4d1((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue_vector_u8(
            &mut AutodetectTypePrinter_const_vector_u8(),
            get_2_string_ref_cdb6((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_string_Flags_vector_u16_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectTypePrinter_const_string().PrintUserValue_string(
            get_0_string_ref_2535((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue_Flags(
            &mut AutodetectTypePrinter_const_Flags(),
            get_1_string_ref_658d((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue_vector_u16(
            &mut AutodetectTypePrinter_const_vector_u16(),
            get_2_string_ref_784a((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_string_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectTypePrinter_const_string().PrintUserValue_string(
            __Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_vector_i32_i32_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue_vector_i32(
            &mut AutodetectTypePrinter_const_vector_i32(),
            __Cr_get_0_vector_i32_ref_i32_ref_tuple_vector_i32_ref_i32_ref_ref_1086_f75dc((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_i32(
            &AutodetectTypePrinter_const_i32(),
            *__Cr_get_1_vector_i32_ref_i32_ref_tuple_vector_i32_ref_i32_ref_ref_1086_385e7((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_vector_Module_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue_vector_Module(
            &mut AutodetectTypePrinter_const_vector_Module(),
            get_0_vector_Module_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_ModuleGraphSpec_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::PrintUserValue_ModuleGraphSpec_void(
            &mut AutodetectTypePrinter_const_ModuleGraphSpec(),
            get_0_ModuleGraphSpec_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_403c_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &AutodetectTypePrinter_const_WasmOpcode(),
            *get_0_WasmOpcode_ref_20bf((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::PrintUserValue_array_Simd128_3(
            &mut AutodetectTypePrinter_const_array_Simd128_3(),
            get_1_WasmOpcode_ref_a6d8((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_i32(
            &AutodetectTypePrinter_const_i32(),
            *get_2_WasmOpcode_ref_ad2f((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_bool(
            &AutodetectTypePrinter_const_bool(),
            *get_3_WasmOpcode_ref_2589((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_WasmOpcode_Float32_Float32_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &AutodetectTypePrinter_const_WasmOpcode(),
            *get_0_WasmOpcode_ref_9cfd((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::PrintUserValue_Float32_void(
            &mut AutodetectTypePrinter_const_Float32(),
            get_1_WasmOpcode_ref_20ed((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::PrintUserValue_Float32_void(
            &mut AutodetectTypePrinter_const_Float32(),
            get_2_WasmOpcode_ref_b743((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_WasmOpcode_Float32_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &AutodetectTypePrinter_const_WasmOpcode(),
            *get_0_WasmOpcode_ref_Float32_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::PrintUserValue_Float32_void(
            &mut AutodetectTypePrinter_const_Float32(),
            get_1_WasmOpcode_ref_Float32_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_664a_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &AutodetectTypePrinter_const_WasmOpcode(),
            *get_0_WasmOpcode_ref_655b((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &AutodetectTypePrinter_const_WasmOpcode(),
            *get_1_WasmOpcode_ref_383e((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::PrintUserValue_Simd128_void(
            &mut AutodetectTypePrinter_const_Simd128(),
            get_2_WasmOpcode_ref_0d53((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue_vector_FuzzBinopOp(
            &mut AutodetectTypePrinter_const_vector_FuzzBinopOp(),
            get_3_WasmOpcode_ref_ae65((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_1ae5_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &AutodetectTypePrinter_const_WasmOpcode(),
            *get_0_WasmOpcode_ref_ea20((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_10(this: *const Self, I: integral_constant_usize_10) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_i32(
            &AutodetectTypePrinter_const_i32(),
            *get_10_0677((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_11(this: *const Self, I: integral_constant_usize_11) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_bool(
            &AutodetectTypePrinter_const_bool(),
            *get_11_6243((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &AutodetectTypePrinter_const_WasmOpcode(),
            *get_1_WasmOpcode_ref_9627((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &AutodetectTypePrinter_const_WasmOpcode(),
            *get_2_WasmOpcode_ref_9a01((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::PrintUserValue_array_Simd128_4(
            &mut AutodetectTypePrinter_const_array_Simd128_4(),
            get_3_WasmOpcode_ref_a795((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_4(this: *const Self, I: integral_constant_usize_4) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::PrintUserValue_array_u8_16(
            &mut AutodetectTypePrinter_const_array_u8_16(),
            get_4_WasmOpcode_ref_4e20((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_5(this: *const Self, I: integral_constant_usize_5) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::PrintUserValue_array_u8_16(
            &mut AutodetectTypePrinter_const_array_u8_16(),
            get_5_WasmOpcode_ref_e248((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_6(this: *const Self, I: integral_constant_usize_6) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::PrintUserValue_array_u8_16(
            &mut AutodetectTypePrinter_const_array_u8_16(),
            get_6_WasmOpcode_ref_3307((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_7(this: *const Self, I: integral_constant_usize_7) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::PrintUserValue_array_u8_16(
            &mut AutodetectTypePrinter_const_array_u8_16(),
            get_7_WasmOpcode_ref_ac9a((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_8(this: *const Self, I: integral_constant_usize_8) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::PrintUserValue_array_u8_16(
            &mut AutodetectTypePrinter_const_array_u8_16(),
            get_8_WasmOpcode_ref_ab2c((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_9(this: *const Self, I: integral_constant_usize_9) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::PrintUserValue_array_u8_16(
            &mut AutodetectTypePrinter_const_array_u8_16(),
            get_9_WasmOpcode_ref_965a((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_781a_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &AutodetectTypePrinter_const_WasmOpcode(),
            *get_0_WasmOpcode_ref_ddcd((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &AutodetectTypePrinter_const_WasmOpcode(),
            *get_1_WasmOpcode_ref_5d6a((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &AutodetectTypePrinter_const_WasmOpcode(),
            *get_2_WasmOpcode_ref_343e((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &AutodetectTypePrinter_const_WasmOpcode(),
            *get_3_WasmOpcode_ref_7f92((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_4(this: *const Self, I: integral_constant_usize_4) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::PrintUserValue_array_Simd128_2(
            &mut AutodetectTypePrinter_const_array_Simd128_2(),
            get_4_WasmOpcode_ref_c1aa((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_5(this: *const Self, I: integral_constant_usize_5) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_i32(
            &AutodetectTypePrinter_const_i32(),
            *get_5_WasmOpcode_ref_5629((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_6(this: *const Self, I: integral_constant_usize_6) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &AutodetectTypePrinter_const_u8(),
            *get_6_WasmOpcode_ref_112c((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_7(this: *const Self, I: integral_constant_usize_7) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_i32(
            &AutodetectTypePrinter_const_i32(),
            *get_7_WasmOpcode_ref_76d6((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_8(this: *const Self, I: integral_constant_usize_8) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_bool(
            &AutodetectTypePrinter_const_bool(),
            *get_8_WasmOpcode_ref_ec94((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_FuzzBinopOp_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &AutodetectTypePrinter_const_u8(),
            *get_0_u8_ref_u8_ref_bool_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &AutodetectTypePrinter_const_u8(),
            *get_1_u8_ref_u8_ref_bool_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_bool(
            &AutodetectTypePrinter_const_bool(),
            *get_2_u8_ref_u8_ref_bool_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_FuzzExtMulPairwiseOp_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &AutodetectTypePrinter_const_WasmOpcode(),
            *get_0_WasmOpcode_ref_b14d((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &AutodetectTypePrinter_const_WasmOpcode(),
            *get_1_WasmOpcode_ref_b859((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &AutodetectTypePrinter_const_u8(),
            *get_2_WasmOpcode_ref_1be8((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &AutodetectTypePrinter_const_u8(),
            *get_3_WasmOpcode_ref_43c5((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_FuzzExtMulPairwiseTree_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::PrintUserValue_FuzzExtMulPairwiseOp(
            &mut AutodetectTypePrinter_const_FuzzExtMulPairwiseOp(),
            get_0_0fa0((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::PrintUserValue_FuzzExtMulPairwiseOp(
            &mut AutodetectTypePrinter_const_FuzzExtMulPairwiseOp(),
            get_1_29ce((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &AutodetectTypePrinter_const_WasmOpcode(),
            *get_2_5a86((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &AutodetectTypePrinter_const_u8(),
            *get_3_bb6c((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_4(this: *const Self, I: integral_constant_usize_4) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_bool(
            &AutodetectTypePrinter_const_bool(),
            *get_4_2927((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_5(this: *const Self, I: integral_constant_usize_5) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &AutodetectTypePrinter_const_WasmOpcode(),
            *get_5_39f2((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_6(this: *const Self, I: integral_constant_usize_6) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_bool(
            &AutodetectTypePrinter_const_bool(),
            *get_6_794e((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_ArrayType_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::PrintUserValue_FieldType(
            &mut AutodetectTypePrinter_const_FieldType(),
            get_0_FieldType_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_FieldType_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue_ValType(
            &mut AutodetectTypePrinter_const_ValType(),
            get_0_ValType_ref_bool_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_bool(
            &AutodetectTypePrinter_const_bool(),
            *get_1_ValType_ref_bool_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_FunctionType_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue_vector_ValType(
            &mut AutodetectTypePrinter_const_vector_ValType(),
            get_0_2681((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue_vector_ValType(
            &mut AutodetectTypePrinter_const_vector_ValType(),
            get_1_6cda((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Module_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue_vector_RecursionGroup(
            &mut AutodetectTypePrinter_const_vector_RecursionGroup(),
            get_0_vector_RecursionGroup_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_NumType_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::PrintUserValue_ValueType(
            &mut AutodetectTypePrinter_const_ValueType(),
            get_0_ValueType_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_RecursionGroup_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue_vector_SubType(
            &mut AutodetectTypePrinter_const_vector_SubType(),
            get_0_vector_SubType_ref_bool_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_bool(
            &AutodetectTypePrinter_const_bool(),
            *get_1_vector_SubType_ref_bool_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_StructType_Lambda_610 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        if I.to_usize() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue_vector_FieldType(
            &mut AutodetectTypePrinter_const_vector_FieldType(),
            get_0_vector_FieldType_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_tuple_ModuleGraphSpec_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_tuple_ModuleGraphSpec_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_tuple_string_Flags_vector_u8_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_tuple_string_Flags_vector_u8_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_tuple_vector_Module_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_tuple_vector_Module_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_ValueType_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_ValueType_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_FuzzBinopOp_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_FuzzBinopOp_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_tuple_i32_i32_vector_u8_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_tuple_i32_i32_vector_u8_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_FieldType_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_FieldType_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_Module_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_Module_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_tuple_i32_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_tuple_i32_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_array_Simd128_3_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_array_Simd128_3_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_tuple_WasmOpcode_Float32_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_tuple_WasmOpcode_Float32_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_664a_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_664a_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_NumType_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_NumType_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_array_Simd128_4_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_array_Simd128_4_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_ArrayType_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_ArrayType_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_pair_string_Value_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_pair_string_Value_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_FuzzExtMulPairwiseOp_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_FuzzExtMulPairwiseOp_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_tuple_i32_i32_vector_u8_bool_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_tuple_i32_i32_vector_u8_bool_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_d3ad_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_d3ad_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_781a_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_781a_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_tuple_string_string_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_tuple_string_string_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_FunctionType_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_FunctionType_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_array_i32_4_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_array_i32_4_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_403c_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_403c_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_FuzzExtMulPairwiseTree_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_FuzzExtMulPairwiseTree_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_tuple_string_Flags_vector_u16_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_tuple_string_Flags_vector_u16_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_RecursionGroup_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_RecursionGroup_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_1ae5_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_1ae5_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_array_Simd128_2_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_array_Simd128_2_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_tuple_vector_i32_i32_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_tuple_vector_i32_i32_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_tuple_set_i32_set_i32_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_tuple_set_i32_set_i32_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_tuple_WasmOpcode_Float32_Float32_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_tuple_WasmOpcode_Float32_Float32_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_tuple_string_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_tuple_string_Lambda_610,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_StructType_Lambda_618 {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_StructType_Lambda_610,
}

impl AutodetectAggregatePrinter_PrintUserValue_array_i32_4_Lambda_618 {
    #[inline]
    pub unsafe fn call_7b56(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
        Is_4: integral_constant_usize_3,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_array_i32_4_Lambda_610::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AutodetectAggregatePrinter_PrintUserValue_array_i32_4_Lambda_610::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AutodetectAggregatePrinter_PrintUserValue_array_i32_4_Lambda_610::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
        AutodetectAggregatePrinter_PrintUserValue_array_i32_4_Lambda_610::call_integral_constant_usize_3(
            (*this).print_one,
            Is_4,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_618 {
    #[inline]
    pub unsafe fn call_0d90(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
        Is_4: integral_constant_usize_3,
        Is_5: integral_constant_usize_4,
        Is_6: integral_constant_usize_5,
        Is_7: integral_constant_usize_6,
        Is_8: integral_constant_usize_7,
        Is_9: integral_constant_usize_8,
        Is_10: integral_constant_usize_9,
        Is_11: integral_constant_usize_10,
        Is_12: integral_constant_usize_11,
        Is_13: integral_constant_usize_12,
        Is_14: integral_constant_usize_13,
        Is_15: integral_constant_usize_14,
        Is_16: integral_constant_usize_15,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
        AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610::call_integral_constant_usize_3(
            (*this).print_one,
            Is_4,
        );
        AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610::call_integral_constant_usize_4(
            (*this).print_one,
            Is_5,
        );
        AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610::call_integral_constant_usize_5(
            (*this).print_one,
            Is_6,
        );
        AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610::call_integral_constant_usize_6(
            (*this).print_one,
            Is_7,
        );
        AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610::call_integral_constant_usize_7(
            (*this).print_one,
            Is_8,
        );
        AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610::call_integral_constant_usize_8(
            (*this).print_one,
            Is_9,
        );
        AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610::call_integral_constant_usize_9(
            (*this).print_one,
            Is_10,
        );
        AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610::call_integral_constant_usize_10(
            (*this).print_one,
            Is_11,
        );
        AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610::call_integral_constant_usize_11(
            (*this).print_one,
            Is_12,
        );
        AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610::call_integral_constant_usize_12(
            (*this).print_one,
            Is_13,
        );
        AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610::call_integral_constant_usize_13(
            (*this).print_one,
            Is_14,
        );
        AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610::call_integral_constant_usize_14(
            (*this).print_one,
            Is_15,
        );
        AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610::call_integral_constant_usize_15(
            (*this).print_one,
            Is_16,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_array_Simd128_2_Lambda_618 {
    #[inline]
    pub unsafe fn call_7b58(this: *const Self, Is: integral_constant_usize_0, Is_2: integral_constant_usize_1) {
        AutodetectAggregatePrinter_PrintUserValue_array_Simd128_2_Lambda_610::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AutodetectAggregatePrinter_PrintUserValue_array_Simd128_2_Lambda_610::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_array_Simd128_3_Lambda_618 {
    #[inline]
    pub unsafe fn call_e8f0(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_array_Simd128_3_Lambda_610::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AutodetectAggregatePrinter_PrintUserValue_array_Simd128_3_Lambda_610::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AutodetectAggregatePrinter_PrintUserValue_array_Simd128_3_Lambda_610::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_array_Simd128_4_Lambda_618 {
    #[inline]
    pub unsafe fn call_9bb9(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
        Is_4: integral_constant_usize_3,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_array_Simd128_4_Lambda_610::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AutodetectAggregatePrinter_PrintUserValue_array_Simd128_4_Lambda_610::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AutodetectAggregatePrinter_PrintUserValue_array_Simd128_4_Lambda_610::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
        AutodetectAggregatePrinter_PrintUserValue_array_Simd128_4_Lambda_610::call_integral_constant_usize_3(
            (*this).print_one,
            Is_4,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_pair_string_Value_Lambda_618 {
    #[inline]
    pub unsafe fn call_7326(this: *const Self, Is: integral_constant_usize_0, Is_2: integral_constant_usize_1) {
        AutodetectAggregatePrinter_PrintUserValue_pair_string_Value_Lambda_610::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AutodetectAggregatePrinter_PrintUserValue_pair_string_Value_Lambda_610::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_i32_i32_vector_u8_bool_Lambda_618 {
    #[inline]
    pub unsafe fn call_1c6a(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
        Is_4: integral_constant_usize_3,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_tuple_i32_i32_vector_u8_bool_Lambda_610::call_integral_constant_usize_0((*this).print_one, Is);
        AutodetectAggregatePrinter_PrintUserValue_tuple_i32_i32_vector_u8_bool_Lambda_610::call_integral_constant_usize_1((*this).print_one, Is_2);
        AutodetectAggregatePrinter_PrintUserValue_tuple_i32_i32_vector_u8_bool_Lambda_610::call_integral_constant_usize_2((*this).print_one, Is_3);
        AutodetectAggregatePrinter_PrintUserValue_tuple_i32_i32_vector_u8_bool_Lambda_610::call_integral_constant_usize_3((*this).print_one, Is_4);
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_i32_i32_vector_u8_Lambda_618 {
    #[inline]
    pub unsafe fn call_b612(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_tuple_i32_i32_vector_u8_Lambda_610::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AutodetectAggregatePrinter_PrintUserValue_tuple_i32_i32_vector_u8_Lambda_610::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AutodetectAggregatePrinter_PrintUserValue_tuple_i32_i32_vector_u8_Lambda_610::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_i32_Lambda_618 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        AutodetectAggregatePrinter_PrintUserValue_tuple_i32_Lambda_610::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_d3ad_Lambda_618 {
    #[inline]
    pub unsafe fn call_9637(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
        Is_4: integral_constant_usize_3,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_d3ad_Lambda_610::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AutodetectAggregatePrinter_PrintUserValue_d3ad_Lambda_610::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AutodetectAggregatePrinter_PrintUserValue_d3ad_Lambda_610::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
        AutodetectAggregatePrinter_PrintUserValue_d3ad_Lambda_610::call_integral_constant_usize_3(
            (*this).print_one,
            Is_4,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_set_i32_set_i32_Lambda_618 {
    #[inline]
    pub unsafe fn call_ccd5(this: *const Self, Is: integral_constant_usize_0, Is_2: integral_constant_usize_1) {
        AutodetectAggregatePrinter_PrintUserValue_tuple_set_i32_set_i32_Lambda_610::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AutodetectAggregatePrinter_PrintUserValue_tuple_set_i32_set_i32_Lambda_610::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_string_string_Lambda_618 {
    #[inline]
    pub unsafe fn call_5601(this: *const Self, Is: integral_constant_usize_0, Is_2: integral_constant_usize_1) {
        AutodetectAggregatePrinter_PrintUserValue_tuple_string_string_Lambda_610::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AutodetectAggregatePrinter_PrintUserValue_tuple_string_string_Lambda_610::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_string_Flags_vector_u8_Lambda_618 {
    #[inline]
    pub unsafe fn call_585e(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_tuple_string_Flags_vector_u8_Lambda_610::call_integral_constant_usize_0((*this).print_one, Is);
        AutodetectAggregatePrinter_PrintUserValue_tuple_string_Flags_vector_u8_Lambda_610::call_integral_constant_usize_1((*this).print_one, Is_2);
        AutodetectAggregatePrinter_PrintUserValue_tuple_string_Flags_vector_u8_Lambda_610::call_integral_constant_usize_2((*this).print_one, Is_3);
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_string_Flags_vector_u16_Lambda_618 {
    #[inline]
    pub unsafe fn call_4e38(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_tuple_string_Flags_vector_u16_Lambda_610::call_integral_constant_usize_0((*this).print_one, Is);
        AutodetectAggregatePrinter_PrintUserValue_tuple_string_Flags_vector_u16_Lambda_610::call_integral_constant_usize_1((*this).print_one, Is_2);
        AutodetectAggregatePrinter_PrintUserValue_tuple_string_Flags_vector_u16_Lambda_610::call_integral_constant_usize_2((*this).print_one, Is_3);
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_string_Lambda_618 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        AutodetectAggregatePrinter_PrintUserValue_tuple_string_Lambda_610::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_vector_i32_i32_Lambda_618 {
    #[inline]
    pub unsafe fn call_886d(this: *const Self, Is: integral_constant_usize_0, Is_2: integral_constant_usize_1) {
        AutodetectAggregatePrinter_PrintUserValue_tuple_vector_i32_i32_Lambda_610::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AutodetectAggregatePrinter_PrintUserValue_tuple_vector_i32_i32_Lambda_610::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_vector_Module_Lambda_618 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        AutodetectAggregatePrinter_PrintUserValue_tuple_vector_Module_Lambda_610::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_ModuleGraphSpec_Lambda_618 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        AutodetectAggregatePrinter_PrintUserValue_tuple_ModuleGraphSpec_Lambda_610::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_403c_Lambda_618 {
    #[inline]
    pub unsafe fn call_e5ba(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
        Is_4: integral_constant_usize_3,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_403c_Lambda_610::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AutodetectAggregatePrinter_PrintUserValue_403c_Lambda_610::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AutodetectAggregatePrinter_PrintUserValue_403c_Lambda_610::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
        AutodetectAggregatePrinter_PrintUserValue_403c_Lambda_610::call_integral_constant_usize_3(
            (*this).print_one,
            Is_4,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_WasmOpcode_Float32_Float32_Lambda_618 {
    #[inline]
    pub unsafe fn call_eb09(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_tuple_WasmOpcode_Float32_Float32_Lambda_610::call_integral_constant_usize_0((*this).print_one, Is);
        AutodetectAggregatePrinter_PrintUserValue_tuple_WasmOpcode_Float32_Float32_Lambda_610::call_integral_constant_usize_1((*this).print_one, Is_2);
        AutodetectAggregatePrinter_PrintUserValue_tuple_WasmOpcode_Float32_Float32_Lambda_610::call_integral_constant_usize_2((*this).print_one, Is_3);
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_WasmOpcode_Float32_Lambda_618 {
    #[inline]
    pub unsafe fn call_62ee(this: *const Self, Is: integral_constant_usize_0, Is_2: integral_constant_usize_1) {
        AutodetectAggregatePrinter_PrintUserValue_tuple_WasmOpcode_Float32_Lambda_610::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AutodetectAggregatePrinter_PrintUserValue_tuple_WasmOpcode_Float32_Lambda_610::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_664a_Lambda_618 {
    #[inline]
    pub unsafe fn call_1d4b(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
        Is_4: integral_constant_usize_3,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_664a_Lambda_610::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AutodetectAggregatePrinter_PrintUserValue_664a_Lambda_610::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AutodetectAggregatePrinter_PrintUserValue_664a_Lambda_610::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
        AutodetectAggregatePrinter_PrintUserValue_664a_Lambda_610::call_integral_constant_usize_3(
            (*this).print_one,
            Is_4,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_1ae5_Lambda_618 {
    #[inline]
    pub unsafe fn call_78eb(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
        Is_4: integral_constant_usize_3,
        Is_5: integral_constant_usize_4,
        Is_6: integral_constant_usize_5,
        Is_7: integral_constant_usize_6,
        Is_8: integral_constant_usize_7,
        Is_9: integral_constant_usize_8,
        Is_10: integral_constant_usize_9,
        Is_11: integral_constant_usize_10,
        Is_12: integral_constant_usize_11,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_1ae5_Lambda_610::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AutodetectAggregatePrinter_PrintUserValue_1ae5_Lambda_610::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AutodetectAggregatePrinter_PrintUserValue_1ae5_Lambda_610::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
        AutodetectAggregatePrinter_PrintUserValue_1ae5_Lambda_610::call_integral_constant_usize_3(
            (*this).print_one,
            Is_4,
        );
        AutodetectAggregatePrinter_PrintUserValue_1ae5_Lambda_610::call_integral_constant_usize_4(
            (*this).print_one,
            Is_5,
        );
        AutodetectAggregatePrinter_PrintUserValue_1ae5_Lambda_610::call_integral_constant_usize_5(
            (*this).print_one,
            Is_6,
        );
        AutodetectAggregatePrinter_PrintUserValue_1ae5_Lambda_610::call_integral_constant_usize_6(
            (*this).print_one,
            Is_7,
        );
        AutodetectAggregatePrinter_PrintUserValue_1ae5_Lambda_610::call_integral_constant_usize_7(
            (*this).print_one,
            Is_8,
        );
        AutodetectAggregatePrinter_PrintUserValue_1ae5_Lambda_610::call_integral_constant_usize_8(
            (*this).print_one,
            Is_9,
        );
        AutodetectAggregatePrinter_PrintUserValue_1ae5_Lambda_610::call_integral_constant_usize_9(
            (*this).print_one,
            Is_10,
        );
        AutodetectAggregatePrinter_PrintUserValue_1ae5_Lambda_610::call_integral_constant_usize_10(
            (*this).print_one,
            Is_11,
        );
        AutodetectAggregatePrinter_PrintUserValue_1ae5_Lambda_610::call_integral_constant_usize_11(
            (*this).print_one,
            Is_12,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_781a_Lambda_618 {
    #[inline]
    pub unsafe fn call_6f4b(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
        Is_4: integral_constant_usize_3,
        Is_5: integral_constant_usize_4,
        Is_6: integral_constant_usize_5,
        Is_7: integral_constant_usize_6,
        Is_8: integral_constant_usize_7,
        Is_9: integral_constant_usize_8,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_781a_Lambda_610::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AutodetectAggregatePrinter_PrintUserValue_781a_Lambda_610::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AutodetectAggregatePrinter_PrintUserValue_781a_Lambda_610::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
        AutodetectAggregatePrinter_PrintUserValue_781a_Lambda_610::call_integral_constant_usize_3(
            (*this).print_one,
            Is_4,
        );
        AutodetectAggregatePrinter_PrintUserValue_781a_Lambda_610::call_integral_constant_usize_4(
            (*this).print_one,
            Is_5,
        );
        AutodetectAggregatePrinter_PrintUserValue_781a_Lambda_610::call_integral_constant_usize_5(
            (*this).print_one,
            Is_6,
        );
        AutodetectAggregatePrinter_PrintUserValue_781a_Lambda_610::call_integral_constant_usize_6(
            (*this).print_one,
            Is_7,
        );
        AutodetectAggregatePrinter_PrintUserValue_781a_Lambda_610::call_integral_constant_usize_7(
            (*this).print_one,
            Is_8,
        );
        AutodetectAggregatePrinter_PrintUserValue_781a_Lambda_610::call_integral_constant_usize_8(
            (*this).print_one,
            Is_9,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_FuzzBinopOp_Lambda_618 {
    #[inline]
    pub unsafe fn call_c335(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_FuzzBinopOp_Lambda_610::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AutodetectAggregatePrinter_PrintUserValue_FuzzBinopOp_Lambda_610::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AutodetectAggregatePrinter_PrintUserValue_FuzzBinopOp_Lambda_610::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_FuzzExtMulPairwiseOp_Lambda_618 {
    #[inline]
    pub unsafe fn call_7e06(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
        Is_4: integral_constant_usize_3,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_FuzzExtMulPairwiseOp_Lambda_610::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AutodetectAggregatePrinter_PrintUserValue_FuzzExtMulPairwiseOp_Lambda_610::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AutodetectAggregatePrinter_PrintUserValue_FuzzExtMulPairwiseOp_Lambda_610::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
        AutodetectAggregatePrinter_PrintUserValue_FuzzExtMulPairwiseOp_Lambda_610::call_integral_constant_usize_3(
            (*this).print_one,
            Is_4,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_FuzzExtMulPairwiseTree_Lambda_618 {
    #[inline]
    pub unsafe fn call_0a67(
        this: *const Self,
        Is: integral_constant_usize_0,
        Is_2: integral_constant_usize_1,
        Is_3: integral_constant_usize_2,
        Is_4: integral_constant_usize_3,
        Is_5: integral_constant_usize_4,
        Is_6: integral_constant_usize_5,
        Is_7: integral_constant_usize_6,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_FuzzExtMulPairwiseTree_Lambda_610::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AutodetectAggregatePrinter_PrintUserValue_FuzzExtMulPairwiseTree_Lambda_610::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
        AutodetectAggregatePrinter_PrintUserValue_FuzzExtMulPairwiseTree_Lambda_610::call_integral_constant_usize_2(
            (*this).print_one,
            Is_3,
        );
        AutodetectAggregatePrinter_PrintUserValue_FuzzExtMulPairwiseTree_Lambda_610::call_integral_constant_usize_3(
            (*this).print_one,
            Is_4,
        );
        AutodetectAggregatePrinter_PrintUserValue_FuzzExtMulPairwiseTree_Lambda_610::call_integral_constant_usize_4(
            (*this).print_one,
            Is_5,
        );
        AutodetectAggregatePrinter_PrintUserValue_FuzzExtMulPairwiseTree_Lambda_610::call_integral_constant_usize_5(
            (*this).print_one,
            Is_6,
        );
        AutodetectAggregatePrinter_PrintUserValue_FuzzExtMulPairwiseTree_Lambda_610::call_integral_constant_usize_6(
            (*this).print_one,
            Is_7,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_ArrayType_Lambda_618 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        AutodetectAggregatePrinter_PrintUserValue_ArrayType_Lambda_610::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_FieldType_Lambda_618 {
    #[inline]
    pub unsafe fn call_3186(this: *const Self, Is: integral_constant_usize_0, Is_2: integral_constant_usize_1) {
        AutodetectAggregatePrinter_PrintUserValue_FieldType_Lambda_610::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AutodetectAggregatePrinter_PrintUserValue_FieldType_Lambda_610::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_FunctionType_Lambda_618 {
    #[inline]
    pub unsafe fn call_a280(this: *const Self, Is: integral_constant_usize_0, Is_2: integral_constant_usize_1) {
        AutodetectAggregatePrinter_PrintUserValue_FunctionType_Lambda_610::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AutodetectAggregatePrinter_PrintUserValue_FunctionType_Lambda_610::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Module_Lambda_618 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        AutodetectAggregatePrinter_PrintUserValue_Module_Lambda_610::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_NumType_Lambda_618 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        AutodetectAggregatePrinter_PrintUserValue_NumType_Lambda_610::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_RecursionGroup_Lambda_618 {
    #[inline]
    pub unsafe fn call_32e2(this: *const Self, Is: integral_constant_usize_0, Is_2: integral_constant_usize_1) {
        AutodetectAggregatePrinter_PrintUserValue_RecursionGroup_Lambda_610::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
        AutodetectAggregatePrinter_PrintUserValue_RecursionGroup_Lambda_610::call_integral_constant_usize_1(
            (*this).print_one,
            Is_2,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_StructType_Lambda_618 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, Is: integral_constant_usize_0) {
        AutodetectAggregatePrinter_PrintUserValue_StructType_Lambda_610::call_integral_constant_usize_0(
            (*this).print_one,
            Is,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnknownPrinter {
    pub _empty: u8,
}

impl UnknownPrinter {
    #[inline]
    pub unsafe fn PrintUserValue_Value(this: *mut Self, v: *const Value, out: FormatRawSink, mode: PrintMode) {
        if mode == print_mode::kHumanReadable {
            // Some standard types have operator<<.
        }
        Format(out, &FormatSpecTemplate::new(c"<unprintable value>".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_map_string_Value(
        this: *mut Self,
        v: *const map_string_Value,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        if mode == print_mode::kHumanReadable {
            // Some standard types have operator<<.
        }
        Format(out, &FormatSpecTemplate::new(c"<unprintable value>".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_set_i32(this: *mut Self, v: *const set_i32, out: FormatRawSink, mode: PrintMode) {
        if mode == print_mode::kHumanReadable {
            // Some standard types have operator<<.
        }
        Format(out, &FormatSpecTemplate::new(c"<unprintable value>".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_variant_GenericKind_u32(
        this: *mut Self,
        v: *const variant_GenericKind_u32,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        if mode == print_mode::kHumanReadable {
            // Some standard types have operator<<.
        }
        Format(out, &FormatSpecTemplate::new(c"<unprintable value>".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_ad13(
        this: *mut Self,
        v: *const variant_FunctionType_a37b,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        if mode == print_mode::kHumanReadable {
            // Some standard types have operator<<.
        }
        Format(out, &FormatSpecTemplate::new(c"<unprintable value>".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_variant_NumType_RefType(
        this: *mut Self,
        v: *const variant_NumType_RefType,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        if mode == print_mode::kHumanReadable {
            // Some standard types have operator<<.
        }
        Format(out, &FormatSpecTemplate::new(c"<unprintable value>".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_vector_Value(
        this: *mut Self,
        v: *const __Cr_vector_Value_e452e,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        if mode == print_mode::kHumanReadable {
            // Some standard types have operator<<.
        }
        Format(out, &FormatSpecTemplate::new(c"<unprintable value>".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_vector_i32(
        this: *mut Self,
        v: *const vector_i32,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        if mode == print_mode::kHumanReadable {
            // Some standard types have operator<<.
        }
        Format(out, &FormatSpecTemplate::new(c"<unprintable value>".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_vector_u8(this: *mut Self, v: *const vector_u8, out: FormatRawSink, mode: PrintMode) {
        if mode == print_mode::kHumanReadable {
            // Some standard types have operator<<.
        }
        Format(out, &FormatSpecTemplate::new(c"<unprintable value>".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_vector_u16(
        this: *mut Self,
        v: *const __Cr_vector_u16_afb8d,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        if mode == print_mode::kHumanReadable {
            // Some standard types have operator<<.
        }
        Format(out, &FormatSpecTemplate::new(c"<unprintable value>".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_vector_DriverActionSpec(
        this: *mut Self,
        v: *const vector_DriverActionSpec,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        if mode == print_mode::kHumanReadable {
            // Some standard types have operator<<.
        }
        Format(out, &FormatSpecTemplate::new(c"<unprintable value>".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_vector_EdgeSpec(
        this: *mut Self,
        v: *const vector_EdgeSpec,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        if mode == print_mode::kHumanReadable {
            // Some standard types have operator<<.
        }
        Format(out, &FormatSpecTemplate::new(c"<unprintable value>".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_vector_SourceModuleSpec(
        this: *mut Self,
        v: *const vector_SourceModuleSpec,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        if mode == print_mode::kHumanReadable {
            // Some standard types have operator<<.
        }
        Format(out, &FormatSpecTemplate::new(c"<unprintable value>".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_vector_StmtSpec(
        this: *mut Self,
        v: *const vector_StmtSpec,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        if mode == print_mode::kHumanReadable {
            // Some standard types have operator<<.
        }
        Format(out, &FormatSpecTemplate::new(c"<unprintable value>".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_vector_SyntheticModuleKind(
        this: *mut Self,
        v: *const vector_SyntheticModuleKind,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        if mode == print_mode::kHumanReadable {
            // Some standard types have operator<<.
        }
        Format(out, &FormatSpecTemplate::new(c"<unprintable value>".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_vector_FuzzBinopOp(
        this: *mut Self,
        v: *const vector_FuzzBinopOp,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        if mode == print_mode::kHumanReadable {
            // Some standard types have operator<<.
        }
        Format(out, &FormatSpecTemplate::new(c"<unprintable value>".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_vector_FieldType(
        this: *mut Self,
        v: *const vector_FieldType,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        if mode == print_mode::kHumanReadable {
            // Some standard types have operator<<.
        }
        Format(out, &FormatSpecTemplate::new(c"<unprintable value>".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_vector_Module(
        this: *mut Self,
        v: *const vector_Module,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        if mode == print_mode::kHumanReadable {
            // Some standard types have operator<<.
        }
        Format(out, &FormatSpecTemplate::new(c"<unprintable value>".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_vector_RecursionGroup(
        this: *mut Self,
        v: *const vector_RecursionGroup,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        if mode == print_mode::kHumanReadable {
            // Some standard types have operator<<.
        }
        Format(out, &FormatSpecTemplate::new(c"<unprintable value>".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_vector_SubType(
        this: *mut Self,
        v: *const vector_SubType,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        if mode == print_mode::kHumanReadable {
            // Some standard types have operator<<.
        }
        Format(out, &FormatSpecTemplate::new(c"<unprintable value>".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_vector_ValType(
        this: *mut Self,
        v: *const vector_ValType,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        if mode == print_mode::kHumanReadable {
            // Some standard types have operator<<.
        }
        Format(out, &FormatSpecTemplate::new(c"<unprintable value>".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_Flags(this: *mut Self, v: *const Flags, out: FormatRawSink, mode: PrintMode) {
        if mode == print_mode::kHumanReadable {
            // Some standard types have operator<<.
        }
        Format(out, &FormatSpecTemplate::new(c"<unprintable value>".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_SharedFlag(
        this: *mut Self,
        v: *const SharedFlag,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        if mode == print_mode::kHumanReadable {
            // Some standard types have operator<<.
        }
        Format(out, &FormatSpecTemplate::new(c"<unprintable value>".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_RefType(this: *mut Self, v: *const RefType, out: FormatRawSink, mode: PrintMode) {
        if mode == print_mode::kHumanReadable {
            // Some standard types have operator<<.
        }
        Format(out, &FormatSpecTemplate::new(c"<unprintable value>".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_SubType(this: *mut Self, v: *const SubType, out: FormatRawSink, mode: PrintMode) {
        if mode == print_mode::kHumanReadable {
            // Some standard types have operator<<.
        }
        Format(out, &FormatSpecTemplate::new(c"<unprintable value>".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_ValType(this: *mut Self, v: *const ValType, out: FormatRawSink, mode: PrintMode) {
        if mode == print_mode::kHumanReadable {
            // Some standard types have operator<<.
        }
        Format(out, &FormatSpecTemplate::new(c"<unprintable value>".as_ptr()));
    }
}

pub unsafe fn AutodetectTypePrinter_Value() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_bool() -> IntegralPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    IntegralPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_i8() -> IntegralPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    IntegralPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_const_Value() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_const_bool() -> IntegralPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    IntegralPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_const_i32() -> IntegralPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    IntegralPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_const_array_u8_16() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_const_array_Simd128_2() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_const_array_Simd128_3() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_const_array_Simd128_4() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_const_set_i32() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_const_string() -> StringPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    StringPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_const_vector_i32() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_const_vector_u8() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_const_vector_u16() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_const_vector_FuzzBinopOp() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_const_vector_FieldType() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_const_vector_Module() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_const_vector_RecursionGroup() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_const_vector_SubType() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_const_vector_ValType() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_const_u8() -> IntegralPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    IntegralPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_const_ModuleGraphSpec() -> CustomPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    CustomPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_const_Flags() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_const_Float32() -> CustomPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    CustomPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_const_Simd128() -> CustomPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    CustomPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_const_FuzzExtMulPairwiseOp() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_const_FuzzExtMulPairwiseTree() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_const_ValueType() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_const_WasmOpcode() -> IntegralPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    IntegralPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_const_FieldType() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_const_ValType() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_f64() -> FloatingPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    FloatingPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_i32() -> IntegralPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    IntegralPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_array_i32_4() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_array_u8_16() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_array_Simd128_2() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_array_Simd128_3() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_array_Simd128_4() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_map_string_Value() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_pair_string_Value() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_set_i32() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_string() -> StringPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    StringPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_tuple_i32_i32_vector_u8_bool() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_tuple_i32_i32_vector_u8() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_tuple_i32() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_2db6() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_tuple_set_i32_set_i32() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_tuple_string_string() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_tuple_string_Flags_vector_u8() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_tuple_string_Flags_vector_u16() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_tuple_string() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_tuple_vector_i32_i32() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_tuple_vector_Module() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_tuple_ModuleGraphSpec() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_34b9() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_tuple_WasmOpcode_Float32_Float32() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_tuple_WasmOpcode_Float32() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_28d7() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_c092() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_2181() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_variant_GenericKind_u32() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_78f9() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_variant_NumType_RefType() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_vector_Value() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_vector_i32() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_vector_u8() -> StringPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    StringPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_vector_u16() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_vector_DriverActionSpec() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_vector_EdgeSpec() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_vector_SourceModuleSpec() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_vector_StmtSpec() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_vector_SyntheticModuleKind() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_vector_FuzzBinopOp() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_vector_FieldType() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_vector_Module() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_vector_RecursionGroup() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_vector_SubType() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_vector_ValType() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_u8() -> IntegralPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    IntegralPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_u32() -> IntegralPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    IntegralPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_u16() -> IntegralPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    IntegralPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_DefaultExportKind() -> IntegralPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    IntegralPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_DriverActionKind() -> IntegralPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    IntegralPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_DriverActionSpec() -> CustomPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    CustomPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_EdgeKind() -> IntegralPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    IntegralPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_EdgeSpec() -> CustomPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    CustomPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_ModuleGraphSpec() -> CustomPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    CustomPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_OpKind() -> IntegralPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    IntegralPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_SourceModuleSpec() -> CustomPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    CustomPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_StmtSpec() -> CustomPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    CustomPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_SyntheticModuleKind() -> IntegralPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    IntegralPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_ThenExportSpec() -> CustomPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    CustomPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_ThenSettleKind() -> IntegralPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    IntegralPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_WrapperKind() -> IntegralPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    IntegralPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_Flags() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_SharedFlag() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_Float32() -> CustomPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    CustomPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_Simd128() -> CustomPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    CustomPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_Flag() -> IntegralPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    IntegralPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_FuzzBinopOp() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_FuzzExtMulPairwiseTree() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_GenericKind() -> IntegralPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    IntegralPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_Nullability() -> IntegralPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    IntegralPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_ValueType() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_WasmOpcode() -> IntegralPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    IntegralPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_ArrayType() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_FieldType() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_FunctionType() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_Module() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_NumType() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_RecursionGroup() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_RefType() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_StructType() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_SubType() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_ValType() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

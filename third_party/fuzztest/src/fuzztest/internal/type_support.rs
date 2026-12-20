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
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__math::traits::{isfinite, isfinite_f64, isfinite_rtf80, isnan_f64};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{
    __Cr_vector_Value_e452e, __Cr_vector_a38e9, vector_BigO, vector_FieldType, vector_FuzzBinopOp,
    vector_FuzzExtMulPairwiseTree, vector_JsType, vector_Module, vector_Nullability, vector_RecursionGroup,
    vector_SubType, vector_ValType, vector_ValueType, vector_i32, vector_i8, vector_u16, vector_vector_u16,
    vector_vector_u8,
};
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::ctype::{isdigit, isprint};
use crate::lib::json::value::Value;
use crate::lib::limits::{
    numeric_limits_f32_max_digits10_, numeric_limits_f64_max_digits10_, numeric_limits_rtf80_max_digits10_,
};
use crate::lib::list::{
    __Cr_op_ne_T_T_7f2bb, __list_const_iterator, __list_const_iterator_d148, list_6dd3, list_98dd, list_CopyableAny,
    list_ElementOfImplCorpusType, list_c7b7, list_c801, list_db77, list_ff33, list_i32,
    list_tuple_ElementOfImplCorpusType_u8, list_tuple_i8, list_tuple_string_CopyableAny,
    list_tuple_u8_ElementOfImplCorpusType,
};
use crate::lib::map::map_string_Value;
use crate::lib::set::set_i32;
use crate::lib::string::string;
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef;
use crate::lib::third_party::abseil_cpp::absl::numeric::int128::{int128, uint128};
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate_524292_262148_524292, str_format_internal_FormatSpecTemplate_19611,
    str_format_internal_FormatSpecTemplate_9b98b,
};
use crate::lib::third_party::abseil_cpp::absl::strings::match_::{StartsWith, StrContains};
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::FormatRawSink;
use crate::lib::third_party::abseil_cpp::absl::strings::strip::ConsumeSuffix;
use crate::lib::tuple::{
    __Cr___tuple_impl_0466d, __Cr___tuple_impl_15775, __Cr___tuple_impl_1adcf, __Cr___tuple_impl_1bf51,
    __Cr___tuple_impl_236c9, __Cr___tuple_impl_27517, __Cr___tuple_impl_30883, __Cr___tuple_impl_35c87,
    __Cr___tuple_impl_373bb, __Cr___tuple_impl_509b5, __Cr___tuple_impl_71311, __Cr___tuple_impl_9d9cf,
    __Cr___tuple_impl_aa877, __Cr___tuple_impl_de653, __Cr___tuple_impl_de887, __Cr___tuple_impl_ef43b,
    __Cr___tuple_impl_f4d9d, __Cr_get_T_1086_022f3, __Cr_get_T_1086_084c3, __Cr_get_T_1086_09dd7,
    __Cr_get_T_1086_16b43, __Cr_get_T_1086_18215, __Cr_get_T_1086_185f7, __Cr_get_T_1086_18ce7, __Cr_get_T_1086_2212f,
    __Cr_get_T_1086_24ac1, __Cr_get_T_1086_24f11, __Cr_get_T_1086_2b8bb, __Cr_get_T_1086_30b05, __Cr_get_T_1086_3285f,
    __Cr_get_T_1086_3baf9, __Cr_get_T_1086_3e63d, __Cr_get_T_1086_3e839, __Cr_get_T_1086_462c7, __Cr_get_T_1086_491a7,
    __Cr_get_T_1086_49e67, __Cr_get_T_1086_4b98f, __Cr_get_T_1086_590e9, __Cr_get_T_1086_5b9e9, __Cr_get_T_1086_5bf33,
    __Cr_get_T_1086_62765, __Cr_get_T_1086_64bc9, __Cr_get_T_1086_6a7c5, __Cr_get_T_1086_72bb9, __Cr_get_T_1086_7899b,
    __Cr_get_T_1086_7ae05, __Cr_get_T_1086_81b4d, __Cr_get_T_1086_84869, __Cr_get_T_1086_85a2b, __Cr_get_T_1086_8d299,
    __Cr_get_T_1086_9ce53, __Cr_get_T_1086_a109f, __Cr_get_T_1086_a459b, __Cr_get_T_1086_b62b9, __Cr_get_T_1086_b7b3b,
    __Cr_get_T_1086_c0815, __Cr_get_T_1086_c9005, __Cr_get_T_1086_cbc09, __Cr_get_T_1086_cebdb, __Cr_get_T_1086_d19f7,
    __Cr_get_T_1086_dd313, __Cr_get_T_1086_e06a1, __Cr_get_T_1086_e128f, __Cr_get_T_1086_e6171, __Cr_get_T_1086_e8f4d,
    __Cr_get_T_1086_f83fd, __Cr_get_T_1086_fc0fd, __Cr_get_T_1086_fec45, __Cr_get_T_1094_2d401,
    __Cr_get_tuple_CopyableAny_ref_CopyableAny_ref_ref_1086_07fe5,
    __Cr_get_tuple_CopyableAny_ref_CopyableAny_ref_ref_1086_cd449,
    __Cr_get_tuple_i32_ref_i32_ref_i32_ref_i32_ref_ref_1086_28365,
    __Cr_get_tuple_i32_ref_i32_ref_i32_ref_i32_ref_ref_1086_29715,
    __Cr_get_tuple_i32_ref_i32_ref_i32_ref_i32_ref_ref_1086_e703f,
    __Cr_get_tuple_i32_ref_i32_ref_i32_ref_i32_ref_ref_1086_f5e13,
    __Cr_get_tuple_i32_ref_i32_ref_vector_u8_ref_ref_1086_37f05,
    __Cr_get_tuple_i32_ref_i32_ref_vector_u8_ref_ref_1086_4ce17,
    __Cr_get_tuple_i32_ref_i32_ref_vector_u8_ref_ref_1086_acd3f,
    __Cr_get_tuple_list_i32_ref_list_i32_ref_ref_1086_49641, __Cr_get_tuple_list_i32_ref_list_i32_ref_ref_1086_7693d,
    __Cr_get_tuple_string_ref_CopyableAny_ref_ref_1086_10d45, __Cr_get_tuple_string_ref_CopyableAny_ref_ref_1086_b6ab3,
    __Cr_get_tuple_string_ref_string_ref_ref_1086_1c71d, __Cr_get_tuple_string_ref_string_ref_ref_1086_c83ff,
    __Cr_get_tuple_vector_i32_ref_i32_ref_ref_1086_4c319, __Cr_get_tuple_vector_i32_ref_i32_ref_ref_1086_a1371,
    __Cr_tuple_273e7, __Cr_tuple_39ed7, __Cr_tuple_5e5fd, __Cr_tuple_78ba7, __Cr_tuple_ae173,
    __Cr_tuple_i32_ref_i32_ref_i32_ref_i32_ref_6d381, __Cr_tuple_i32_ref_i32_ref_vector_u8_ref_78261,
    __Cr_tuple_string_ref_string_ref_63dea, __Cr_tuple_vector_i32_ref_i32_ref_ba3ab, __tuple_impl_41d2, tuple_1705,
    tuple_17fb, tuple_1b51, tuple_225c, tuple_243e, tuple_292b, tuple_4b37, tuple_59c5, tuple_5abf, tuple_5bd2,
    tuple_64ec, tuple_6b53, tuple_7018, tuple_7b50, tuple_7caf, tuple_8356, tuple_8723,
    tuple_ASTNode_CopyableAny_CopyableAny, tuple_CopyableAny_7dda, tuple_CopyableAny_aefe,
    tuple_ElementOfImplCorpusType_u8, tuple_InRangeImpl_u8_6429, tuple_Simd128_ref_Simd128_ref, tuple_Simd128_ref_c67b,
    tuple_Simd128_ref_efc2, tuple_ValType_ref_bool_ref, tuple_WasmOpcode_25df, tuple_WasmOpcode_7741,
    tuple_WasmOpcode_913c, tuple_WasmOpcode_Float32, tuple_WasmOpcode_Float32_Float32, tuple_WasmOpcode_ca5a,
    tuple_WasmOpcode_ref_2ed7, tuple_WasmOpcode_ref_8bdb, tuple_WasmOpcode_ref_Float32_ref, tuple_WasmOpcode_ref_b009,
    tuple_WasmOpcode_ref_d830, tuple_WasmOpcode_ref_eda1, tuple_WasmOpcode_ref_f45b, tuple_array_Simd128_4_a123,
    tuple_array_i32_4, tuple_b38f, tuple_c20e, tuple_cdce, tuple_cefd, tuple_d73d, tuple_ead1, tuple_f4d3, tuple_f893,
    tuple_ff39, tuple_fff1, tuple_i32_i32_tuple_i32, tuple_i32_i32_vector_u8, tuple_i32_i32_vector_u8_bool,
    tuple_i32_ref_i32_ref_a331, tuple_list_i32_list_i32, tuple_set_i32_ref_set_i32_ref, tuple_set_i32_set_i32,
    tuple_string_CopyableAny, tuple_string_Flags_vector_u16, tuple_string_Flags_vector_u8, tuple_string_ref_4e6b,
    tuple_string_ref_85d2, tuple_string_ref_Value_ref, tuple_string_string, tuple_u8_ref_u8_ref_4417,
    tuple_u8_ref_u8_ref_bool_ref, tuple_vector_SubType_ref_bool_ref, tuple_vector_i32_i32,
};
use crate::lib::variant::{
    __Cr_get_T_1378_1c6b7, __Cr_get_T_1378_45a01, __Cr_get_T_1378_52a39, __Cr_get_T_1378_7ec69, __Cr_get_T_1378_99c31,
    __Cr_get_T_1378_a4a37, __Cr_get_T_1378_a6db1, __Cr_get_T_1378_c24db, __Cr_variant_38731,
    __union_0_0_ElementOfImplCorpusType_i32, variant_00fe, variant_37e9, variant_CopyableAny_dc04,
    variant_CopyableAny_f486, variant_ElementOfImplCorpusType_u32, variant_ExitCodeT_SignalT,
    variant_FunctionType_a37b, variant_d3fa, variant_e1d0, variant_ede0, variant_i8_ElementOfImplCorpusType,
};
use crate::src::base::flags::Flags;
use crate::src::common::simd128::Simd128;
use crate::src::regexp::regexp_flags::Flag;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{GenericKind, Nullability, ValueType};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::copies::lib::__memory::construct_at::destroy_at_4276;
use crate::test_::unittests::copies::lib::list::list_24c3;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::FormatSpecTemplate;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::{
    Format, Format_DriverActionSpec, Format_EdgeSpec, Format_Float32, Format_ModuleGraphSpec, Format_Simd128,
    Format_SourceModuleSpec, Format_StmtSpec, Format_ThenExportSpec, Format_const_i8_ptr,
    Format_const_i8_ptr_string_view, Format_i8, Format_i8_i8, Format_int128, Format_string,
    Format_string_const_i8_ptr_string_view, Format_string_usize, Format_string_view, Format_u8, Format_u8_u8,
    Format_uint128, StrFormat_i32_f32, StrFormat_i32_f64, StrFormat_i32_rtf80,
};
use crate::test_::unittests::copies::lib::tuple::{
    __Cr___tuple_impl_c7c5_0c7c5, __tuple_impl_0162, __tuple_impl_0955, __tuple_impl_0d2a, __tuple_impl_1eca,
    __tuple_impl_21e9, __tuple_impl_2246, __tuple_impl_2678, __tuple_impl_2842, __tuple_impl_30aa, __tuple_impl_3a27,
    __tuple_impl_4276, __tuple_impl_4588, __tuple_impl_477c, __tuple_impl_4a9f, __tuple_impl_505c, __tuple_impl_5c39,
    __tuple_impl_69ad, __tuple_impl_6ce4, __tuple_impl_6d97, __tuple_impl_72e5, __tuple_impl_7588, __tuple_impl_7923,
    __tuple_impl_7b67, __tuple_impl_82a2, __tuple_impl_8387, __tuple_impl_9901, __tuple_impl_9fdf, __tuple_impl_a29b,
    __tuple_impl_ac59, __tuple_impl_ae3b, __tuple_impl_b181, __tuple_impl_b895, __tuple_impl_bdd7, __tuple_impl_c66a,
    __tuple_impl_c86d, __tuple_impl_c92a, __tuple_impl_ca44, __tuple_impl_ca9e, __tuple_impl_cb8e, __tuple_impl_ce5d,
    __tuple_impl_d4aa, __tuple_impl_d752, __tuple_impl_da3f, __tuple_impl_da61, __tuple_impl_db2c, __tuple_impl_df00,
    __tuple_impl_eabc, __tuple_impl_f250, __tuple_impl_f7e0, get_0_0147, get_0_02d5, get_0_0957, get_0_0af7,
    get_0_0fa0, get_0_1319, get_0_1f47, get_0_25bd, get_0_2681, get_0_26ed, get_0_3260, get_0_32ef, get_0_35c1,
    get_0_3c26, get_0_3f3c, get_0_4746, get_0_4779, get_0_4872, get_0_4cb4, get_0_50cd, get_0_5284, get_0_53f6,
    get_0_552d, get_0_59d6, get_0_5d6d, get_0_61f6, get_0_671b, get_0_6ab7, get_0_6cd7, get_0_6dc3, get_0_6e4e,
    get_0_6eb7, get_0_7066, get_0_77bb, get_0_7aeb, get_0_8a2e, get_0_9799, get_0_9988, get_0_9a9c,
    get_0_Domain_Simd128_1487, get_0_Domain_Simd128_Domain_Simd128_1094, get_0_Domain_Simd128_d622,
    get_0_Domain_Value_5c01, get_0_Domain_Value_9943, get_0_InRangeImpl_i8_7e27, get_0_InRangeImpl_u8_5ee8,
    get_0_Simd128_ref_4ad5, get_0_Simd128_ref_6a53, get_0_Simd128_ref_Simd128_ref, get_0_ValType_ref_bool_ref,
    get_0_WasmOpcode_ref_20bf, get_0_WasmOpcode_ref_655b, get_0_WasmOpcode_ref_9cfd, get_0_WasmOpcode_ref_Float32_ref,
    get_0_WasmOpcode_ref_b14d, get_0_WasmOpcode_ref_ddcd, get_0_WasmOpcode_ref_ea20, get_0_a029, get_0_afc7,
    get_0_b095, get_0_b09e, get_0_b11b, get_0_ba62, get_0_bea3, get_0_c459, get_0_d3c2, get_0_d864, get_0_df2e,
    get_0_e12d, get_0_e134, get_0_ee87, get_0_f8ac, get_0_f986, get_0_i32_i32_tuple_i32_1094,
    get_0_set_i32_ref_set_i32_ref, get_0_string_ref_2535, get_0_string_ref_Value_ref, get_0_string_ref_a898,
    get_0_u8_ref_u8_ref_bool_ref, get_0_vector_SubType_ref_bool_ref, get_10_0677, get_10_1421, get_10_8879,
    get_10_d1a0, get_10_d54d, get_10_d6cb, get_11_25e5, get_11_334e, get_11_4729, get_11_6243, get_11_9edb,
    get_11_d33e, get_12_0558, get_12_83e4, get_12_f33a, get_13_ee83, get_14_206e, get_15_edc9, get_1_0723, get_1_185f,
    get_1_19e0, get_1_1e28, get_1_20a1, get_1_2199, get_1_29ce, get_1_2c28, get_1_3e2a, get_1_3ebc, get_1_3fad,
    get_1_449c, get_1_479c, get_1_525c, get_1_5fd1, get_1_61b6, get_1_61c8, get_1_6275, get_1_6625, get_1_69d9,
    get_1_6af0, get_1_6bed, get_1_6cda, get_1_7298, get_1_73ea, get_1_790e, get_1_827e, get_1_898d, get_1_899d,
    get_1_89ca, get_1_91c4, get_1_9340, get_1_9afa, get_1_Domain_Simd128_03b1,
    get_1_Domain_Simd128_Domain_Simd128_1094, get_1_Domain_Simd128_a72e, get_1_Domain_Value_66cb,
    get_1_Domain_Value_d1a0, get_1_InRangeImpl_i8_e73b, get_1_InRangeImpl_u8_2f51, get_1_Simd128_ref_0a22,
    get_1_Simd128_ref_Simd128_ref, get_1_Simd128_ref_d4a3, get_1_ValType_ref_bool_ref, get_1_WasmOpcode_ref_20ed,
    get_1_WasmOpcode_ref_383e, get_1_WasmOpcode_ref_5d6a, get_1_WasmOpcode_ref_9627, get_1_WasmOpcode_ref_Float32_ref,
    get_1_WasmOpcode_ref_a6d8, get_1_WasmOpcode_ref_b859, get_1_a27b, get_1_ab47, get_1_b1f6, get_1_b573, get_1_b668,
    get_1_bdd0, get_1_c00a, get_1_c1e8, get_1_c3d3, get_1_cd7b, get_1_cfd4, get_1_d24e, get_1_d30e, get_1_d745,
    get_1_e1f2, get_1_e4cc, get_1_e790, get_1_ee9c, get_1_f4eb, get_1_f527, get_1_fbf6, get_1_fd32,
    get_1_i32_i32_tuple_i32_1094, get_1_set_i32_ref_set_i32_ref, get_1_string_ref_658d, get_1_string_ref_Value_ref,
    get_1_string_ref_e4d1, get_1_u8_ref_u8_ref_bool_ref, get_1_vector_SubType_ref_bool_ref, get_2_025d, get_2_0859,
    get_2_0a6d, get_2_0b3f, get_2_1312, get_2_1403, get_2_19fa, get_2_21da, get_2_2a77, get_2_37e9, get_2_39d7,
    get_2_41c7, get_2_4561, get_2_5a86, get_2_636b, get_2_7695, get_2_8a2d, get_2_99ba, get_2_9c2a, get_2_9dac,
    get_2_9ead, get_2_Domain_Simd128_1e1c, get_2_Domain_Simd128_d6ff, get_2_Domain_Value_4779, get_2_Domain_Value_eee4,
    get_2_InRangeImpl_u8_a0e7, get_2_Simd128_ref_e1e5, get_2_Simd128_ref_f029, get_2_WasmOpcode_ref_0d53,
    get_2_WasmOpcode_ref_1be8, get_2_WasmOpcode_ref_343e, get_2_WasmOpcode_ref_9a01, get_2_WasmOpcode_ref_ad2f,
    get_2_WasmOpcode_ref_b743, get_2_a49b, get_2_a6d9, get_2_a94e, get_2_ae75, get_2_b0b8, get_2_b233, get_2_c3a2,
    get_2_cae7, get_2_d332, get_2_e3c6, get_2_f5fe, get_2_fa6f, get_2_fe01, get_2_i32_i32_tuple_i32_1094,
    get_2_string_ref_784a, get_2_string_ref_cdb6, get_2_u8_ref_u8_ref_bool_ref, get_3_038d, get_3_13a4, get_3_1b65,
    get_3_2d1d, get_3_3721, get_3_461a, get_3_5757, get_3_6ebc, get_3_732f, get_3_845a, get_3_Domain_Simd128_d13d,
    get_3_Domain_Value_3fed, get_3_InRangeImpl_u8_5c4f, get_3_Simd128_ref_9a09, get_3_WasmOpcode_ref_2589,
    get_3_WasmOpcode_ref_43c5, get_3_WasmOpcode_ref_7f92, get_3_WasmOpcode_ref_a795, get_3_WasmOpcode_ref_ae65,
    get_3_a41f, get_3_a970, get_3_aaa3, get_3_ae0a, get_3_b773, get_3_bb6c, get_3_c155, get_3_c99d, get_3_ed03,
    get_3_f6e1, get_4_285a, get_4_2927, get_4_3452, get_4_4b1b, get_4_5a17, get_4_6cfb, get_4_6de1, get_4_831a,
    get_4_InRangeImpl_u8_9efe, get_4_WasmOpcode_ref_4e20, get_4_WasmOpcode_ref_c1aa, get_4_c576, get_5_39f2,
    get_5_81ba, get_5_82a9, get_5_8dce, get_5_InRangeImpl_u8_04d3, get_5_WasmOpcode_ref_5629,
    get_5_WasmOpcode_ref_e248, get_5_c81b, get_5_cf17, get_5_eddc, get_6_76f6, get_6_794e, get_6_9ded,
    get_6_InRangeImpl_u8_41b1, get_6_WasmOpcode_ref_112c, get_6_WasmOpcode_ref_3307, get_6_da95, get_6_e810,
    get_6_fbc9, get_6_fc7d, get_7_14d4, get_7_7e39, get_7_8c5e, get_7_InRangeImpl_u8_66f1, get_7_WasmOpcode_ref_76d6,
    get_7_WasmOpcode_ref_ac9a, get_7_b030, get_7_e085, get_7_fa9e, get_8_0c45, get_8_2551, get_8_62d7, get_8_760e,
    get_8_9065, get_8_InRangeImpl_u8_3f14, get_8_WasmOpcode_ref_ab2c, get_8_WasmOpcode_ref_ec94, get_8_a351,
    get_9_2301, get_9_2ea2, get_9_711f, get_9_81a5, get_9_InRangeImpl_u8_d66d, get_9_WasmOpcode_ref_965a,
};
use crate::test_::unittests::copies::lib::variant::{
    get_0_56a9, get_0_5dc2, get_0_86fa, get_0_96e7, get_0_CopyableAny_7171, get_0_CopyableAny_fa7a, get_0_e767,
    get_0_i8_ElementOfImplCorpusType_1378, get_1_1c26, get_1_29e2, get_1_3809, get_1_5b72, get_1_CopyableAny_e6b4,
    get_1_cbca, get_1_i8_ElementOfImplCorpusType_1378, get_2_5680, get_2_9d0d, get_2_CopyableAny_04f2,
    get_3_CopyableAny_505c, variant_09ab, variant_1f78,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl_DriverActionKind, ElementOfImpl_EdgeKind, ElementOfImpl_GenericKind, ElementOfImpl_OpKind,
    ElementOfImpl_SyntheticModuleKind, ElementOfImpl_ThenSettleKind, ElementOfImpl_WasmOpcode,
    ElementOfImpl_WrapperKind,
};
use crate::test_::unittests::json::json_unittest::ArbitraryJsonPrimitive_Lambda;
use crate::test_::unittests::regexp::regexp_fuzzer::{ArbitraryBytes_Lambda, ArbitraryFlags_Lambda_54};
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
    internal_no_adl_ConstructorOf_Lambda_1075_c851b,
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
    AggregateOfImpl_tuple_string_0_4be0, AggregateOfImpl_tuple_string_0_cf4a, internal_AggregateOfImpl_090a7,
    internal_AggregateOfImpl_3fc51, internal_AggregateOfImpl_59aa1, internal_AggregateOfImpl_5d043,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImpl_bool, ArbitraryImpl_f64, ArbitraryImpl_string,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl_Flag;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl_map_string_Value_0029, AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
    ContainerOfImplBase_69ee, ContainerOfImplBase_7ef9, ContainerOfImplBase_80f1, SequenceContainerOfImpl,
    SequenceContainerOfImpl_0fef, SequenceContainerOfImpl_4edc, SequenceContainerOfImpl_6df2,
    SequenceContainerOfImpl_a678, SequenceContainerOfImpl_cccd, SequenceContainerOfImpl_string_InRangeImpl_i8,
    SequenceContainerOfImpl_vector_EdgeSpec_0b25, SequenceContainerOfImpl_vector_FieldType_ad7d,
    SequenceContainerOfImpl_vector_Module_Domain_Module, SequenceContainerOfImpl_vector_StmtSpec_3667,
    SequenceContainerOfImpl_vector_SubType_db79, SequenceContainerOfImpl_vector_ValType_dc8a,
    SequenceContainerOfImpl_vector_Value_Domain_Value, SequenceContainerOfImpl_vector_i32_InRangeImpl_i32,
    SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16, SequenceContainerOfImpl_vector_u16_fa3a,
    SequenceContainerOfImpl_vector_u16_fd77, SequenceContainerOfImpl_vector_u8_7bbb,
    SequenceContainerOfImpl_vector_u8_8317, SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{Domain, Domain_Flags};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase_ArbitraryImpl_bool_bool, DomainBase_ArbitraryImpl_f64_f64, DomainBase_ArbitraryImpl_u32_u32,
    DomainBase_InRangeImpl_i32_i32, DomainBase_InRangeImpl_i8_i8, DomainBase_InRangeImpl_u8_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType, ElementOfImpl_SharedFlag,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl_PatternNode};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl_Lambda_3383, MapImpl_Lambda_3ac6, MapImpl_Lambda_4042, MapImpl_Lambda_5faa, MapImpl_Lambda_InRangeImpl_i32,
    MapImpl_Lambda_e246, MapImpl_Lambda_e38c, MapImpl_fn_9d1d, MapImpl_fn_Domain_Value, MapImpl_fn_fb3d,
    internal_MapImpl_Lambda_InRangeImpl_i8_ff510,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImpl_8399, OneOfImpl_9ab7, OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8, OneOfImpl_a0e3, OneOfImpl_bebd,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImpl_53a7, VariantOfImpl_8c94, VariantOfImpl_fd79,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    BindAggregate_1716, BindAggregate_1cae, BindAggregate_1db7, BindAggregate_28a3, BindAggregate_2c45,
    BindAggregate_3b7f, BindAggregate_3ff1, BindAggregate_41e1, BindAggregate_462a, BindAggregate_5f15,
    BindAggregate_6214, BindAggregate_6684, BindAggregate_79c4, BindAggregate_8be5, BindAggregate_9543,
    BindAggregate_b403, BindAggregate_b4d9, BindAggregate_ca09, BindAggregate_ca0a, BindAggregate_caa6,
    BindAggregate_const_array_i32_4, BindAggregate_const_array_u8_16, BindAggregate_const_tuple_i32_i32_vector_u8,
    BindAggregate_const_tuple_list_i32_list_i32, BindAggregate_const_tuple_string_CopyableAny,
    BindAggregate_const_tuple_string_string, BindAggregate_const_tuple_vector_i32_i32, BindAggregate_de46,
    DetectBindAggregate, DetectBindAggregate_11f1, DetectBindAggregate_42b5, DetectBindAggregate_524e,
    DetectBindAggregate_89ac, DetectBindAggregate_93e4, DetectBindAggregate_c94d,
    DetectBindAggregate_const_ArrayType_1, DetectBindAggregate_const_FieldType_2,
    DetectBindAggregate_const_FunctionType_2, DetectBindAggregate_const_FuzzBinopOp_3,
    DetectBindAggregate_const_FuzzExtMulPairwiseOp_4, DetectBindAggregate_const_FuzzExtMulPairwiseTree_7,
    DetectBindAggregate_const_Module_1, DetectBindAggregate_const_NumType_1,
    DetectBindAggregate_const_RecursionGroup_2, DetectBindAggregate_const_StructType_1,
    DetectBindAggregate_const_ValueType_0, DetectBindAggregate_const_array_Simd128_2_2,
    DetectBindAggregate_const_array_Simd128_3_3, DetectBindAggregate_const_array_Simd128_4_4,
    DetectBindAggregate_const_array_i32_4_4, DetectBindAggregate_const_array_u8_16_16,
    DetectBindAggregate_const_pair_string_Value_2, DetectBindAggregate_const_tuple_WasmOpcode_Float32_2,
    DetectBindAggregate_const_tuple_i32_i32_vector_u8_3, DetectBindAggregate_const_tuple_set_i32_set_i32_2,
    DetectBindAggregate_const_tuple_string_string_2, DetectBindAggregate_const_tuple_vector_i32_i32_2,
    DetectBindAggregate_d35a, DetectBindAggregate_d853, DetectBindAggregate_f6dc,
    internal_ApplyIndex_12_Lambda_Lambda_54_0612b, internal_ApplyIndex_12_Lambda_Lambda_54_dbfd4,
    internal_ApplyIndex_13_Lambda_Lambda_54_3e674, internal_ApplyIndex_13_Lambda_Lambda_54_ea417,
    internal_ApplyIndex_16_Lambda_Lambda_54_ba4d8, internal_ApplyIndex_16_Lambda_Lambda_54_f3a97,
    internal_ApplyIndex_1_Lambda_Lambda_54_114f8, internal_ApplyIndex_1_Lambda_Lambda_54_190f3,
    internal_ApplyIndex_1_Lambda_Lambda_54_19dae, internal_ApplyIndex_1_Lambda_Lambda_54_2026f,
    internal_ApplyIndex_1_Lambda_Lambda_54_2498b, internal_ApplyIndex_1_Lambda_Lambda_54_24c34,
    internal_ApplyIndex_1_Lambda_Lambda_54_31db3, internal_ApplyIndex_1_Lambda_Lambda_54_32ebc,
    internal_ApplyIndex_1_Lambda_Lambda_54_40e7c, internal_ApplyIndex_1_Lambda_Lambda_54_418de,
    internal_ApplyIndex_1_Lambda_Lambda_54_42244, internal_ApplyIndex_1_Lambda_Lambda_54_46f8e,
    internal_ApplyIndex_1_Lambda_Lambda_54_4df8b, internal_ApplyIndex_1_Lambda_Lambda_54_4ea64,
    internal_ApplyIndex_1_Lambda_Lambda_54_4f8ef, internal_ApplyIndex_1_Lambda_Lambda_54_52feb,
    internal_ApplyIndex_1_Lambda_Lambda_54_53d59, internal_ApplyIndex_1_Lambda_Lambda_54_59e34,
    internal_ApplyIndex_1_Lambda_Lambda_54_60756, internal_ApplyIndex_1_Lambda_Lambda_54_651ac,
    internal_ApplyIndex_1_Lambda_Lambda_54_69bbe, internal_ApplyIndex_1_Lambda_Lambda_54_6e0de,
    internal_ApplyIndex_1_Lambda_Lambda_54_7184c, internal_ApplyIndex_1_Lambda_Lambda_54_7943a,
    internal_ApplyIndex_1_Lambda_Lambda_54_7a30c, internal_ApplyIndex_1_Lambda_Lambda_54_954e0,
    internal_ApplyIndex_1_Lambda_Lambda_54_95c57, internal_ApplyIndex_1_Lambda_Lambda_54_99b51,
    internal_ApplyIndex_1_Lambda_Lambda_54_a63da, internal_ApplyIndex_1_Lambda_Lambda_54_ad818,
    internal_ApplyIndex_1_Lambda_Lambda_54_ba1de, internal_ApplyIndex_1_Lambda_Lambda_54_c4e27,
    internal_ApplyIndex_1_Lambda_Lambda_54_c71e1, internal_ApplyIndex_1_Lambda_Lambda_54_ce686,
    internal_ApplyIndex_1_Lambda_Lambda_54_d12f2, internal_ApplyIndex_1_Lambda_Lambda_54_da31b,
    internal_ApplyIndex_1_Lambda_Lambda_54_da6aa, internal_ApplyIndex_1_Lambda_Lambda_54_dc196,
    internal_ApplyIndex_1_Lambda_Lambda_54_de5d5, internal_ApplyIndex_1_Lambda_Lambda_54_e24b8,
    internal_ApplyIndex_1_Lambda_Lambda_54_e7d40, internal_ApplyIndex_1_Lambda_Lambda_54_fc064,
    internal_ApplyIndex_2_Lambda_Lambda_54_06aa3, internal_ApplyIndex_2_Lambda_Lambda_54_1847e,
    internal_ApplyIndex_2_Lambda_Lambda_54_224fe, internal_ApplyIndex_2_Lambda_Lambda_54_235c1,
    internal_ApplyIndex_2_Lambda_Lambda_54_28438, internal_ApplyIndex_2_Lambda_Lambda_54_428e9,
    internal_ApplyIndex_2_Lambda_Lambda_54_5b1f1, internal_ApplyIndex_2_Lambda_Lambda_54_6b8f4,
    internal_ApplyIndex_2_Lambda_Lambda_54_70810, internal_ApplyIndex_2_Lambda_Lambda_54_79b65,
    internal_ApplyIndex_2_Lambda_Lambda_54_7dc60, internal_ApplyIndex_2_Lambda_Lambda_54_86235,
    internal_ApplyIndex_2_Lambda_Lambda_54_8746f, internal_ApplyIndex_2_Lambda_Lambda_54_914bf,
    internal_ApplyIndex_2_Lambda_Lambda_54_c3959, internal_ApplyIndex_2_Lambda_Lambda_54_cd6df,
    internal_ApplyIndex_2_Lambda_Lambda_54_d1b40, internal_ApplyIndex_2_Lambda_Lambda_54_e250a,
    internal_ApplyIndex_2_Lambda_Lambda_54_f4c3e, internal_ApplyIndex_2_Lambda_Lambda_54_f815c,
    internal_ApplyIndex_3_Lambda_Lambda_54_11796, internal_ApplyIndex_3_Lambda_Lambda_54_1fb89,
    internal_ApplyIndex_3_Lambda_Lambda_54_21ec6, internal_ApplyIndex_3_Lambda_Lambda_54_4630b,
    internal_ApplyIndex_3_Lambda_Lambda_54_4d24e, internal_ApplyIndex_3_Lambda_Lambda_54_5335d,
    internal_ApplyIndex_3_Lambda_Lambda_54_58e74, internal_ApplyIndex_3_Lambda_Lambda_54_59c5d,
    internal_ApplyIndex_3_Lambda_Lambda_54_75ea9, internal_ApplyIndex_3_Lambda_Lambda_54_7c1ce,
    internal_ApplyIndex_3_Lambda_Lambda_54_99374, internal_ApplyIndex_3_Lambda_Lambda_54_b3777,
    internal_ApplyIndex_3_Lambda_Lambda_54_b7848, internal_ApplyIndex_3_Lambda_Lambda_54_b82a9,
    internal_ApplyIndex_3_Lambda_Lambda_54_bc1e8, internal_ApplyIndex_3_Lambda_Lambda_54_d625e,
    internal_ApplyIndex_3_Lambda_Lambda_54_e573a, internal_ApplyIndex_3_Lambda_Lambda_54_ed90f,
    internal_ApplyIndex_3_Lambda_Lambda_54_f17e2, internal_ApplyIndex_4_Lambda_Lambda_54_05674,
    internal_ApplyIndex_4_Lambda_Lambda_54_11432, internal_ApplyIndex_4_Lambda_Lambda_54_170cf,
    internal_ApplyIndex_4_Lambda_Lambda_54_28277, internal_ApplyIndex_4_Lambda_Lambda_54_2acd1,
    internal_ApplyIndex_4_Lambda_Lambda_54_2b483, internal_ApplyIndex_4_Lambda_Lambda_54_3e25a,
    internal_ApplyIndex_4_Lambda_Lambda_54_41f18, internal_ApplyIndex_4_Lambda_Lambda_54_6046e,
    internal_ApplyIndex_4_Lambda_Lambda_54_71fb7, internal_ApplyIndex_4_Lambda_Lambda_54_9ec5d,
    internal_ApplyIndex_4_Lambda_Lambda_54_b163f, internal_ApplyIndex_4_Lambda_Lambda_54_e0569,
    internal_ApplyIndex_4_Lambda_Lambda_54_e8306, internal_ApplyIndex_5_Lambda_Lambda_54_7088a,
    internal_ApplyIndex_7_Lambda_Lambda_54_85ac9, internal_ApplyIndex_9_Lambda_Lambda_54_1188b,
    internal_ApplyIndex_9_Lambda_Lambda_54_aecd6, internal_ApplyIndex_Lambda_54_4fde9,
    internal_ApplyIndex_Lambda_54_a5151, internal_ApplyIndex_Lambda_54_f1f4f, internal_ApplyIndex_Lambda_54_fb35d,
    internal_BindAggregate_T_integral_constant_i32_1_276_54fbb, internal_Switch_2_Lambda_usize_Lambda_63_3e003,
    internal_Switch_2_Lambda_usize_Lambda_63_45b14, internal_Switch_2_Lambda_usize_Lambda_63_960de,
    internal_Switch_2_Lambda_usize_Lambda_63_a2faa, internal_Switch_2_Lambda_usize_Lambda_63_ab148,
    internal_Switch_2_Lambda_usize_Lambda_63_ad9a9, internal_Switch_2_Lambda_usize_Lambda_63_b737e,
    internal_Switch_2_Lambda_usize_Lambda_63_ebb1e, internal_Switch_3_Lambda_usize_Lambda_63_54a05,
    internal_Switch_3_Lambda_usize_Lambda_63_5f73d, internal_Switch_3_Lambda_usize_Lambda_63_d22d9,
    internal_Switch_4_Lambda_usize_Lambda_63_5b65e, internal_Switch_4_Lambda_usize_Lambda_63_cce50,
    internal_Switch_4_Lambda_usize_Lambda_63_f7c87,
};
use crate::third_party::fuzztest::src::fuzztest::internal::printer::{
    PrintMode, PrintValue, PrintValue_0881, PrintValue_0945, PrintValue_0b82, PrintValue_1277, PrintValue_190b,
    PrintValue_1bbc, PrintValue_1cfb, PrintValue_1fe6, PrintValue_214f, PrintValue_2363, PrintValue_27aa,
    PrintValue_3bc0, PrintValue_3e57, PrintValue_4044, PrintValue_4342, PrintValue_461f, PrintValue_46a0,
    PrintValue_4714, PrintValue_4ae1, PrintValue_4e5a, PrintValue_5819, PrintValue_6041, PrintValue_6287,
    PrintValue_63d7, PrintValue_6e67, PrintValue_71d4, PrintValue_727d, PrintValue_74c8, PrintValue_7941,
    PrintValue_7ff8, PrintValue_80eb, PrintValue_811d, PrintValue_8540, PrintValue_921a, PrintValue_9354,
    PrintValue_95aa, PrintValue_98cb, PrintValue_9b4a, PrintValue_ArbitraryImpl_bool, PrintValue_ArbitraryImpl_f64,
    PrintValue_ArbitraryImpl_i32, PrintValue_ArbitraryImpl_u16, PrintValue_ArbitraryImpl_u32,
    PrintValue_ArbitraryImpl_u8, PrintValue_BitFlagCombinationOfImpl_Flag, PrintValue_ElementOfImpl_DefaultExportKind,
    PrintValue_ElementOfImpl_DriverActionKind, PrintValue_ElementOfImpl_EdgeKind, PrintValue_ElementOfImpl_GenericKind,
    PrintValue_ElementOfImpl_Nullability, PrintValue_ElementOfImpl_OpKind, PrintValue_ElementOfImpl_SharedFlag,
    PrintValue_ElementOfImpl_ThenSettleKind, PrintValue_ElementOfImpl_ValueType, PrintValue_ElementOfImpl_WasmOpcode,
    PrintValue_ElementOfImpl_WrapperKind, PrintValue_ElementOfImpl_bool, PrintValue_ElementOfImpl_i32,
    PrintValue_ElementOfImpl_i8, PrintValue_ElementOfImpl_u32, PrintValue_ElementOfImpl_vector_u16,
    PrintValue_ElementOfImpl_vector_u8, PrintValue_InGrammarImpl_PatternNode, PrintValue_InRangeImpl_i32,
    PrintValue_InRangeImpl_i8, PrintValue_InRangeImpl_u32, PrintValue_InRangeImpl_u8,
    PrintValue_MapImpl_Lambda_InRangeImpl_i32, PrintValue_MapImpl_fn_Domain_Value, PrintValue_aa23, PrintValue_b206,
    PrintValue_b264, PrintValue_b673, PrintValue_b9b8, PrintValue_ba5f, PrintValue_bdc6, PrintValue_c3ec,
    PrintValue_c7f8, PrintValue_d381, PrintValue_d554, PrintValue_d939, PrintValue_e06d, PrintValue_e095,
    PrintValue_f392, PrintValue_f6c0, PrintValue_fafb, PrintValue_list_CopyableAny_ref,
    domain_implementor_PrintValue_MapImpl_Lambda_InRangeImpl_i8_MapImpl_Lambda_InRangeImpl_i8_ref_tuple_i8_ref__0a69f,
    domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_4b0bf,
    domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_d1903, print_mode,
};

pub unsafe fn PrintFloatingPointLiteral_f64(v: f64, out: FormatRawSink, suffix: basic_string_view<i8, char_traits_i8>) {
    // "%#.*gf" would get us a valid literal, but the result would be unreasonably
    // long. Unfortunately, both the retention of a decimal point and the
    // retention of trailing zeros are controlled by that flag for g, and that
    // format specifier is needed to reasonably choose between decimal and
    // exponential notation.
    let mut num_string = rt::room!(string);
    StrFormat_i32_f64(
        &raw mut num_string,
        &str_format_internal_FormatSpecTemplate_9b98b::<655355, 0x9fe00>::new(c"%.*g".as_ptr()),
        numeric_limits_f64_max_digits10_.p(),
        &raw const v,
    );
    let _num_string = rt::guard(&raw mut num_string);
    let needs_decimal = isfinite_f64(v)
        && !StrContains(string::to_string_view(&raw const num_string), b'.' as i8)
        && !StrContains(string::to_string_view(&raw const num_string), b'e' as i8);
    let needs_suffix = isfinite_f64(v);
    Format_string_const_i8_ptr_string_view(
        out,
        &FormatSpecTemplate_524292_262148_524292::new(c"%s%s%s".as_ptr()),
        &raw const num_string,
        if needs_decimal { c".".as_ptr() } else { rt::EMPTY.as_ptr() },
        &if needs_suffix {
            suffix
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: rt::EMPTY.as_ptr(),
                __size_: 0,
                _of: std::marker::PhantomData,
            }
        },
    );
}

pub unsafe fn PrintFloatingPointLiteral_f32(v: f32, out: FormatRawSink, suffix: basic_string_view<i8, char_traits_i8>) {
    // "%#.*gf" would get us a valid literal, but the result would be unreasonably
    // long. Unfortunately, both the retention of a decimal point and the
    // retention of trailing zeros are controlled by that flag for g, and that
    // format specifier is needed to reasonably choose between decimal and
    // exponential notation.
    let mut num_string = rt::room!(string);
    StrFormat_i32_f32(
        &raw mut num_string,
        &str_format_internal_FormatSpecTemplate_9b98b::<655355, 0x9fe00>::new(c"%.*g".as_ptr()),
        numeric_limits_f32_max_digits10_.p(),
        &raw const v,
    );
    let _num_string = rt::guard(&raw mut num_string);
    let needs_decimal = isfinite(v)
        && !StrContains(string::to_string_view(&raw const num_string), b'.' as i8)
        && !StrContains(string::to_string_view(&raw const num_string), b'e' as i8);
    let needs_suffix = isfinite(v);
    Format_string_const_i8_ptr_string_view(
        out,
        &FormatSpecTemplate_524292_262148_524292::new(c"%s%s%s".as_ptr()),
        &raw const num_string,
        if needs_decimal { c".".as_ptr() } else { rt::EMPTY.as_ptr() },
        &if needs_suffix {
            suffix
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: rt::EMPTY.as_ptr(),
                __size_: 0,
                _of: std::marker::PhantomData,
            }
        },
    );
}

pub unsafe fn PrintFloatingPointLiteral_rtf80(
    v: rt::f80,
    out: FormatRawSink,
    suffix: basic_string_view<i8, char_traits_i8>,
) {
    // "%#.*gf" would get us a valid literal, but the result would be unreasonably
    // long. Unfortunately, both the retention of a decimal point and the
    // retention of trailing zeros are controlled by that flag for g, and that
    // format specifier is needed to reasonably choose between decimal and
    // exponential notation.
    let mut num_string = rt::room!(string);
    StrFormat_i32_rtf80(
        &raw mut num_string,
        &str_format_internal_FormatSpecTemplate_9b98b::<655355, 0x9fe00>::new(c"%.*g".as_ptr()),
        numeric_limits_rtf80_max_digits10_.p(),
        &raw const v,
    );
    let _num_string = rt::guard(&raw mut num_string);
    let needs_decimal = isfinite_rtf80(v)
        && !StrContains(string::to_string_view(&raw const num_string), b'.' as i8)
        && !StrContains(string::to_string_view(&raw const num_string), b'e' as i8);
    let needs_suffix = isfinite_rtf80(v);
    Format_string_const_i8_ptr_string_view(
        out,
        &FormatSpecTemplate_524292_262148_524292::new(c"%s%s%s".as_ptr()),
        &raw const num_string,
        if needs_decimal { c".".as_ptr() } else { rt::EMPTY.as_ptr() },
        &if needs_suffix {
            suffix
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: rt::EMPTY.as_ptr(),
                __size_: 0,
                _of: std::marker::PhantomData,
            }
        },
    );
}

impl IntegralPrinter {
    pub unsafe fn PrintUserValue_bool(this: *const Self, v: bool, out: FormatRawSink, p3: PrintMode) {
        Format_const_i8_ptr(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<262148>::new(c"%s".as_ptr()),
            if v { c"true".as_ptr() } else { c"false".as_ptr() },
        );
    }

    pub unsafe fn PrintUserValue_uint128(this: *const Self, v: uint128, out: FormatRawSink, p3: PrintMode) {
        Format_uint128(out, &str_format_internal_FormatSpecTemplate_19611::<655355>::new(c"%d".as_ptr()), &raw const v);
    }

    pub unsafe fn PrintUserValue_int128(this: *const Self, v: int128, out: FormatRawSink, p3: PrintMode) {
        Format_int128(out, &str_format_internal_FormatSpecTemplate_19611::<655355>::new(c"%d".as_ptr()), &raw const v);
    }

    pub unsafe fn PrintUserValue(this: *const Self, v: i8, out: FormatRawSink, mode: PrintMode) {
        let unsigned_v = v as u8;
        match mode {
            print_mode::kHumanReadable => {
                if isprint(v as i32) != 0 {
                    Format_i8_i8(
                        out,
                        &str_format_internal_FormatSpecTemplate_9b98b::<0x1fffb, 0x1fffb>::new(c"'%c' (%d)".as_ptr()),
                        &raw const v,
                        &raw const v,
                    );
                } else {
                    Format_u8_u8(
                        out,
                        &str_format_internal_FormatSpecTemplate_9b98b::<655355, 655355>::new(c"0x%02x (%u)".as_ptr()),
                        &raw const unsigned_v,
                        &raw const unsigned_v,
                    );
                }
            }
            print_mode::kSourceCode => {
                if isprint(v as i32) != 0 {
                    Format_i8(
                        out,
                        &str_format_internal_FormatSpecTemplate_19611::<0x1fffb>::new(c"'%c'".as_ptr()),
                        &raw const v,
                    );
                } else {
                    Format_u8(
                        out,
                        &str_format_internal_FormatSpecTemplate_19611::<655355>::new(c"'\\%03o'".as_ptr()),
                        &raw const unsigned_v,
                    );
                }
            }
            _ => {}
        }
    }
}

pub unsafe fn PrintNonFinite(
    v: f64,
    nan: basic_string_view<i8, char_traits_i8>,
    type_: basic_string_view<i8, char_traits_i8>,
    out: FormatRawSink,
) {
    if isnan_f64(v) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"std::%s(\"\")".as_ptr()),
            &raw const nan,
        );
    } else {
        Format_const_i8_ptr_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_9b98b::<262148, 524292>::new(
                c"%sstd::numeric_limits<%s>::infinity()".as_ptr(),
            ),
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
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"nanf".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"float".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
                out,
            );
            return;
        }
        PrintFloatingPointLiteral_f32(
            v,
            out,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"f".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
    }

    pub unsafe fn PrintUserValue_f64(this: *const Self, v: f64, out: FormatRawSink, mode: PrintMode) {
        if mode == print_mode::kSourceCode && !isfinite_f64(v) {
            PrintNonFinite(
                v,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"nan".as_ptr(),
                    __size_: 3,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"double".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                out,
            );
            return;
        }
        PrintFloatingPointLiteral_f64(
            v,
            out,
            basic_string_view::<i8, char_traits_i8> {
                __data_: rt::EMPTY.as_ptr(),
                __size_: 0,
                _of: std::marker::PhantomData,
            },
        );
    }

    pub unsafe fn PrintUserValue_rtf80(this: *const Self, v: rt::f80, out: FormatRawSink, mode: PrintMode) {
        if mode == print_mode::kSourceCode && !isfinite_rtf80(v) {
            PrintNonFinite(
                rt::f80_to_f64(v),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"nanl".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"long double".as_ptr(),
                    __size_: 11,
                    _of: std::marker::PhantomData,
                },
                out,
            );
            return;
        }
        PrintFloatingPointLiteral_rtf80(
            v,
            out,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"L".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
    }
}

/// Destroys `target` and constructs a new object of type `T` in place with
/// `args`. This is useful for re-constructing objects in place when `T` is not
/// assignable (e.g. tuples or variants containing non-assignable types).
pub unsafe fn ReconstructInPlace<T: Copy>(target: *mut T, value: T) { rt::new_at(target, value); }

pub unsafe fn ReconstructInPlace_3e57(target: *mut variant_00fe, args: *mut variant_00fe) {
    destroy_at_4276(target);
    variant_00fe::__Cr_ctor_variant_00fe_ref_5fe48(target, args);
}

/// If `prefix` is present in `name`, consume everything until the rightmost
/// occurrence of `prefix` and return true. Otherwise, return false.
#[inline]
pub unsafe fn ConsumePrefixUntil(
    name: *mut basic_string_view<i8, char_traits_i8>,
    prefix: basic_string_view<i8, char_traits_i8>,
) -> bool {
    let pos = (*name).rfind_string_view(prefix, usize::MAX);
    if usize::MAX == pos {
        return false;
    }
    basic_string_view::<i8, char_traits_i8>::remove_prefix(name, pos.wrapping_add(prefix.size()));
    true
}

#[inline]
pub unsafe fn ConsumeUnnecessaryNamespacePrefix(name: *mut basic_string_view<i8, char_traits_i8>) -> bool {
    let mut begin_1 = __Cr_array_b7f31::<*const i8, 4>::begin_const(ConsumeUnnecessaryNamespacePrefix_prefixes.p());
    let end_1 = __Cr_array_b7f31::<*const i8, 4>::end_const(ConsumeUnnecessaryNamespacePrefix_prefixes.p());
    while !__Cr_op_eq_T_T_1f82b::<*const i8>(begin_1, end_1) {
        let p = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(*begin_1.op_deref());
        if ConsumePrefixUntil(name, p) {
            return true;
        }
        __wrap_iter::<*const *const i8>::__Cr_op_inc_9f5ff(&raw mut begin_1);
    }
    false
}

pub static ConsumeUnnecessaryNamespacePrefix_prefixes: rt::Const<__Cr_array_b7f31<*const i8, 4>> =
    rt::Const::new(__Cr_array_b7f31::<*const i8, 4> {
        __elems_: [
            c"()::".as_ptr(),
            c"{anonymous}::".as_ptr(),
            c"(anonymous namespace)::".as_ptr(),
            c"<unnamed>::".as_ptr(),
        ],
    });

/// Use a dedicated namespace so that GCC 12+'s __PRETTY_FUNCTION__ does not
/// omit the `fuzztest::internal::` prefix for types defined in
/// `fuzztest::internal`.
#[inline]
pub unsafe fn GetTypeName_Domain_Value() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<Json::Value>]".as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_Domain_vector_u8() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<std::vector<unsigned char>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_Domain_vector_u16() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<std::vector<unsigned short>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_Domain_vector_FuzzBinopOp() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<std::vector<v8::internal::wasm::FuzzBinopOp>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_Domain_Flags() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<v8::base::Flags<v8::internal::regexp::Flag>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_Domain_Float32() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<v8::internal::Float32>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_Domain_Simd128() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<v8::internal::Simd128>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_Domain_FuzzBinopOp() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<v8::internal::wasm::FuzzBinopOp>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_Domain_FuzzExtMulPairwiseTree() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<v8::internal::wasm::FuzzExtMulPairwiseTree>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_Domain_Module() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<v8::internal::wasm::test::Module>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_IndirectDomain_Value() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::DomainBuilder::IndirectDomain<Json::Value>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_OwningDomain_Value() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::DomainBuilder::OwningDomain<Json::Value>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_b217() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::array<int, 4>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_9a74() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_f9cb() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 2>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_2a2e() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 3>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_7c70() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 4>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_dee8() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::pair<std::string, Json::Value>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<std::string>, fuzztest::Domain<Json::Value>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_f8e1() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<int, int, std::vector<unsigned char>, bool>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::ArbitraryImpl<unsigned char>>, fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_3828() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<int, int, std::vector<unsigned char>>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::ArbitraryImpl<unsigned char>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_947d() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<int>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<int>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_a8c4() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::array<v8::internal::Simd128, 4>, v8::internal::wasm::FuzzExtMulPairwiseTree, int, bool>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 4>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>, fuzztest::Domain<v8::internal::wasm::FuzzExtMulPairwiseTree>, fuzztest::internal::InRangeImpl<int>, fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_d6c6() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::set<int>, std::set<int>>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::AssociativeContainerOfImpl<std::set<int>, fuzztest::internal::InRangeImpl<int>>, fuzztest::internal::AssociativeContainerOfImpl<std::set<int>, fuzztest::internal::InRangeImpl<int>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_a144() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::string, std::string>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::SequenceContainerOfImpl<std::string, fuzztest::internal::InRangeImpl<char>>, fuzztest::internal::SequenceContainerOfImpl<std::string, fuzztest::internal::InRangeImpl<char>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_b710() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::string, v8::base::Flags<v8::internal::regexp::Flag>, std::vector<unsigned char>>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::grammar::InGrammarImpl<fuzztest::internal::grammar::pattern::PatternNode>, fuzztest::Domain<v8::base::Flags<v8::internal::regexp::Flag>>, fuzztest::Domain<std::vector<unsigned char>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_6f6c() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::string, v8::base::Flags<v8::internal::regexp::Flag>, std::vector<unsigned short>>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::grammar::InGrammarImpl<fuzztest::internal::grammar::pattern::PatternNode>, fuzztest::Domain<v8::base::Flags<v8::internal::regexp::Flag>>, fuzztest::Domain<std::vector<unsigned short>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_3b7b() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::string>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<std::string>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_8f71() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::string>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::MapImpl<std::string (*)(const Json::Value &), fuzztest::Domain<Json::Value>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_599d() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::vector<int>, int>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::SequenceContainerOfImpl<std::vector<int>, fuzztest::internal::InRangeImpl<int>>, fuzztest::internal::InRangeImpl<int>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_f9e3() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::vector<v8::internal::wasm::test::Module>>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::Module>, fuzztest::Domain<v8::internal::wasm::test::Module>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ddab() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::(anonymous namespace)::ModuleGraphSpec>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ModuleGraphSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::SourceModuleSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::SourceModuleSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::EdgeSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::EdgeSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ArbitraryImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>>>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DefaultExportKind>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ThenExportSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::ThenSettleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::StmtSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::StmtSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::SyntheticModuleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::SyntheticModuleKind>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::DriverActionSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::DriverActionSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DriverActionKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_40f7() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::internal::wasm::WasmOpcode, std::array<v8::internal::Simd128, 3>, int, bool>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 3>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>, fuzztest::internal::InRangeImpl<int>, fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_9b97() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::Float32, v8::internal::Float32>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::Domain<v8::internal::Float32>, fuzztest::Domain<v8::internal::Float32>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_3711() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::Float32>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::Domain<v8::internal::Float32>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_a618() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::Simd128, std::vector<v8::internal::wasm::FuzzBinopOp>>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::internal::FilterImpl<std::vector<v8::internal::wasm::FuzzBinopOp>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_bc18() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, std::array<v8::internal::Simd128, 4>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, int, bool>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 4>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>, fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>, fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>, fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>, fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>, fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>, fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>, fuzztest::internal::InRangeImpl<int>, fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_6606() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, std::array<v8::internal::Simd128, 2>, int, unsigned char, int, bool>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 2>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<int>, fuzztest::internal::ArbitraryImpl<int>>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<int>, fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_b1a4() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::DriverActionSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DriverActionKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_554c() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::EdgeSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ArbitraryImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_0b2a() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ModuleGraphSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::SourceModuleSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::SourceModuleSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::EdgeSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::EdgeSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ArbitraryImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>>>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DefaultExportKind>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ThenExportSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::ThenSettleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::StmtSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::StmtSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::SyntheticModuleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::SyntheticModuleKind>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::DriverActionSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::DriverActionSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DriverActionKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_e534() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::SourceModuleSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::EdgeSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::EdgeSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ArbitraryImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>>>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DefaultExportKind>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ThenExportSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::ThenSettleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::StmtSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::StmtSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_2f93() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::StmtSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_22df() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ThenExportSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::ThenSettleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_5c0a() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_9b9d() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_e2c7() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_4889() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::Module, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::RecursionGroup>, fuzztest::internal::OneOfImpl<fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_6411() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_74f9() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_fc50() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ArbitraryImpl_bool() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<bool>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ArbitraryImpl_i8() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<char>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ArbitraryImpl_f64() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<double>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ArbitraryImpl_i32() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<int>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ArbitraryImpl_u8() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<unsigned char>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ArbitraryImpl_u32() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<unsigned int>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ArbitraryImpl_u16() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<unsigned short>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_c9f3() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AssociativeContainerOfImpl<std::map<std::string, Json::Value>, fuzztest::internal::AggregateOfImpl<std::pair<std::string, Json::Value>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<std::string>, fuzztest::Domain<Json::Value>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_4ee3() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AssociativeContainerOfImpl<std::set<int>, fuzztest::internal::InRangeImpl<int>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_BitFlagCombinationOfImpl_Flag() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::BitFlagCombinationOfImpl<v8::internal::regexp::Flag>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_Value() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<Json::Value>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_bool() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<bool>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_i8() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<char>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_i32() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<int>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_vector_u8() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<std::vector<unsigned char>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_vector_u16() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<std::vector<unsigned short>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_u32() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<unsigned int>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_DefaultExportKind() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DefaultExportKind>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_DriverActionKind() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DriverActionKind>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_EdgeKind() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_OpKind() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_bf56() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::SyntheticModuleKind>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_ThenSettleKind() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::ThenSettleKind>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_WrapperKind() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_SharedFlag() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_a996() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::internal::wasm::FuzzExtMulPairwiseTree>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_GenericKind() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_Nullability() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_ValueType() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ElementOfImpl_WasmOpcode() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_FilterImpl_vector_FuzzBinopOp() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::FilterImpl<std::vector<v8::internal::wasm::FuzzBinopOp>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_FilterImpl_Flags() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::FilterImpl<v8::base::Flags<v8::internal::regexp::Flag>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_InRangeImpl_i8() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::InRangeImpl<char>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_InRangeImpl_i32() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::InRangeImpl<int>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_InRangeImpl_u8() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::InRangeImpl<unsigned char>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_InRangeImpl_u32() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::InRangeImpl<unsigned int>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_InRegexpImpl() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::InRegexpImpl]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_d407() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/json/json-unittest.cc:63:24), fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_MapImpl_Lambda_ArbitraryImpl_f64() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/json/json-unittest.cc:63:24), fuzztest::internal::ArbitraryImpl<double>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_baf9() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/json/json-unittest.cc:63:24), fuzztest::internal::ArbitraryImpl<std::string>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_6abe() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:54:7), fuzztest::internal::OneOfImpl<fuzztest::internal::BitFlagCombinationOfImpl<v8::internal::regexp::Flag>, fuzztest::internal::BitFlagCombinationOfImpl<v8::internal::regexp::Flag>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn type_support_internal_GetTypeName_111_57439() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::InRangeImpl<char>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn type_support_internal_GetTypeName_111_79c3f() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_MapImpl_Lambda_InRangeImpl_i32() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc:1305:11), fuzztest::internal::InRangeImpl<int>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_9d98() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc:958:7), fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_6b0e() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_5e56() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::InRangeImpl<int>, fuzztest::internal::InRangeImpl<int>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc:1305:11), fuzztest::internal::InRangeImpl<int>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_f5dc() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_e239() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_c29a() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_1f41() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<Json::Value (*)(const std::map<std::string, Json::Value> &), fuzztest::internal::AssociativeContainerOfImpl<std::map<std::string, Json::Value>, fuzztest::internal::AggregateOfImpl<std::pair<std::string, Json::Value>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<std::string>, fuzztest::Domain<Json::Value>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_978e() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<Json::Value (*)(const std::vector<Json::Value> &), fuzztest::internal::SequenceContainerOfImpl<std::vector<Json::Value>, fuzztest::Domain<Json::Value>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_MapImpl_fn_Domain_Value() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<std::string (*)(const Json::Value &), fuzztest::Domain<Json::Value>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_8517() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::Domain<Json::Value>, fuzztest::Domain<Json::Value>, fuzztest::Domain<Json::Value>, fuzztest::Domain<Json::Value>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_1b0d() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::Domain<Json::Value>, fuzztest::internal::MapImpl<Json::Value (*)(const std::vector<Json::Value> &), fuzztest::internal::SequenceContainerOfImpl<std::vector<Json::Value>, fuzztest::Domain<Json::Value>>>, fuzztest::internal::MapImpl<Json::Value (*)(const std::map<std::string, Json::Value> &), fuzztest::internal::AssociativeContainerOfImpl<std::map<std::string, Json::Value>, fuzztest::internal::AggregateOfImpl<std::pair<std::string, Json::Value>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<std::string>, fuzztest::Domain<Json::Value>>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_22b2() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_aca0() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::BitFlagCombinationOfImpl<v8::internal::regexp::Flag>, fuzztest::internal::BitFlagCombinationOfImpl<v8::internal::regexp::Flag>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_f495() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<int>, fuzztest::internal::ArbitraryImpl<int>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_9aad() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<std::vector<unsigned char>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::InRangeImpl<char>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::ArbitraryImpl<unsigned char>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_13e2() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<std::vector<unsigned short>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned short>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned short>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::InRangeImpl<char>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned short>, fuzztest::internal::ArbitraryImpl<unsigned short>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_840c() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_bd72() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<v8::internal::wasm::FuzzExtMulPairwiseTree>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::FuzzExtMulPairwiseTree>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc:958:7), fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ArbitraryImpl<bool>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_572e() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_c117() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_00ee() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ReversibleMapImpl<(lambda at ../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc:277:7), (lambda at ../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc:279:7), fuzztest::internal::ArbitraryImpl<unsigned int>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_4c19() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ReversibleMapImpl<(lambda at ../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc:651:7), (lambda at ../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc:653:7), fuzztest::internal::AggregateOfImpl<std::array<int, 4>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ce2d() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::string, fuzztest::internal::ArbitraryImpl<char>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_cf9c() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::string, fuzztest::internal::InRangeImpl<char>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_dc59() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<Json::Value>, fuzztest::Domain<Json::Value>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_0a8a() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<int>, fuzztest::internal::InRangeImpl<int>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_a4a2() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::ArbitraryImpl<unsigned char>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_13ad() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::InRangeImpl<char>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_e473() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_414c() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned short>, fuzztest::internal::ArbitraryImpl<unsigned short>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_673f() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned short>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::InRangeImpl<char>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_e681() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned short>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_74c9() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::DriverActionSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::DriverActionSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DriverActionKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ed42() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::EdgeSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::EdgeSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ArbitraryImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_8081() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::SourceModuleSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::SourceModuleSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::EdgeSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::EdgeSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ArbitraryImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>>>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DefaultExportKind>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ThenExportSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::ThenSettleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::StmtSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::StmtSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_4d7a() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::StmtSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::StmtSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_2b1b() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::SyntheticModuleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::SyntheticModuleKind>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ad32() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::FuzzBinopOp>, fuzztest::Domain<v8::internal::wasm::FuzzBinopOp>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_b0e5() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_d476() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::Module>, fuzztest::Domain<v8::internal::wasm::test::Module>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_3766() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::RecursionGroup>, fuzztest::internal::OneOfImpl<fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_50cb() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_9311() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_UntypedDomainConcept() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::UntypedDomainConcept]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_0ff6() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_7d29() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_590a() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_InGrammarImpl_PatternNode() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::grammar::InGrammarImpl<fuzztest::internal::grammar::pattern::PatternNode>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_array_i32_4() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::array<int, 4>]".as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_array_u8_16() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::array<unsigned char, 16>]".as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_array_Simd128_2() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::array<v8::internal::Simd128, 2>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_array_Simd128_3() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::array<v8::internal::Simd128, 3>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_array_Simd128_4() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::array<v8::internal::Simd128, 4>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_pair_string_Value() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::pair<std::string, Json::Value>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_tuple_i32_i32_vector_u8_bool() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<int, int, std::vector<unsigned char>, bool>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_tuple_i32_i32_vector_u8() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<int, int, std::vector<unsigned char>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_tuple_i32() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<int>]".as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_d28a() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::array<v8::internal::Simd128, 4>, v8::internal::wasm::FuzzExtMulPairwiseTree, int, bool>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_tuple_set_i32_set_i32() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::set<int>, std::set<int>>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_tuple_string_string() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::string, std::string>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_tuple_string_Flags_vector_u8() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::string, v8::base::Flags<v8::internal::regexp::Flag>, std::vector<unsigned char>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_tuple_string_Flags_vector_u16() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::string, v8::base::Flags<v8::internal::regexp::Flag>, std::vector<unsigned short>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_tuple_string() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::string>]".as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_tuple_vector_i32_i32() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::vector<int>, int>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_tuple_vector_Module() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::vector<v8::internal::wasm::test::Module>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_tuple_ModuleGraphSpec() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::(anonymous namespace)::ModuleGraphSpec>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_3749() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::internal::wasm::WasmOpcode, std::array<v8::internal::Simd128, 3>, int, bool>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_tuple_WasmOpcode_Float32_Float32() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::Float32, v8::internal::Float32>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_tuple_WasmOpcode_Float32() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::Float32>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_9335() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::Simd128, std::vector<v8::internal::wasm::FuzzBinopOp>>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_a732() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, std::array<v8::internal::Simd128, 4>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, int, bool>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_2deb() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, std::array<v8::internal::Simd128, 2>, int, unsigned char, int, bool>]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_DefaultExportKind() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::DefaultExportKind]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_DriverActionKind() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::DriverActionKind]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_DriverActionSpec() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::DriverActionSpec]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_EdgeKind() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::EdgeKind]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_EdgeSpec() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::EdgeSpec]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ModuleGraphSpec() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::ModuleGraphSpec]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_OpKind() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::OpKind]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_SourceModuleSpec() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::SourceModuleSpec]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_StmtSpec() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::StmtSpec]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_SyntheticModuleKind() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::SyntheticModuleKind]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ThenExportSpec() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::ThenExportSpec]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ThenSettleKind() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::ThenSettleKind]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_WrapperKind() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::WrapperKind]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_Flag() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::regexp::Flag]".as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_FuzzBinopOp() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::FuzzBinopOp]".as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_FuzzExtMulPairwiseOp() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::FuzzExtMulPairwiseOp]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_FuzzExtMulPairwiseTree() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::FuzzExtMulPairwiseTree]".as_ptr());
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_GenericKind() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::GenericKind]".as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_Nullability() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::Nullability]".as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ValueType() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::ValueType]".as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_WasmOpcode() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::WasmOpcode]".as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ArrayType() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::ArrayType]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_FieldType() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::FieldType]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_FunctionType() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::FunctionType]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_Module() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::Module]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_NumType() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::NumType]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_RecursionGroup() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::RecursionGroup]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_RefType() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::RefType]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_StructType() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::StructType]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_SubType() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::SubType]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn GetTypeName_ValType() -> basic_string_view<i8, char_traits_i8> {
    let mut name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::ValType]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, char_traits_i8> {
        __data_: c"GetTypeName() [T = ".as_ptr(),
        __size_: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, char_traits_i8> { __data_: c"]".as_ptr(), __size_: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    ConsumePrefixUntil(&raw mut name, prefix);
    ConsumeSuffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    ConsumeUnnecessaryNamespacePrefix(&raw mut name);
    name
}

pub unsafe fn GetTypeNameIfUserDefined_array_i32_4() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_array_i32_4();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_array_u8_16() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_array_u8_16();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_array_Simd128_2() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_array_Simd128_2();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_array_Simd128_3() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_array_Simd128_3();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_array_Simd128_4() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_array_Simd128_4();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_pair_string_Value() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_pair_string_Value();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_tuple_i32_i32_vector_u8_bool() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_tuple_i32_i32_vector_u8_bool();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_tuple_i32_i32_vector_u8() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_tuple_i32_i32_vector_u8();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_tuple_i32() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_tuple_i32();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_3dd4() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_d28a();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_tuple_set_i32_set_i32() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_tuple_set_i32_set_i32();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_tuple_string_string() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_tuple_string_string();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_tuple_string_Flags_vector_u8() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_tuple_string_Flags_vector_u8();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_tuple_string_Flags_vector_u16() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_tuple_string_Flags_vector_u16();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_tuple_string() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_tuple_string();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_tuple_vector_i32_i32() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_tuple_vector_i32_i32();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_tuple_vector_Module() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_tuple_vector_Module();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_tuple_ModuleGraphSpec() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_tuple_ModuleGraphSpec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_9142() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_3749();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_tuple_WasmOpcode_Float32_Float32() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_tuple_WasmOpcode_Float32_Float32();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_tuple_WasmOpcode_Float32() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_tuple_WasmOpcode_Float32();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_b5d2() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_9335();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_6e8f() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_a732();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_0c81() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_2deb();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_DriverActionSpec() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_DriverActionSpec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_EdgeSpec() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_EdgeSpec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_ModuleGraphSpec() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_ModuleGraphSpec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_SourceModuleSpec() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_SourceModuleSpec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_StmtSpec() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_StmtSpec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_ThenExportSpec() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_ThenExportSpec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_FuzzBinopOp() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_FuzzBinopOp();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_FuzzExtMulPairwiseOp() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_FuzzExtMulPairwiseOp();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_FuzzExtMulPairwiseTree() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_FuzzExtMulPairwiseTree();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_ValueType() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_ValueType();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_ArrayType() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_ArrayType();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_FieldType() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_FieldType();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_FunctionType() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_FunctionType();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_Module() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_Module();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_NumType() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_NumType();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_RecursionGroup() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_RecursionGroup();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn GetTypeNameIfUserDefined_StructType() -> basic_string_view<i8, char_traits_i8> {
    let type_name = GetTypeName_StructType();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if op_eq_i8_char_traits_i8_1(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"<TYPE>".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || StartsWith(
        type_name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"std::".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        return basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        };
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
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
                    &GetTypeName_DefaultExportKind(),
                );
            }
            print_mode::kSourceCode => {
                Format_string_view(
                    out,
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"static_cast<%s>(".as_ptr()),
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
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
                    &GetTypeName_DriverActionKind(),
                );
            }
            print_mode::kSourceCode => {
                Format_string_view(
                    out,
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"static_cast<%s>(".as_ptr()),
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
                Format_string_view(
                    out,
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
                    &GetTypeName_EdgeKind(),
                );
            }
            print_mode::kSourceCode => {
                Format_string_view(
                    out,
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"static_cast<%s>(".as_ptr()),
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
                Format_string_view(
                    out,
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
                    &GetTypeName_OpKind(),
                );
            }
            print_mode::kSourceCode => {
                Format_string_view(
                    out,
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"static_cast<%s>(".as_ptr()),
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
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
                    &GetTypeName_SyntheticModuleKind(),
                );
            }
            print_mode::kSourceCode => {
                Format_string_view(
                    out,
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"static_cast<%s>(".as_ptr()),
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
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
                    &GetTypeName_ThenSettleKind(),
                );
            }
            print_mode::kSourceCode => {
                Format_string_view(
                    out,
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"static_cast<%s>(".as_ptr()),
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
                Format_string_view(
                    out,
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
                    &GetTypeName_WrapperKind(),
                );
            }
            print_mode::kSourceCode => {
                Format_string_view(
                    out,
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"static_cast<%s>(".as_ptr()),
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
                Format_string_view(
                    out,
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
                    &GetTypeName_Flag(),
                );
            }
            print_mode::kSourceCode => {
                Format_string_view(
                    out,
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"static_cast<%s>(".as_ptr()),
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
                Format_string_view(
                    out,
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
                    &GetTypeName_GenericKind(),
                );
            }
            print_mode::kSourceCode => {
                Format_string_view(
                    out,
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"static_cast<%s>(".as_ptr()),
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
                Format_string_view(
                    out,
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
                    &GetTypeName_Nullability(),
                );
            }
            print_mode::kSourceCode => {
                Format_string_view(
                    out,
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"static_cast<%s>(".as_ptr()),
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
                Format_string_view(
                    out,
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
                    &GetTypeName_WasmOpcode(),
                );
            }
            print_mode::kSourceCode => {
                Format_string_view(
                    out,
                    &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"static_cast<%s>(".as_ptr()),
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
                for c in rt::values(string::__Cr_begin_const_a7072(v).__i_, string::__Cr_end_const_83253(v).__i_) {
                    if isprint(c as i32) != 0 {
                        Format_i8(
                            out,
                            &str_format_internal_FormatSpecTemplate_19611::<0x1fffb>::new(c"%c".as_ptr()),
                            &raw const c,
                        );
                    } else {
                        Format_i8(
                            out,
                            &str_format_internal_FormatSpecTemplate_19611::<0x1fffb>::new(c"\\%03o".as_ptr()),
                            &raw const c,
                        );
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
                rt::local!(input, string);
                string::ctor_const_i8_ptr_0(
                    input,
                    string::__Cr_data_const_40dc9(v),
                    string::__Cr_data_const_40dc9(v).add(string::__Cr_size_const_a6eef(v)),
                    rt::zeroed!(allocator<i8>),
                );
                let _input = rt::guard(input);
                rt::local!(escaped, string);
                CEscape(escaped, string::to_string_view(input));
                let _escaped = rt::guard(escaped);
                if StrContains(string::to_string_view(input), 0) {
                    Format_string_usize(
                        out,
                        &str_format_internal_FormatSpecTemplate_9b98b::<524292, 655355>::new(
                            c"std::string(\"%s\", %d)".as_ptr(),
                        ),
                        escaped,
                        &string::__Cr_size_const_a6eef(v),
                    );
                } else {
                    Format_string(
                        out,
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"\"%s\"".as_ptr()),
                        escaped,
                    );
                }
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn PrintUserValue_vector_u8(self, v: *const vector_JsType, out: FormatRawSink, mode: PrintMode) {
        match mode {
            print_mode::kHumanReadable => {
                Format(out, &FormatSpecTemplate::new(c"\"".as_ptr()));
                let mut i: i32 = 0;
                let mut begin_1 = vector_JsType::begin_const(v);
                let end_1 = vector_JsType::end_const(v);
                while !__Cr_op_eq_T_T_1f82b::<u8>(begin_1, end_1) {
                    let c = *begin_1.op_deref() as i8;
                    if isprint(c as i32) != 0 {
                        Format_i8(
                            out,
                            &str_format_internal_FormatSpecTemplate_19611::<0x1fffb>::new(c"%c".as_ptr()),
                            &raw const c,
                        );
                    } else {
                        Format_i8(
                            out,
                            &str_format_internal_FormatSpecTemplate_19611::<0x1fffb>::new(c"\\%03o".as_ptr()),
                            &raw const c,
                        );
                    }
                    i = i.wrapping_add(1);
                    if i >= Self::kMaxStringSize {
                        Format(out, &FormatSpecTemplate::new(c" ...".as_ptr()));
                        break;
                    }
                    __wrap_iter::<*const u8>::__Cr_op_inc_9f5ff(&raw mut begin_1);
                }
                Format(out, &FormatSpecTemplate::new(c"\"".as_ptr()));
            }
            print_mode::kSourceCode => {
                // Make sure to properly C-escape strings when printing source code, and
                // explicitly construct a std::string of the right length if there is an
                // embedded NULL character.
                rt::local!(input, string);
                string::ctor_const_u8_ptr_0(
                    input,
                    vector_JsType::data_const(v),
                    vector_JsType::data_const(v).add(vector_JsType::size(v)),
                    rt::zeroed!(allocator<i8>),
                );
                let _input = rt::guard(input);
                rt::local!(escaped, string);
                CEscape(escaped, string::to_string_view(input));
                let _escaped = rt::guard(escaped);
                Format_string_usize(
                    out,
                    &str_format_internal_FormatSpecTemplate_9b98b::<524292, 655355>::new(
                        c"fuzztest::ToByteArray(std::string(\"%s\", %d))".as_ptr(),
                    ),
                    escaped,
                    &vector_JsType::size(v),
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
            Format_DriverActionSpec(
                out,
                &str_format_internal_FormatSpecTemplate_19611::<524288>::new(c"%v".as_ptr()),
                v,
            );
        } else {
            // Prefer source code printer, fall back on AbslStringify.
            Format_DriverActionSpec(
                out,
                &str_format_internal_FormatSpecTemplate_19611::<524288>::new(c"%v".as_ptr()),
                v,
            );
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
            Format_EdgeSpec(out, &str_format_internal_FormatSpecTemplate_19611::<524288>::new(c"%v".as_ptr()), v);
        } else {
            // Prefer source code printer, fall back on AbslStringify.
            Format_EdgeSpec(out, &str_format_internal_FormatSpecTemplate_19611::<524288>::new(c"%v".as_ptr()), v);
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
            Format_ModuleGraphSpec(
                out,
                &str_format_internal_FormatSpecTemplate_19611::<524288>::new(c"%v".as_ptr()),
                v,
            );
        } else {
            // Prefer source code printer, fall back on AbslStringify.
            Format_ModuleGraphSpec(
                out,
                &str_format_internal_FormatSpecTemplate_19611::<524288>::new(c"%v".as_ptr()),
                v,
            );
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
            Format_SourceModuleSpec(
                out,
                &str_format_internal_FormatSpecTemplate_19611::<524288>::new(c"%v".as_ptr()),
                v,
            );
        } else {
            // Prefer source code printer, fall back on AbslStringify.
            Format_SourceModuleSpec(
                out,
                &str_format_internal_FormatSpecTemplate_19611::<524288>::new(c"%v".as_ptr()),
                v,
            );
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
            Format_StmtSpec(out, &str_format_internal_FormatSpecTemplate_19611::<524288>::new(c"%v".as_ptr()), v);
        } else {
            // Prefer source code printer, fall back on AbslStringify.
            Format_StmtSpec(out, &str_format_internal_FormatSpecTemplate_19611::<524288>::new(c"%v".as_ptr()), v);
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
            Format_ThenExportSpec(out, &str_format_internal_FormatSpecTemplate_19611::<524288>::new(c"%v".as_ptr()), v);
        } else {
            // Prefer source code printer, fall back on AbslStringify.
            Format_ThenExportSpec(out, &str_format_internal_FormatSpecTemplate_19611::<524288>::new(c"%v".as_ptr()), v);
        }
    }

    #[inline]
    pub unsafe fn PrintUserValue_Float32_void(this: *mut Self, v: *const Float32, out: FormatRawSink, mode: PrintMode) {
        if mode == print_mode::kHumanReadable {
            // Prefer AbslStringify, fall back on source code printer.
            Format_Float32(out, &str_format_internal_FormatSpecTemplate_19611::<524288>::new(c"%v".as_ptr()), v);
        } else {
            // Prefer source code printer, fall back on AbslStringify.
            Format_Float32(out, &str_format_internal_FormatSpecTemplate_19611::<524288>::new(c"%v".as_ptr()), v);
        }
    }

    #[inline]
    pub unsafe fn PrintUserValue_Simd128_void(this: *mut Self, v: *const Simd128, out: FormatRawSink, mode: PrintMode) {
        if mode == print_mode::kHumanReadable {
            // Prefer AbslStringify, fall back on source code printer.
            Format_Simd128(out, &str_format_internal_FormatSpecTemplate_19611::<524288>::new(c"%v".as_ptr()), v);
        } else {
            // Prefer source code printer, fall back on AbslStringify.
            Format_Simd128(out, &str_format_internal_FormatSpecTemplate_19611::<524288>::new(c"%v".as_ptr()), v);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_AggregatePrinter_cc517<DomainT, Inner0, Inner1, Inner2, Inner3, T> {
    pub domain: *const DomainT,
    pub inner: *const __Cr_tuple_78ba7<Inner0, Inner1, Inner2, Inner3, T>,
    pub type_name: basic_string_view<i8, char_traits_i8>,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, Inner3)>,
}

pub type AggregatePrinter_166f = internal_AggregatePrinter_cc517<
    AggregateOfImpl_array_i32_4_0_8b08,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    __tuple_impl_0d2a,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_fd57 {
    pub domain: *const AggregateOfImpl_array_u8_16_0_89f1,
    pub inner: *const tuple_InRangeImpl_u8_6429,
    pub type_name: basic_string_view<i8, char_traits_i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_AggregatePrinter_7099f<DomainT, Inner0, Inner1, T> {
    pub domain: *const DomainT,
    pub inner: *const __Cr_tuple_273e7<Inner0, Inner1, T>,
    pub type_name: basic_string_view<i8, char_traits_i8>,
    pub _of: std::marker::PhantomData<(Inner0, Inner1)>,
}

pub type AggregatePrinter_22ca = internal_AggregatePrinter_7099f<
    AggregateOfImpl_array_Simd128_2_fa4c,
    Domain<Simd128>,
    Domain<Simd128>,
    __tuple_impl_eabc,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_AggregatePrinter_3a181<DomainT, Inner0, Inner1, Inner2, T> {
    pub domain: *const DomainT,
    pub inner: *const __Cr_tuple_5e5fd<Inner0, Inner1, Inner2, T>,
    pub type_name: basic_string_view<i8, char_traits_i8>,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2)>,
}

pub type AggregatePrinter_a05a = internal_AggregatePrinter_3a181<
    AggregateOfImpl_array_Simd128_3_fe02,
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
    __tuple_impl_bdd7,
>;

pub type AggregatePrinter_da80 = internal_AggregatePrinter_cc517<
    AggregateOfImpl_array_Simd128_4_f915,
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
    __tuple_impl_72e5,
>;

pub type AggregatePrinter_5e45 =
    internal_AggregatePrinter_7099f<AggregateOfImpl_22b7, ArbitraryImpl_string, Domain<Value>, __tuple_impl_0955>;

pub type AggregatePrinter_14a4 = internal_AggregatePrinter_cc517<
    AggregateOfImpl_a415,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
    ArbitraryImpl_bool,
    __tuple_impl_f7e0,
>;

pub type AggregatePrinter_0f92 = internal_AggregatePrinter_3a181<
    AggregateOfImpl_daa3,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
    __tuple_impl_b895,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_AggregatePrinter_93c9b<DomainT, Inner0> {
    pub domain: *const DomainT,
    pub inner: *const __Cr_tuple_39ed7<Inner0>,
    pub type_name: basic_string_view<i8, char_traits_i8>,
}

pub type AggregatePrinter_d3af =
    internal_AggregatePrinter_93c9b<AggregateOfImpl_tuple_i32_0_InRangeImpl_i32, InRangeImpl<i32>>;

pub type AggregatePrinter_4fe4 = internal_AggregatePrinter_cc517<
    AggregateOfImpl_0eec,
    AggregateOfImpl_array_Simd128_4_f915,
    Domain<FuzzExtMulPairwiseTree>,
    InRangeImpl<i32>,
    ArbitraryImpl_bool,
    __tuple_impl_f250,
>;

pub type AggregatePrinter_4957 = internal_AggregatePrinter_7099f<
    AggregateOfImpl_0700,
    AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
    AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
    __tuple_impl_c86d,
>;

pub type AggregatePrinter_69c2 = internal_AggregatePrinter_7099f<
    AggregateOfImpl_ef16,
    SequenceContainerOfImpl_string_InRangeImpl_i8,
    SequenceContainerOfImpl_string_InRangeImpl_i8,
    __tuple_impl_6ce4,
>;

pub type AggregatePrinter_2f23 = internal_AggregatePrinter_3a181<
    AggregateOfImpl_fd18,
    InGrammarImpl_PatternNode,
    Domain_Flags,
    Domain<vector_JsType>,
    __tuple_impl_7588,
>;

pub type AggregatePrinter_3236 = internal_AggregatePrinter_3a181<
    AggregateOfImpl_6a30,
    InGrammarImpl_PatternNode,
    Domain_Flags,
    Domain<vector_u16>,
    __tuple_impl_cb8e,
>;

pub type AggregatePrinter_70d8 = internal_AggregatePrinter_7099f<
    AggregateOfImpl_85b5,
    SequenceContainerOfImpl_vector_i32_InRangeImpl_i32,
    InRangeImpl<i32>,
    __tuple_impl_ca44,
>;

pub type AggregatePrinter_d1b5 = internal_AggregatePrinter_cc517<
    AggregateOfImpl_a0e1,
    ElementOfImpl_WasmOpcode,
    AggregateOfImpl_array_Simd128_3_fe02,
    InRangeImpl<i32>,
    ArbitraryImpl_bool,
    __tuple_impl_0162,
>;

pub type AggregatePrinter_59c2 = internal_AggregatePrinter_3a181<
    AggregateOfImpl_fdc7,
    ElementOfImpl_WasmOpcode,
    Domain<Float32>,
    Domain<Float32>,
    __tuple_impl_ca9e,
>;

pub type AggregatePrinter_0c9f =
    internal_AggregatePrinter_7099f<AggregateOfImpl_501d, ElementOfImpl_WasmOpcode, Domain<Float32>, __tuple_impl_4a9f>;

pub type AggregatePrinter_9136 = internal_AggregatePrinter_cc517<
    AggregateOfImpl_860a,
    ElementOfImpl_WasmOpcode,
    ElementOfImpl_WasmOpcode,
    Domain<Simd128>,
    FilterImpl<vector_FuzzBinopOp>,
    __Cr___tuple_impl_c7c5_0c7c5,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_4064 {
    pub domain: *const AggregateOfImpl_aa58,
    pub inner: *const tuple_243e,
    pub type_name: basic_string_view<i8, char_traits_i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_9d32 {
    pub domain: *const AggregateOfImpl_0be6,
    pub inner: *const tuple_f4d3,
    pub type_name: basic_string_view<i8, char_traits_i8>,
}

pub type AggregatePrinter_3863 = internal_AggregatePrinter_7099f<
    AggregateOfImpl_DriverActionSpec_3f17,
    ElementOfImpl_DriverActionKind,
    ArbitraryImpl<u8>,
    __tuple_impl_da61,
>;

pub type AggregatePrinter_fe15 = internal_AggregatePrinter_7099f<
    AggregateOfImpl_EdgeSpec_1_4dbe,
    ArbitraryImpl<u8>,
    ElementOfImpl_EdgeKind,
    __tuple_impl_c92a,
>;

pub type AggregatePrinter_9fb8 = internal_AggregatePrinter_3a181<
    AggregateOfImpl_ModuleGraphSpec_b23a,
    SequenceContainerOfImpl_4edc,
    SequenceContainerOfImpl_0fef,
    SequenceContainerOfImpl_cccd,
    __tuple_impl_b181,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_f425 {
    pub domain: *const AggregateOfImpl_SourceModuleSpec_d111,
    pub inner: *const tuple_ead1,
    pub type_name: basic_string_view<i8, char_traits_i8>,
}

pub type AggregatePrinter_4cc5 = internal_AggregatePrinter_cc517<
    AggregateOfImpl_StmtSpec_1_041e,
    ElementOfImpl_WrapperKind,
    ElementOfImpl_OpKind,
    ElementOfImpl_OpKind,
    ArbitraryImpl<u8>,
    __tuple_impl_82a2,
>;

pub type AggregatePrinter_19d5 = internal_AggregatePrinter_3a181<
    AggregateOfImpl_ThenExportSpec_1_e32b,
    ElementOfImpl_ThenSettleKind,
    ElementOfImpl_OpKind,
    ArbitraryImpl<u8>,
    __tuple_impl_6d97,
>;

pub type AggregatePrinter_2943 = internal_AggregatePrinter_7099f<
    AggregateOfImpl_FieldType_1_661c,
    OneOfImpl_a0e3,
    ArbitraryImpl_bool,
    __tuple_impl_db2c,
>;

pub type AggregatePrinter_6002 = internal_AggregatePrinter_7099f<
    AggregateOfImpl_FunctionType_1_8b68,
    SequenceContainerOfImpl_vector_ValType_dc8a,
    SequenceContainerOfImpl_vector_ValType_dc8a,
    __tuple_impl_30aa,
>;

pub type AggregatePrinter_8164 =
    internal_AggregatePrinter_93c9b<AggregateOfImpl_NumType_1_7ad2, ElementOfImpl<ValueType, vector_ValueType>>;

pub type AggregatePrinter_2f53 = internal_AggregatePrinter_7099f<
    AggregateOfImpl_RecursionGroup_1_5817,
    SequenceContainerOfImpl_vector_SubType_db79,
    ElementOfImpl<bool, vector_bool>,
    __tuple_impl_df00,
>;

impl AggregatePrinter_166f {
    #[inline]
    pub unsafe fn PrintCorpusValue_array_i32_4_ref(
        this: *const Self,
        v: *const __Cr_array_b7f31<i32, 4>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::PrintFormattedAggregateValue_array_i32_4_ref(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_16750(&mut AggregatePrinter_166f_PrintCorpusValue_Lambda { _empty: 0, _of: std::marker::PhantomData }));
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue_array_i32_4_ref(
        this: *const Self,
        v: *const __Cr_array_b7f31<i32, 4>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound =
            BindAggregate_const_array_i32_4(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinter_166f_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_4_Lambda_Lambda_54_28277(AggregatePrinter_166f_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinter_fd57 {
    #[inline]
    pub unsafe fn PrintCorpusValue(
        this: *const Self,
        v: *const __Cr_array_b7f31<u8, 16>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::PrintFormattedAggregateValue(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_17f35(&mut AggregatePrinter_fd57_PrintCorpusValue_Lambda { _empty: 0 }));
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const __Cr_array_b7f31<u8, 16>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound =
            BindAggregate_const_array_u8_16(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinter_fd57_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_16_Lambda_Lambda_54_ba4d8(AggregatePrinter_fd57_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinter_22ca {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_CopyableAny_CopyableAny_ref(
        this: *const Self,
        v: *const __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::PrintFormattedAggregateValue_tuple_CopyableAny_CopyableAny_ref(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_33488(&mut AggregatePrinter_22ca_PrintCorpusValue_Lambda { _empty: 0, _of: std::marker::PhantomData }));
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue_tuple_CopyableAny_CopyableAny_ref(
        this: *const Self,
        v: *const __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = BindAggregate_5f15(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinter_22ca_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_2_Lambda_Lambda_54_6b8f4(AggregatePrinter_22ca_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinter_a05a {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_CopyableAny_aefe_ref(
        this: *const Self,
        v: *const tuple_CopyableAny_aefe,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::PrintFormattedAggregateValue_tuple_CopyableAny_aefe_ref(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_f19d3(&mut AggregatePrinter_a05a_PrintCorpusValue_Lambda { _empty: 0, _of: std::marker::PhantomData }));
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue_tuple_CopyableAny_aefe_ref(
        this: *const Self,
        v: *const tuple_CopyableAny_aefe,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = BindAggregate_de46(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinter_a05a_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_3_Lambda_Lambda_54_58e74(AggregatePrinter_a05a_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinter_da80 {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_CopyableAny_7dda_ref(
        this: *const Self,
        v: *const tuple_CopyableAny_7dda,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::PrintFormattedAggregateValue_tuple_CopyableAny_7dda_ref(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_3b730(&mut AggregatePrinter_da80_PrintCorpusValue_Lambda { _empty: 0, _of: std::marker::PhantomData }));
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue_tuple_CopyableAny_7dda_ref(
        this: *const Self,
        v: *const tuple_CopyableAny_7dda,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = BindAggregate_1db7(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinter_da80_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_4_Lambda_Lambda_54_71fb7(AggregatePrinter_da80_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinter_5e45 {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_string_CopyableAny_ref(
        this: *const Self,
        v: *const tuple_string_CopyableAny,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::PrintFormattedAggregateValue_tuple_string_CopyableAny_ref(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_040e3(&mut AggregatePrinter_5e45_PrintCorpusValue_Lambda { _empty: 0, _of: std::marker::PhantomData }));
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue_tuple_string_CopyableAny_ref(
        this: *const Self,
        v: *const tuple_string_CopyableAny,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = BindAggregate_const_tuple_string_CopyableAny(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinter_5e45_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_2_Lambda_Lambda_54_f815c(AggregatePrinter_5e45_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinter_14a4 {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_i32_i32_vector_u8_bool_ref(
        this: *const Self,
        v: *const tuple_i32_i32_vector_u8_bool,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::PrintFormattedAggregateValue_tuple_i32_i32_vector_u8_bool_ref(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_a812a(&mut AggregatePrinter_14a4_PrintCorpusValue_Lambda { _empty: 0, _of: std::marker::PhantomData }));
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue_tuple_i32_i32_vector_u8_bool_ref(
        this: *const Self,
        v: *const tuple_i32_i32_vector_u8_bool,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = BindAggregate_3ff1(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinter_14a4_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_4_Lambda_Lambda_54_05674(AggregatePrinter_14a4_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinter_0f92 {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_i32_i32_vector_u8_ref(
        this: *const Self,
        v: *const tuple_i32_i32_vector_u8,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::PrintFormattedAggregateValue_tuple_i32_i32_vector_u8_ref(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_90642(&mut AggregatePrinter_0f92_PrintCorpusValue_Lambda { _empty: 0, _of: std::marker::PhantomData }));
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue_tuple_i32_i32_vector_u8_ref(
        this: *const Self,
        v: *const tuple_i32_i32_vector_u8,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = BindAggregate_const_tuple_i32_i32_vector_u8(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinter_0f92_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_3_Lambda_Lambda_54_ed90f(AggregatePrinter_0f92_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinter_d3af {
    #[inline]
    pub unsafe fn PrintCorpusValue(
        this: *const Self,
        v: *const __Cr_tuple_39ed7<i32>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::PrintFormattedAggregateValue(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_b69be(&mut AggregatePrinter_d3af_PrintCorpusValue_Lambda { _empty: 0, _of: std::marker::PhantomData }));
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const __Cr_tuple_39ed7<i32>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = internal_BindAggregate_T_integral_constant_i32_1_276_54fbb::<i32>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinter_d3af_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_1_Lambda_Lambda_54_da6aa(AggregatePrinter_d3af_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinter_4fe4 {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_8356_ref(
        this: *const Self,
        v: *const tuple_8356,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::PrintFormattedAggregateValue_tuple_8356_ref(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_cfe5f(&mut AggregatePrinter_4fe4_PrintCorpusValue_Lambda { _empty: 0, _of: std::marker::PhantomData }));
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue_tuple_8356_ref(
        this: *const Self,
        v: *const tuple_8356,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = BindAggregate_b403(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinter_4fe4_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_4_Lambda_Lambda_54_b163f(AggregatePrinter_4fe4_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinter_4957 {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_list_i32_list_i32_ref(
        this: *const Self,
        v: *const tuple_list_i32_list_i32,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::PrintFormattedAggregateValue_tuple_list_i32_list_i32_ref(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_b0509(&mut AggregatePrinter_4957_PrintCorpusValue_Lambda { _empty: 0, _of: std::marker::PhantomData }));
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue_tuple_list_i32_list_i32_ref(
        this: *const Self,
        v: *const tuple_list_i32_list_i32,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = BindAggregate_const_tuple_list_i32_list_i32(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinter_4957_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_2_Lambda_Lambda_54_428e9(AggregatePrinter_4957_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinter_69c2 {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_string_string_ref(
        this: *const Self,
        v: *const tuple_string_string,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::PrintFormattedAggregateValue_tuple_string_string_ref(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_e0b3b(&mut AggregatePrinter_69c2_PrintCorpusValue_Lambda { _empty: 0, _of: std::marker::PhantomData }));
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue_tuple_string_string_ref(
        this: *const Self,
        v: *const tuple_string_string,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = BindAggregate_const_tuple_string_string(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinter_69c2_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_2_Lambda_Lambda_54_70810(AggregatePrinter_69c2_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinter_2f23 {
    #[inline]
    pub unsafe fn internal_PrintCorpusValue_tuple_ASTNode_CopyableAny_CopyableAny_ref_Forma_783e1(
        this: *const Self,
        v: *const tuple_ASTNode_CopyableAny_CopyableAny,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::internal_PrintFormattedAggregateValue_tuple_ASTNode_CopyableAny_CopyableAny_ref_Forma_efaf6(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_0ed15(&mut AggregatePrinter_2f23_PrintCorpusValue_Lambda { _empty: 0, _of: std::marker::PhantomData }));
    }

    #[inline]
    pub unsafe fn internal_PrintFormattedAggregateValue_tuple_ASTNode_CopyableAny_CopyableAny_ref_Forma_efaf6(
        this: *const Self,
        v: *const tuple_ASTNode_CopyableAny_CopyableAny,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = BindAggregate_b4d9(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinter_2f23_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_3_Lambda_Lambda_54_99374(AggregatePrinter_2f23_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinter_3236 {
    #[inline]
    pub unsafe fn internal_PrintCorpusValue_tuple_ASTNode_CopyableAny_CopyableAny_ref_Forma_1f04b(
        this: *const Self,
        v: *const tuple_ASTNode_CopyableAny_CopyableAny,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::internal_PrintFormattedAggregateValue_tuple_ASTNode_CopyableAny_CopyableAny_ref_Forma_260d0(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_2408a(&mut AggregatePrinter_3236_PrintCorpusValue_Lambda { _empty: 0, _of: std::marker::PhantomData }));
    }

    #[inline]
    pub unsafe fn internal_PrintFormattedAggregateValue_tuple_ASTNode_CopyableAny_CopyableAny_ref_Forma_260d0(
        this: *const Self,
        v: *const tuple_ASTNode_CopyableAny_CopyableAny,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = BindAggregate_b4d9(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinter_3236_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_3_Lambda_Lambda_54_21ec6(AggregatePrinter_3236_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl internal_AggregatePrinter_93c9b<AggregateOfImpl_tuple_string_0_cf4a, ArbitraryImpl_string> {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_string_ref(
        this: *const Self,
        v: *const __Cr_tuple_39ed7<string>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::PrintFormattedAggregateValue_tuple_string_ref(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_0d27e(&mut internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1::<AggregateOfImpl_tuple_string_0_cf4a, ArbitraryImpl_string> { _empty: 0, _of: std::marker::PhantomData }));
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue_tuple_string_ref(
        this: *const Self,
        v: *const __Cr_tuple_39ed7<string>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = internal_BindAggregate_T_integral_constant_i32_1_276_54fbb::<string>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinter_41fb_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_1_Lambda_Lambda_54_99b51(AggregatePrinter_41fb_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl internal_AggregatePrinter_93c9b<AggregateOfImpl_tuple_string_0_4be0, MapImpl_fn_Domain_Value> {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_tuple_CopyableAny_ref(
        this: *const Self,
        v: *const __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::PrintFormattedAggregateValue_tuple_tuple_CopyableAny_ref(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_5ef59(&mut internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1::<AggregateOfImpl_tuple_string_0_4be0, MapImpl_fn_Domain_Value> { _empty: 0, _of: std::marker::PhantomData }));
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue_tuple_tuple_CopyableAny_ref(
        this: *const Self,
        v: *const __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = internal_BindAggregate_T_integral_constant_i32_1_276_54fbb::<__Cr_tuple_39ed7<CopyableAny>>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinter_bb20_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_1_Lambda_Lambda_54_2498b(AggregatePrinter_bb20_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinter_70d8 {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_vector_i32_i32_ref(
        this: *const Self,
        v: *const tuple_vector_i32_i32,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::PrintFormattedAggregateValue_tuple_vector_i32_i32_ref(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_e9af7(&mut AggregatePrinter_70d8_PrintCorpusValue_Lambda { _empty: 0, _of: std::marker::PhantomData }));
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue_tuple_vector_i32_i32_ref(
        this: *const Self,
        v: *const tuple_vector_i32_i32,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = BindAggregate_const_tuple_vector_i32_i32(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinter_70d8_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_2_Lambda_Lambda_54_c3959(AggregatePrinter_70d8_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl internal_AggregatePrinter_93c9b<AggregateOfImpl_0512, SequenceContainerOfImpl_vector_Module_Domain_Module> {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_list_CopyableAny_ref(
        this: *const Self,
        v: *const __Cr_tuple_39ed7<list_CopyableAny>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::PrintFormattedAggregateValue_tuple_list_CopyableAny_ref(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_bc599(&mut internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1::<AggregateOfImpl_0512, SequenceContainerOfImpl_vector_Module_Domain_Module> { _empty: 0, _of: std::marker::PhantomData }));
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue_tuple_list_CopyableAny_ref(
        this: *const Self,
        v: *const __Cr_tuple_39ed7<list_CopyableAny>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = internal_BindAggregate_T_integral_constant_i32_1_276_54fbb::<list_CopyableAny>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinter_3a62_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_1_Lambda_Lambda_54_95c57(AggregatePrinter_3a62_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl internal_AggregatePrinter_93c9b<AggregateOfImpl_c116, AggregateOfImpl_ModuleGraphSpec_b23a> {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_59d1_ref(
        this: *const Self,
        v: *const __Cr_tuple_39ed7<tuple_fff1>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::PrintFormattedAggregateValue_tuple_59d1_ref(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_592f2(&mut internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1::<AggregateOfImpl_c116, AggregateOfImpl_ModuleGraphSpec_b23a> { _empty: 0, _of: std::marker::PhantomData }));
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue_tuple_59d1_ref(
        this: *const Self,
        v: *const __Cr_tuple_39ed7<tuple_fff1>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = internal_BindAggregate_T_integral_constant_i32_1_276_54fbb::<tuple_fff1>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinter_bcc3_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_1_Lambda_Lambda_54_42244(AggregatePrinter_bcc3_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinter_d1b5 {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, v: *const tuple_292b, out: FormatRawSink, mode: PrintMode) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::PrintFormattedAggregateValue(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_983c3(&mut AggregatePrinter_d1b5_PrintCorpusValue_Lambda { _empty: 0, _of: std::marker::PhantomData }));
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_292b,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = BindAggregate_462a(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinter_d1b5_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_4_Lambda_Lambda_54_11432(AggregatePrinter_d1b5_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinter_59c2 {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_b38f_ref(
        this: *const Self,
        v: *const tuple_b38f,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::PrintFormattedAggregateValue_tuple_b38f_ref(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_4c34b(&mut AggregatePrinter_59c2_PrintCorpusValue_Lambda { _empty: 0, _of: std::marker::PhantomData }));
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue_tuple_b38f_ref(
        this: *const Self,
        v: *const tuple_b38f,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = BindAggregate_79c4(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinter_59c2_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_3_Lambda_Lambda_54_59c5d(AggregatePrinter_59c2_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinter_0c9f {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, v: *const tuple_1705, out: FormatRawSink, mode: PrintMode) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::PrintFormattedAggregateValue(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_71184(&mut AggregatePrinter_0c9f_PrintCorpusValue_Lambda { _empty: 0, _of: std::marker::PhantomData }));
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_1705,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = BindAggregate_9543(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinter_0c9f_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_2_Lambda_Lambda_54_e250a(AggregatePrinter_0c9f_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinter_9136 {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_c20e_ref(
        this: *const Self,
        v: *const tuple_c20e,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::PrintFormattedAggregateValue_tuple_c20e_ref(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_1db6a(&mut AggregatePrinter_9136_PrintCorpusValue_Lambda { _empty: 0, _of: std::marker::PhantomData }));
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue_tuple_c20e_ref(
        this: *const Self,
        v: *const tuple_c20e,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = BindAggregate_28a3(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinter_9136_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_4_Lambda_Lambda_54_3e25a(AggregatePrinter_9136_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinter_4064 {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, v: *const tuple_8723, out: FormatRawSink, mode: PrintMode) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::PrintFormattedAggregateValue(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_8ff5b(&mut AggregatePrinter_4064_PrintCorpusValue_Lambda { _empty: 0 }));
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_8723,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = BindAggregate_6214(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinter_4064_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_12_Lambda_Lambda_54_0612b(AggregatePrinter_4064_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinter_9d32 {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, v: *const tuple_5abf, out: FormatRawSink, mode: PrintMode) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::PrintFormattedAggregateValue(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_1877d(&mut AggregatePrinter_9d32_PrintCorpusValue_Lambda { _empty: 0 }));
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_5abf,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = BindAggregate_1cae(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinter_9d32_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_9_Lambda_Lambda_54_aecd6(AggregatePrinter_9d32_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinter_3863 {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_ElementOfImplCorpusType_u8_ref(
        this: *const Self,
        v: *const tuple_ElementOfImplCorpusType_u8,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        // Prefer the custom printer if there is one.
        CustomPrinter::PrintUserValue_DriverActionSpec_void(
            &mut CustomPrinter { _empty: 0 },
            &AggregateOfImpl_DriverActionSpec_3f17::GetValue_tuple_ElementOfImplCorpusType_u8_ref((*this).domain, v),
            out,
            mode,
        );
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue_tuple_ElementOfImplCorpusType_u8_ref(
        this: *const Self,
        v: *const tuple_ElementOfImplCorpusType_u8,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = BindAggregate_1716(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinter_3863_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_2_Lambda_Lambda_54_8746f(AggregatePrinter_3863_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinter_fe15 {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_u8_ElementOfImplCorpusType_ref(
        this: *const Self,
        v: *const __Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        // Prefer the custom printer if there is one.
        CustomPrinter::PrintUserValue_EdgeSpec_void(
            &mut CustomPrinter { _empty: 0 },
            &AggregateOfImpl_EdgeSpec_1_4dbe::GetValue_tuple_u8_ElementOfImplCorpusType_ref((*this).domain, v),
            out,
            mode,
        );
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue_tuple_u8_ElementOfImplCorpusType_ref(
        this: *const Self,
        v: *const __Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = BindAggregate_8be5(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinter_fe15_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_2_Lambda_Lambda_54_7dc60(AggregatePrinter_fe15_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinter_9fb8 {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_fff1_ref(
        this: *const Self,
        v: *const tuple_fff1,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        // Prefer the custom printer if there is one.
        {
            rt::temp!(t_1, ModuleGraphSpec);
            CustomPrinter::PrintUserValue_ModuleGraphSpec_void(
                &mut CustomPrinter { _empty: 0 },
                {
                    AggregateOfImpl_ModuleGraphSpec_b23a::GetValue_tuple_fff1_ref(t_1.p(), (*this).domain, v);
                    t_1.live()
                },
                out,
                mode,
            );
        }
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue_tuple_fff1_ref(
        this: *const Self,
        v: *const tuple_fff1,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = BindAggregate_ca09(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinter_9fb8_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_3_Lambda_Lambda_54_f17e2(AggregatePrinter_9fb8_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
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

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_5bd2,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = BindAggregate_3b7f(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinter_f425_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_5_Lambda_Lambda_54_7088a(AggregatePrinter_f425_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinter_4cc5 {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_59c5_ref(
        this: *const Self,
        v: *const tuple_59c5,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        // Prefer the custom printer if there is one.
        CustomPrinter::PrintUserValue_StmtSpec_void(
            &mut CustomPrinter { _empty: 0 },
            &AggregateOfImpl_StmtSpec_1_041e::GetValue_tuple_59c5_ref((*this).domain, v),
            out,
            mode,
        );
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue_tuple_59c5_ref(
        this: *const Self,
        v: *const tuple_59c5,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = BindAggregate_6684(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinter_4cc5_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_4_Lambda_Lambda_54_170cf(AggregatePrinter_4cc5_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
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

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        v: *const tuple_225c,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = BindAggregate_2c45(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinter_19d5_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_3_Lambda_Lambda_54_5335d(AggregatePrinter_19d5_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl internal_AggregatePrinter_93c9b<AggregateOfImpl_ArrayType_1_e6c3, AggregateOfImpl_FieldType_1_661c> {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_07ea_ref(
        this: *const Self,
        v: *const __Cr_tuple_39ed7<tuple_f893>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::PrintFormattedAggregateValue_tuple_07ea_ref(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_db03d(&mut internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1::<AggregateOfImpl_ArrayType_1_e6c3, AggregateOfImpl_FieldType_1_661c> { _empty: 0, _of: std::marker::PhantomData }));
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue_tuple_07ea_ref(
        this: *const Self,
        v: *const __Cr_tuple_39ed7<tuple_f893>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = internal_BindAggregate_T_integral_constant_i32_1_276_54fbb::<tuple_f893>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinter_4080_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_1_Lambda_Lambda_54_e7d40(AggregatePrinter_4080_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinter_2943 {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_f893_ref(
        this: *const Self,
        v: *const tuple_f893,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::PrintFormattedAggregateValue_tuple_f893_ref(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_e3b11(&mut AggregatePrinter_2943_PrintCorpusValue_Lambda { _empty: 0, _of: std::marker::PhantomData }));
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue_tuple_f893_ref(
        this: *const Self,
        v: *const tuple_f893,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = BindAggregate_41e1(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinter_2943_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_2_Lambda_Lambda_54_28438(AggregatePrinter_2943_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinter_6002 {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_4b37_ref(
        this: *const Self,
        v: *const tuple_4b37,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::PrintFormattedAggregateValue_tuple_4b37_ref(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_1b2ca(&mut AggregatePrinter_6002_PrintCorpusValue_Lambda { _empty: 0, _of: std::marker::PhantomData }));
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue_tuple_4b37_ref(
        this: *const Self,
        v: *const tuple_4b37,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = BindAggregate_ca0a(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinter_6002_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_2_Lambda_Lambda_54_d1b40(AggregatePrinter_6002_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl internal_AggregatePrinter_93c9b<AggregateOfImpl_Module_1_7774, SequenceContainerOfImpl_6df2> {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_44cc_ref(
        this: *const Self,
        v: *const __Cr_tuple_39ed7<list_24c3>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::PrintFormattedAggregateValue_tuple_44cc_ref(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_75141(&mut internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1::<AggregateOfImpl_Module_1_7774, SequenceContainerOfImpl_6df2> { _empty: 0, _of: std::marker::PhantomData }));
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue_tuple_44cc_ref(
        this: *const Self,
        v: *const __Cr_tuple_39ed7<list_24c3>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = internal_BindAggregate_T_integral_constant_i32_1_276_54fbb::<list_24c3>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinter_9e05_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_1_Lambda_Lambda_54_53d59(AggregatePrinter_9e05_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinter_8164 {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_ElementOfImplCorpusType_ref(
        this: *const Self,
        v: *const __Cr_tuple_39ed7<usize>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::PrintFormattedAggregateValue_tuple_ElementOfImplCorpusType_ref(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_99327(&mut AggregatePrinter_8164_PrintCorpusValue_Lambda { _empty: 0, _of: std::marker::PhantomData }));
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue_tuple_ElementOfImplCorpusType_ref(
        this: *const Self,
        v: *const __Cr_tuple_39ed7<usize>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = internal_BindAggregate_T_integral_constant_i32_1_276_54fbb::<ElementOfImplCorpusType>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinter_8164_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_1_Lambda_Lambda_54_7184c(AggregatePrinter_8164_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinter_2f53 {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_7018_ref(
        this: *const Self,
        v: *const tuple_7018,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::PrintFormattedAggregateValue_tuple_7018_ref(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_53acd(&mut AggregatePrinter_2f53_PrintCorpusValue_Lambda { _empty: 0, _of: std::marker::PhantomData }));
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue_tuple_7018_ref(
        this: *const Self,
        v: *const tuple_7018,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = BindAggregate_caa6(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinter_2f53_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_2_Lambda_Lambda_54_cd6df(AggregatePrinter_2f53_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl internal_AggregatePrinter_93c9b<AggregateOfImpl_StructType_1_323a, SequenceContainerOfImpl_vector_FieldType_ad7d> {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_a178_ref(
        this: *const Self,
        v: *const __Cr_tuple_39ed7<list_c801>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::PrintFormattedAggregateValue_tuple_a178_ref(this, v, out, mode, basic_string_view::<i8, char_traits_i8> { __data_: c"{".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"}".as_ptr(), __size_: 1, _of: std::marker::PhantomData }, FunctionRef::<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>::absl_new_Lambda_void_Lambda_ref_111_c8590(&mut internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1::<AggregateOfImpl_StructType_1_323a, SequenceContainerOfImpl_vector_FieldType_ad7d> { _empty: 0, _of: std::marker::PhantomData }));
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue_tuple_a178_ref(
        this: *const Self,
        v: *const __Cr_tuple_39ed7<list_c801>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, char_traits_i8>,
        suffix: basic_string_view<i8, char_traits_i8>,
        mut element_formatter: FunctionRef<
            unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>),
        >,
    ) {
        let mut bound = internal_BindAggregate_T_integral_constant_i32_1_276_54fbb::<list_c801>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinter_f465_PrintFormattedAggregateValue_Lambda_339 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        internal_ApplyIndex_1_Lambda_Lambda_54_c71e1(AggregatePrinter_f465_PrintFormattedAggregateValue_Lambda_347 {
            print_one: &raw const print_one,
        });
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1<DomainT, Inner0> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(DomainT, Inner0)>,
}

pub type AggregatePrinter_8164_PrintCorpusValue_Lambda = internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1<
    AggregateOfImpl_NumType_1_7ad2,
    ElementOfImpl<ValueType, vector_ValueType>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_AggregatePrinter_PrintCorpusValue_Lambda_324_4b23f<DomainT, Inner0, Inner1, Inner2, Inner3> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(DomainT, Inner0, Inner1, Inner2, Inner3)>,
}

pub type AggregatePrinter_da80_PrintCorpusValue_Lambda = internal_AggregatePrinter_PrintCorpusValue_Lambda_324_4b23f<
    AggregateOfImpl_array_Simd128_4_f915,
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_AggregatePrinter_PrintCorpusValue_Lambda_324_98d15<DomainT, Inner0, Inner1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(DomainT, Inner0, Inner1)>,
}

pub type AggregatePrinter_4957_PrintCorpusValue_Lambda = internal_AggregatePrinter_PrintCorpusValue_Lambda_324_98d15<
    AggregateOfImpl_0700,
    AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
    AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
>;

pub type AggregatePrinter_22ca_PrintCorpusValue_Lambda = internal_AggregatePrinter_PrintCorpusValue_Lambda_324_98d15<
    AggregateOfImpl_array_Simd128_2_fa4c,
    Domain<Simd128>,
    Domain<Simd128>,
>;

pub type AggregatePrinter_70d8_PrintCorpusValue_Lambda = internal_AggregatePrinter_PrintCorpusValue_Lambda_324_98d15<
    AggregateOfImpl_85b5,
    SequenceContainerOfImpl_vector_i32_InRangeImpl_i32,
    InRangeImpl<i32>,
>;

pub type AggregatePrinter_4fe4_PrintCorpusValue_Lambda = internal_AggregatePrinter_PrintCorpusValue_Lambda_324_4b23f<
    AggregateOfImpl_0eec,
    AggregateOfImpl_array_Simd128_4_f915,
    Domain<FuzzExtMulPairwiseTree>,
    InRangeImpl<i32>,
    ArbitraryImpl_bool,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_AggregatePrinter_PrintCorpusValue_Lambda_324_8de3b<DomainT, Inner0, Inner1, Inner2> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(DomainT, Inner0, Inner1, Inner2)>,
}

pub type AggregatePrinter_a05a_PrintCorpusValue_Lambda = internal_AggregatePrinter_PrintCorpusValue_Lambda_324_8de3b<
    AggregateOfImpl_array_Simd128_3_fe02,
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
>;

pub type AggregatePrinter_9136_PrintCorpusValue_Lambda = internal_AggregatePrinter_PrintCorpusValue_Lambda_324_4b23f<
    AggregateOfImpl_860a,
    ElementOfImpl_WasmOpcode,
    ElementOfImpl_WasmOpcode,
    Domain<Simd128>,
    FilterImpl<vector_FuzzBinopOp>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_9d32_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

pub type AggregatePrinter_0f92_PrintCorpusValue_Lambda = internal_AggregatePrinter_PrintCorpusValue_Lambda_324_8de3b<
    AggregateOfImpl_daa3,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
>;

pub type AggregatePrinter_2f23_PrintCorpusValue_Lambda = internal_AggregatePrinter_PrintCorpusValue_Lambda_324_8de3b<
    AggregateOfImpl_fd18,
    InGrammarImpl_PatternNode,
    Domain_Flags,
    Domain<vector_JsType>,
>;

pub type AggregatePrinter_3236_PrintCorpusValue_Lambda = internal_AggregatePrinter_PrintCorpusValue_Lambda_324_8de3b<
    AggregateOfImpl_6a30,
    InGrammarImpl_PatternNode,
    Domain_Flags,
    Domain<vector_u16>,
>;

pub type AggregatePrinter_5e45_PrintCorpusValue_Lambda = internal_AggregatePrinter_PrintCorpusValue_Lambda_324_98d15<
    AggregateOfImpl_22b7,
    ArbitraryImpl_string,
    Domain<Value>,
>;

pub type AggregatePrinter_59c2_PrintCorpusValue_Lambda = internal_AggregatePrinter_PrintCorpusValue_Lambda_324_8de3b<
    AggregateOfImpl_fdc7,
    ElementOfImpl_WasmOpcode,
    Domain<Float32>,
    Domain<Float32>,
>;

pub type AggregatePrinter_d1b5_PrintCorpusValue_Lambda = internal_AggregatePrinter_PrintCorpusValue_Lambda_324_4b23f<
    AggregateOfImpl_a0e1,
    ElementOfImpl_WasmOpcode,
    AggregateOfImpl_array_Simd128_3_fe02,
    InRangeImpl<i32>,
    ArbitraryImpl_bool,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_4064_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

pub type AggregatePrinter_d3af_PrintCorpusValue_Lambda = internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1<
    AggregateOfImpl_tuple_i32_0_InRangeImpl_i32,
    InRangeImpl<i32>,
>;

pub type AggregatePrinter_14a4_PrintCorpusValue_Lambda = internal_AggregatePrinter_PrintCorpusValue_Lambda_324_4b23f<
    AggregateOfImpl_a415,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
    ArbitraryImpl_bool,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_fd57_PrintCorpusValue_Lambda {
    pub _empty: u8,
}

pub type AggregatePrinter_69c2_PrintCorpusValue_Lambda = internal_AggregatePrinter_PrintCorpusValue_Lambda_324_98d15<
    AggregateOfImpl_ef16,
    SequenceContainerOfImpl_string_InRangeImpl_i8,
    SequenceContainerOfImpl_string_InRangeImpl_i8,
>;

pub type AggregatePrinter_6002_PrintCorpusValue_Lambda = internal_AggregatePrinter_PrintCorpusValue_Lambda_324_98d15<
    AggregateOfImpl_FunctionType_1_8b68,
    SequenceContainerOfImpl_vector_ValType_dc8a,
    SequenceContainerOfImpl_vector_ValType_dc8a,
>;

pub type AggregatePrinter_166f_PrintCorpusValue_Lambda = internal_AggregatePrinter_PrintCorpusValue_Lambda_324_4b23f<
    AggregateOfImpl_array_i32_4_0_8b08,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
>;

pub type AggregatePrinter_2f53_PrintCorpusValue_Lambda = internal_AggregatePrinter_PrintCorpusValue_Lambda_324_98d15<
    AggregateOfImpl_RecursionGroup_1_5817,
    SequenceContainerOfImpl_vector_SubType_db79,
    ElementOfImpl<bool, vector_bool>,
>;

pub type AggregatePrinter_2943_PrintCorpusValue_Lambda = internal_AggregatePrinter_PrintCorpusValue_Lambda_324_98d15<
    AggregateOfImpl_FieldType_1_661c,
    OneOfImpl_a0e3,
    ArbitraryImpl_bool,
>;

pub type AggregatePrinter_0c9f_PrintCorpusValue_Lambda = internal_AggregatePrinter_PrintCorpusValue_Lambda_324_98d15<
    AggregateOfImpl_501d,
    ElementOfImpl_WasmOpcode,
    Domain<Float32>,
>;

impl<T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, U: Copy, V: Copy>
    internal_AggregatePrinter_PrintCorpusValue_Lambda_324_4b23f<
        internal_AggregateOfImpl_59aa1<T, 0, Inner0, Inner1, Inner2, Inner3, U, V>,
        Inner0,
        Inner1,
        Inner2,
        Inner3,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        out: FormatRawSink,
        idx: usize,
        element: basic_string_view<i8, char_traits_i8>,
    ) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const element,
        );
    }
}

impl AggregatePrinter_fd57_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        out: FormatRawSink,
        idx: usize,
        element: basic_string_view<i8, char_traits_i8>,
    ) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const element,
        );
    }
}

impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    internal_AggregatePrinter_PrintCorpusValue_Lambda_324_98d15<
        internal_AggregateOfImpl_090a7<T, N, Inner0, Inner1, U, V, W, X>,
        Inner0,
        Inner1,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        out: FormatRawSink,
        idx: usize,
        element: basic_string_view<i8, char_traits_i8>,
    ) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const element,
        );
    }
}

impl<T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    internal_AggregatePrinter_PrintCorpusValue_Lambda_324_8de3b<
        internal_AggregateOfImpl_3fc51<T, 0, Inner0, Inner1, Inner2, U, V, W, X, Y>,
        Inner0,
        Inner1,
        Inner2,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        out: FormatRawSink,
        idx: usize,
        element: basic_string_view<i8, char_traits_i8>,
    ) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const element,
        );
    }
}

impl<T: Copy, const N: i32, Inner0: Copy, U: Copy>
    internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1<internal_AggregateOfImpl_5d043<T, N, Inner0, U>, Inner0>
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        out: FormatRawSink,
        idx: usize,
        element: basic_string_view<i8, char_traits_i8>,
    ) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const element,
        );
    }
}

impl AggregatePrinter_4064_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        out: FormatRawSink,
        idx: usize,
        element: basic_string_view<i8, char_traits_i8>,
    ) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const element,
        );
    }
}

impl AggregatePrinter_9d32_PrintCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        out: FormatRawSink,
        idx: usize,
        element: basic_string_view<i8, char_traits_i8>,
    ) {
        if idx > 0 {
            Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s".as_ptr()),
            &raw const element,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_c8ee9<
    DomainT,
    Inner0,
    Inner1,
    Inner2,
    Inner3,
    T,
    U,
    V,
    W,
    X,
    Y,
> {
    pub this_: *const internal_AggregatePrinter_cc517<DomainT, Inner0, Inner1, Inner2, Inner3, X>,
    pub bound: *mut __Cr_tuple_78ba7<*const T, *const U, *const V, *const W, Y>,
    pub mode: *mut PrintMode,
    pub element_formatter:
        *mut FunctionRef<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>,
    pub out: *mut FormatRawSink,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, Inner3, T, U, V, W)>,
}

pub type AggregatePrinter_da80_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_c8ee9<
        AggregateOfImpl_array_Simd128_4_f915,
        Domain<Simd128>,
        Domain<Simd128>,
        Domain<Simd128>,
        Domain<Simd128>,
        CopyableAny,
        CopyableAny,
        CopyableAny,
        CopyableAny,
        __tuple_impl_72e5,
        __Cr___tuple_impl_1adcf<*const CopyableAny>,
    >;

pub type AggregatePrinter_166f_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_c8ee9<
        AggregateOfImpl_array_i32_4_0_8b08,
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        i32,
        i32,
        i32,
        i32,
        __tuple_impl_0d2a,
        __Cr___tuple_impl_1bf51<*const i32>,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_2aa91<DomainT, Inner0, Inner1, T, U, V, W>
{
    pub this_: *const internal_AggregatePrinter_7099f<DomainT, Inner0, Inner1, V>,
    pub bound: *mut __Cr_tuple_273e7<*const T, *const U, W>,
    pub mode: *mut PrintMode,
    pub element_formatter:
        *mut FunctionRef<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>,
    pub out: *mut FormatRawSink,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, T, U)>,
}

pub type AggregatePrinter_0c9f_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_2aa91<
        AggregateOfImpl_501d,
        ElementOfImpl_WasmOpcode,
        Domain<Float32>,
        ElementOfImplCorpusType,
        CopyableAny,
        __tuple_impl_4a9f,
        __Cr___tuple_impl_aa877<*const ElementOfImplCorpusType, *const CopyableAny>,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_a6fcf<DomainT, Inner0, T> {
    pub this_: *const internal_AggregatePrinter_93c9b<DomainT, Inner0>,
    pub bound: *mut __Cr_tuple_39ed7<*const T>,
    pub mode: *mut PrintMode,
    pub element_formatter:
        *mut FunctionRef<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>,
    pub out: *mut FormatRawSink,
}

pub type AggregatePrinter_bb20_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_a6fcf<
        AggregateOfImpl_tuple_string_0_4be0,
        MapImpl_fn_Domain_Value,
        __Cr_tuple_39ed7<CopyableAny>,
    >;

pub type AggregatePrinter_fe15_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_2aa91<
        AggregateOfImpl_EdgeSpec_1_4dbe,
        ArbitraryImpl<u8>,
        ElementOfImpl_EdgeKind,
        u8,
        ElementOfImplCorpusType,
        __tuple_impl_c92a,
        __Cr___tuple_impl_27517<*const u8, *const ElementOfImplCorpusType>,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_3801b<
    DomainT,
    Inner0,
    Inner1,
    Inner2,
    T,
    U,
    V,
    W,
    X,
> {
    pub this_: *const internal_AggregatePrinter_3a181<DomainT, Inner0, Inner1, Inner2, W>,
    pub bound: *mut __Cr_tuple_5e5fd<*const T, *const U, *const V, X>,
    pub mode: *mut PrintMode,
    pub element_formatter:
        *mut FunctionRef<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>,
    pub out: *mut FormatRawSink,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, T, U, V)>,
}

pub type AggregatePrinter_2f23_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_3801b<
        AggregateOfImpl_fd18,
        InGrammarImpl_PatternNode,
        Domain_Flags,
        Domain<vector_JsType>,
        ASTNode,
        CopyableAny,
        CopyableAny,
        __tuple_impl_7588,
        __Cr___tuple_impl_0466d<*const ASTNode, *const CopyableAny>,
    >;

pub type AggregatePrinter_2f53_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_2aa91<
        AggregateOfImpl_RecursionGroup_1_5817,
        SequenceContainerOfImpl_vector_SubType_db79,
        ElementOfImpl<bool, vector_bool>,
        list_c7b7,
        ElementOfImplCorpusType,
        __tuple_impl_df00,
        __tuple_impl_7923,
    >;

pub type AggregatePrinter_6002_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_2aa91<
        AggregateOfImpl_FunctionType_1_8b68,
        SequenceContainerOfImpl_vector_ValType_dc8a,
        SequenceContainerOfImpl_vector_ValType_dc8a,
        list_98dd,
        list_98dd,
        __tuple_impl_30aa,
        __tuple_impl_3a27,
    >;

pub type AggregatePrinter_4fe4_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_c8ee9<
        AggregateOfImpl_0eec,
        AggregateOfImpl_array_Simd128_4_f915,
        Domain<FuzzExtMulPairwiseTree>,
        InRangeImpl<i32>,
        ArbitraryImpl_bool,
        tuple_CopyableAny_7dda,
        CopyableAny,
        i32,
        bool,
        __tuple_impl_f250,
        __tuple_impl_4276,
    >;

pub type AggregatePrinter_4957_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_2aa91<
        AggregateOfImpl_0700,
        AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
        AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
        list_i32,
        list_i32,
        __tuple_impl_c86d,
        __Cr___tuple_impl_f4d9d<*const list_i32>,
    >;

pub type AggregatePrinter_d1b5_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_c8ee9<
        AggregateOfImpl_a0e1,
        ElementOfImpl_WasmOpcode,
        AggregateOfImpl_array_Simd128_3_fe02,
        InRangeImpl<i32>,
        ArbitraryImpl_bool,
        ElementOfImplCorpusType,
        tuple_CopyableAny_aefe,
        i32,
        bool,
        __tuple_impl_0162,
        __tuple_impl_505c,
    >;

pub type AggregatePrinter_41fb_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_a6fcf<
        AggregateOfImpl_tuple_string_0_cf4a,
        ArbitraryImpl_string,
        string,
    >;

pub type AggregatePrinter_3a62_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_a6fcf<
        AggregateOfImpl_0512,
        SequenceContainerOfImpl_vector_Module_Domain_Module,
        list_CopyableAny,
    >;

pub type AggregatePrinter_9fb8_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_3801b<
        AggregateOfImpl_ModuleGraphSpec_b23a,
        SequenceContainerOfImpl_4edc,
        SequenceContainerOfImpl_0fef,
        SequenceContainerOfImpl_cccd,
        list_6dd3,
        list_ElementOfImplCorpusType,
        list_tuple_ElementOfImplCorpusType_u8,
        __tuple_impl_b181,
        __tuple_impl_1eca,
    >;

pub type AggregatePrinter_14a4_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_c8ee9<
        AggregateOfImpl_a415,
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
        ArbitraryImpl_bool,
        i32,
        i32,
        vector_JsType,
        bool,
        __tuple_impl_f7e0,
        __tuple_impl_41d2,
    >;

pub type AggregatePrinter_bcc3_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_a6fcf<
        AggregateOfImpl_c116,
        AggregateOfImpl_ModuleGraphSpec_b23a,
        tuple_fff1,
    >;

pub type AggregatePrinter_9e05_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_a6fcf<
        AggregateOfImpl_Module_1_7774,
        SequenceContainerOfImpl_6df2,
        list_24c3,
    >;

pub type AggregatePrinter_70d8_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_2aa91<
        AggregateOfImpl_85b5,
        SequenceContainerOfImpl_vector_i32_InRangeImpl_i32,
        InRangeImpl<i32>,
        vector_i32,
        i32,
        __tuple_impl_ca44,
        __Cr___tuple_impl_509b5<*const vector_i32, *const i32>,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_f425_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_f425,
    pub bound: *mut tuple_ff39,
    pub mode: *mut PrintMode,
    pub element_formatter:
        *mut FunctionRef<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>,
    pub out: *mut FormatRawSink,
}

pub type AggregatePrinter_2943_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_2aa91<
        AggregateOfImpl_FieldType_1_661c,
        OneOfImpl_a0e3,
        ArbitraryImpl_bool,
        variant_1f78,
        bool,
        __tuple_impl_db2c,
        __tuple_impl_21e9,
    >;

pub type AggregatePrinter_4080_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_a6fcf<
        AggregateOfImpl_ArrayType_1_e6c3,
        AggregateOfImpl_FieldType_1_661c,
        tuple_f893,
    >;

pub type AggregatePrinter_f465_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_a6fcf<
        AggregateOfImpl_StructType_1_323a,
        SequenceContainerOfImpl_vector_FieldType_ad7d,
        list_c801,
    >;

pub type AggregatePrinter_9136_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_c8ee9<
        AggregateOfImpl_860a,
        ElementOfImpl_WasmOpcode,
        ElementOfImpl_WasmOpcode,
        Domain<Simd128>,
        FilterImpl<vector_FuzzBinopOp>,
        ElementOfImplCorpusType,
        ElementOfImplCorpusType,
        CopyableAny,
        CopyableAny,
        __Cr___tuple_impl_c7c5_0c7c5,
        __Cr___tuple_impl_30883<*const ElementOfImplCorpusType, *const CopyableAny>,
    >;

pub type AggregatePrinter_22ca_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_2aa91<
        AggregateOfImpl_array_Simd128_2_fa4c,
        Domain<Simd128>,
        Domain<Simd128>,
        CopyableAny,
        CopyableAny,
        __tuple_impl_eabc,
        __Cr___tuple_impl_373bb<*const CopyableAny>,
    >;

pub type AggregatePrinter_69c2_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_2aa91<
        AggregateOfImpl_ef16,
        SequenceContainerOfImpl_string_InRangeImpl_i8,
        SequenceContainerOfImpl_string_InRangeImpl_i8,
        string,
        string,
        __tuple_impl_6ce4,
        __Cr___tuple_impl_de653<*const string>,
    >;

pub type AggregatePrinter_3236_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_3801b<
        AggregateOfImpl_6a30,
        InGrammarImpl_PatternNode,
        Domain_Flags,
        Domain<vector_u16>,
        ASTNode,
        CopyableAny,
        CopyableAny,
        __tuple_impl_cb8e,
        __Cr___tuple_impl_0466d<*const ASTNode, *const CopyableAny>,
    >;

pub type AggregatePrinter_59c2_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_3801b<
        AggregateOfImpl_fdc7,
        ElementOfImpl_WasmOpcode,
        Domain<Float32>,
        Domain<Float32>,
        ElementOfImplCorpusType,
        CopyableAny,
        CopyableAny,
        __tuple_impl_ca9e,
        __Cr___tuple_impl_ef43b<*const ElementOfImplCorpusType, *const CopyableAny>,
    >;

pub type AggregatePrinter_3863_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_2aa91<
        AggregateOfImpl_DriverActionSpec_3f17,
        ElementOfImpl_DriverActionKind,
        ArbitraryImpl<u8>,
        ElementOfImplCorpusType,
        u8,
        __tuple_impl_da61,
        __Cr___tuple_impl_236c9<*const ElementOfImplCorpusType, *const u8>,
    >;

pub type AggregatePrinter_19d5_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_3801b<
        AggregateOfImpl_ThenExportSpec_1_e32b,
        ElementOfImpl_ThenSettleKind,
        ElementOfImpl_OpKind,
        ArbitraryImpl<u8>,
        ElementOfImplCorpusType,
        ElementOfImplCorpusType,
        u8,
        __tuple_impl_6d97,
        __Cr___tuple_impl_9d9cf<*const ElementOfImplCorpusType, *const u8>,
    >;

pub type AggregatePrinter_d3af_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_a6fcf<
        AggregateOfImpl_tuple_i32_0_InRangeImpl_i32,
        InRangeImpl<i32>,
        i32,
    >;

pub type AggregatePrinter_4cc5_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_c8ee9<
        AggregateOfImpl_StmtSpec_1_041e,
        ElementOfImpl_WrapperKind,
        ElementOfImpl_OpKind,
        ElementOfImpl_OpKind,
        ArbitraryImpl<u8>,
        ElementOfImplCorpusType,
        ElementOfImplCorpusType,
        ElementOfImplCorpusType,
        u8,
        __tuple_impl_82a2,
        __Cr___tuple_impl_de887<*const ElementOfImplCorpusType, *const u8>,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_4064_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_4064,
    pub bound: *mut tuple_64ec,
    pub mode: *mut PrintMode,
    pub element_formatter:
        *mut FunctionRef<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_fd57_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_fd57,
    pub bound: *mut tuple_u8_ref_u8_ref_4417,
    pub mode: *mut PrintMode,
    pub element_formatter:
        *mut FunctionRef<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>,
    pub out: *mut FormatRawSink,
}

pub type AggregatePrinter_a05a_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_3801b<
        AggregateOfImpl_array_Simd128_3_fe02,
        Domain<Simd128>,
        Domain<Simd128>,
        Domain<Simd128>,
        CopyableAny,
        CopyableAny,
        CopyableAny,
        __tuple_impl_bdd7,
        __Cr___tuple_impl_71311<*const CopyableAny>,
    >;

pub type AggregatePrinter_0f92_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_3801b<
        AggregateOfImpl_daa3,
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
        i32,
        i32,
        vector_JsType,
        __tuple_impl_b895,
        __Cr___tuple_impl_35c87<*const i32, *const vector_JsType>,
    >;

pub type AggregatePrinter_8164_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_a6fcf<
        AggregateOfImpl_NumType_1_7ad2,
        ElementOfImpl<ValueType, vector_ValueType>,
        ElementOfImplCorpusType,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_9d32_PrintFormattedAggregateValue_Lambda_339 {
    pub this_: *const AggregatePrinter_9d32,
    pub bound: *mut tuple_17fb,
    pub mode: *mut PrintMode,
    pub element_formatter:
        *mut FunctionRef<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)>,
    pub out: *mut FormatRawSink,
}

pub type AggregatePrinter_5e45_PrintFormattedAggregateValue_Lambda_339 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_2aa91<
        AggregateOfImpl_22b7,
        ArbitraryImpl_string,
        Domain<Value>,
        string,
        CopyableAny,
        __tuple_impl_0955,
        __Cr___tuple_impl_15775<*const string, *const CopyableAny>,
    >;

impl AggregatePrinter_166f_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_67ee3(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ArbitraryImpl_i32(
            get_0_552d((*(*this).this_).inner),
            *__Cr_get_tuple_i32_ref_i32_ref_i32_ref_i32_ref_ref_1086_28365::<*const i32>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_55f6b(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ArbitraryImpl_i32(
            get_1_2c28((*(*this).this_).inner),
            *__Cr_get_tuple_i32_ref_i32_ref_i32_ref_i32_ref_ref_1086_f5e13::<*const i32>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<1>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_339_bcadc(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ArbitraryImpl_i32(
            get_2_fe01((*(*this).this_).inner),
            *__Cr_get_tuple_i32_ref_i32_ref_i32_ref_i32_ref_ref_1086_e703f::<*const i32>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<2>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_339_a0235(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ArbitraryImpl_i32(
            get_3_ed03((*(*this).this_).inner),
            *__Cr_get_tuple_i32_ref_i32_ref_i32_ref_i32_ref_ref_1086_29715::<*const i32>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<3>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_fd57_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_InRangeImpl_u8(
            get_0_InRangeImpl_u8_5ee8((*(*this).this_).inner),
            *__Cr_get_T_1086_e8f4d::<*const u8>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_10(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_InRangeImpl_u8(
            get_10_d54d((*(*this).this_).inner),
            *__Cr_get_T_1086_18215::<*const u8>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<10>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_11(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_InRangeImpl_u8(
            get_11_d33e((*(*this).this_).inner),
            *__Cr_get_T_1086_16b43::<*const u8>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<11>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_12(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_InRangeImpl_u8(
            get_12_83e4((*(*this).this_).inner),
            *__Cr_get_T_1086_09dd7::<*const u8>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<12>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_13(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_InRangeImpl_u8(
            get_13_ee83((*(*this).this_).inner),
            *__Cr_get_T_1086_3e63d::<*const u8>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<13>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_14(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_InRangeImpl_u8(
            get_14_206e((*(*this).this_).inner),
            *__Cr_get_T_1086_85a2b::<*const u8>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<14>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_15(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_InRangeImpl_u8(
            get_15_edc9((*(*this).this_).inner),
            *__Cr_get_T_1086_62765::<*const u8>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<15>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_InRangeImpl_u8(
            get_1_InRangeImpl_u8_2f51((*(*this).this_).inner),
            *__Cr_get_T_1086_7ae05::<*const u8>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<1>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_InRangeImpl_u8(
            get_2_InRangeImpl_u8_a0e7((*(*this).this_).inner),
            *__Cr_get_T_1086_e06a1::<*const u8>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<2>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_InRangeImpl_u8(
            get_3_InRangeImpl_u8_5c4f((*(*this).this_).inner),
            *__Cr_get_T_1086_2212f::<*const u8>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<3>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_4(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_InRangeImpl_u8(
            get_4_InRangeImpl_u8_9efe((*(*this).this_).inner),
            *__Cr_get_T_1086_022f3::<*const u8>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<4>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_5(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_InRangeImpl_u8(
            get_5_InRangeImpl_u8_04d3((*(*this).this_).inner),
            *__Cr_get_T_1086_5b9e9::<*const u8>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<5>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_6(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_InRangeImpl_u8(
            get_6_InRangeImpl_u8_41b1((*(*this).this_).inner),
            *__Cr_get_T_1086_4b98f::<*const u8>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<6>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_7(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_InRangeImpl_u8(
            get_7_InRangeImpl_u8_66f1((*(*this).this_).inner),
            *__Cr_get_T_1086_81b4d::<*const u8>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<7>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_8(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_InRangeImpl_u8(
            get_8_InRangeImpl_u8_3f14((*(*this).this_).inner),
            *__Cr_get_T_1086_f83fd::<*const u8>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<8>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_9(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_InRangeImpl_u8(
            get_9_InRangeImpl_u8_d66d((*(*this).this_).inner),
            *__Cr_get_T_1086_fc0fd::<*const u8>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<9>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_22ca_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_8a68a(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_d1903::<Simd128>(
            get_0_Domain_Simd128_Domain_Simd128_1094((*(*this).this_).inner),
            __Cr_get_tuple_CopyableAny_ref_CopyableAny_ref_ref_1086_07fe5::<*const CopyableAny>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_7c40f(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_d1903::<Simd128>(
            get_1_Domain_Simd128_Domain_Simd128_1094((*(*this).this_).inner),
            __Cr_get_tuple_CopyableAny_ref_CopyableAny_ref_ref_1086_cd449::<*const CopyableAny>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<1>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_a05a_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_24c3f(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_d1903::<Simd128>(
            get_0_Domain_Simd128_1487((*(*this).this_).inner),
            __Cr_get_T_1086_b62b9::<*const CopyableAny>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_5a261(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_d1903::<Simd128>(
            get_1_Domain_Simd128_a72e((*(*this).this_).inner),
            __Cr_get_T_1086_24ac1::<*const CopyableAny>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<1>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_339_bda56(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_d1903::<Simd128>(
            get_2_Domain_Simd128_d6ff((*(*this).this_).inner),
            __Cr_get_T_1086_185f7::<*const CopyableAny>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<2>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_da80_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_b4706(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_d1903::<Simd128>(
            get_0_Domain_Simd128_d622((*(*this).this_).inner),
            __Cr_get_T_1086_84869::<*const CopyableAny>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_9b7da(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_d1903::<Simd128>(
            get_1_Domain_Simd128_03b1((*(*this).this_).inner),
            __Cr_get_T_1086_3e839::<*const CopyableAny>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<1>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_339_1a4d9(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_d1903::<Simd128>(
            get_2_Domain_Simd128_1e1c((*(*this).this_).inner),
            __Cr_get_T_1086_590e9::<*const CopyableAny>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<2>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_339_8808e(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_d1903::<Simd128>(
            get_3_Domain_Simd128_d13d((*(*this).this_).inner),
            __Cr_get_T_1086_6a7c5::<*const CopyableAny>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<3>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_5e45_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_f6fc0(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue::<ArbitraryImpl_string, ArbitraryImpl<i8>>(
            get_0_8a2e((*(*this).this_).inner),
            __Cr_get_tuple_string_ref_CopyableAny_ref_ref_1086_10d45::<*const string, *const CopyableAny>(
                (*this).bound,
            ),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_8259a(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_d1903::<Value>(
            get_1_898d((*(*this).this_).inner),
            __Cr_get_tuple_string_ref_CopyableAny_ref_ref_1086_b6ab3::<*const string, *const CopyableAny>(
                (*this).bound,
            ),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<1>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_14a4_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_feccf(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ArbitraryImpl_i32(
            get_0_9988((*(*this).this_).inner),
            *__Cr_get_T_1086_a459b::<*const i32, *const vector_JsType, *const bool>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_f8c86(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ArbitraryImpl_i32(
            get_1_89ca((*(*this).this_).inner),
            *__Cr_get_T_1086_e6171::<*const i32, *const vector_JsType, *const bool>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<1>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_339_1d5f0(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_e095(
            get_2_2a77((*(*this).this_).inner),
            __Cr_get_T_1086_d19f7::<*const i32, *const vector_JsType, *const bool>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<2>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_339_d71ca(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ArbitraryImpl_bool(
            get_3_732f((*(*this).this_).inner),
            *__Cr_get_T_1086_9ce53::<*const i32, *const vector_JsType, *const bool>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<3>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_0f92_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_198a0(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ArbitraryImpl_i32(
            get_0_35c1((*(*this).this_).inner),
            *__Cr_get_tuple_i32_ref_i32_ref_vector_u8_ref_ref_1086_acd3f::<*const i32, *const vector_JsType>(
                (*this).bound,
            ),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_c81df(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ArbitraryImpl_i32(
            get_1_69d9((*(*this).this_).inner),
            *__Cr_get_tuple_i32_ref_i32_ref_vector_u8_ref_ref_1086_4ce17::<*const i32, *const vector_JsType>(
                (*this).bound,
            ),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<1>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_339_bab68(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_e095(
            get_2_f5fe((*(*this).this_).inner),
            __Cr_get_tuple_i32_ref_i32_ref_vector_u8_ref_ref_1086_37f05::<*const i32, *const vector_JsType>(
                (*this).bound,
            ),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<2>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_d3af_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_50bb1(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_InRangeImpl_i32(
            __Cr_get_T_1094_2d401::<InRangeImpl<i32>>((*(*this).this_).inner),
            *__Cr_get_T_1086_dd313::<*const i32>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_4fe4_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_d822a(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_d381(
            get_0_5d6d((*(*this).this_).inner),
            get_0_1f47((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_85035(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_d1903::<FuzzExtMulPairwiseTree>(
            get_1_6af0((*(*this).this_).inner),
            get_1_525c((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<1>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_339_a2ab9(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_InRangeImpl_i32(
            get_2_a94e((*(*this).this_).inner),
            *get_2_41c7((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<2>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_339_eac03(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ArbitraryImpl_bool(
            get_3_2d1d((*(*this).this_).inner),
            *get_3_038d((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<3>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_4957_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_2b725(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_e06d(
            get_0_5284((*(*this).this_).inner),
            __Cr_get_tuple_list_i32_ref_list_i32_ref_ref_1086_49641::<*const list_i32>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_480a4(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_e06d(
            get_1_c1e8((*(*this).this_).inner),
            __Cr_get_tuple_list_i32_ref_list_i32_ref_ref_1086_7693d::<*const list_i32>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<1>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_69c2_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_f0a88(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue::<SequenceContainerOfImpl_string_InRangeImpl_i8, InRangeImpl<i8>>(
            get_0_d3c2((*(*this).this_).inner),
            __Cr_get_tuple_string_ref_string_ref_ref_1086_1c71d::<*const string>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_41466(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue::<SequenceContainerOfImpl_string_InRangeImpl_i8, InRangeImpl<i8>>(
            get_1_1e28((*(*this).this_).inner),
            __Cr_get_tuple_string_ref_string_ref_ref_1086_c83ff::<*const string>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<1>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_2f23_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_4369b(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_InGrammarImpl_PatternNode(
            get_0_7066((*(*this).this_).inner),
            __Cr_get_T_1086_462c7::<*const ASTNode, *const CopyableAny>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_85b8b(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_d1903::<Flags<i32, i32>>(
            get_1_bdd0((*(*this).this_).inner),
            __Cr_get_T_1086_49e67::<*const ASTNode, *const CopyableAny>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<1>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_339_3fde3(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_d1903::<vector_JsType>(
            get_2_0859((*(*this).this_).inner),
            __Cr_get_T_1086_c9005::<*const ASTNode, *const CopyableAny>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<2>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_3236_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_99cdc(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_InGrammarImpl_PatternNode(
            get_0_bea3((*(*this).this_).inner),
            __Cr_get_T_1086_462c7::<*const ASTNode, *const CopyableAny>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_8afcb(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_d1903::<Flags<i32, i32>>(
            get_1_61b6((*(*this).this_).inner),
            __Cr_get_T_1086_49e67::<*const ASTNode, *const CopyableAny>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<1>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_339_3d80c(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_d1903::<vector_u16>(
            get_2_9ead((*(*this).this_).inner),
            __Cr_get_T_1086_c9005::<*const ASTNode, *const CopyableAny>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<2>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_41fb_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_bc855(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue::<ArbitraryImpl_string, ArbitraryImpl<i8>>(
            __Cr_get_T_1094_2d401::<ArbitraryImpl_string>((*(*this).this_).inner),
            __Cr_get_T_1086_dd313::<*const string>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_bb20_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_f04f1(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_MapImpl_fn_Domain_Value(
            __Cr_get_T_1094_2d401::<MapImpl_fn_Domain_Value>((*(*this).this_).inner),
            __Cr_get_T_1086_dd313::<*const __Cr_tuple_39ed7<CopyableAny>>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_70d8_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_9a898(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_d554(
            get_0_6eb7((*(*this).this_).inner),
            __Cr_get_tuple_vector_i32_ref_i32_ref_ref_1086_4c319::<*const vector_i32, *const i32>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_7c86d(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_InRangeImpl_i32(
            get_1_3e2a((*(*this).this_).inner),
            *__Cr_get_tuple_vector_i32_ref_i32_ref_ref_1086_a1371::<*const vector_i32, *const i32>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<1>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_3a62_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_d59db(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_list_CopyableAny_ref::<Module>(
            __Cr_get_T_1094_2d401::<SequenceContainerOfImpl_vector_Module_Domain_Module>((*(*this).this_).inner),
            __Cr_get_T_1086_dd313::<*const list_CopyableAny>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_bcc3_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_95103(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_fafb(
            __Cr_get_T_1094_2d401::<AggregateOfImpl_ModuleGraphSpec_b23a>((*(*this).this_).inner),
            __Cr_get_T_1086_dd313::<*const tuple_fff1>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_d1b5_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_fba74(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ElementOfImpl_WasmOpcode(
            get_0_4cb4((*(*this).this_).inner),
            *get_0_26ed((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_42c2a(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_0881(
            get_1_20a1((*(*this).this_).inner),
            get_1_cd7b((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<1>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_339_27997(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_InRangeImpl_i32(
            get_2_4561((*(*this).this_).inner),
            *get_2_99ba((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<2>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_339_3b9e1(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ArbitraryImpl_bool(
            get_3_ae0a((*(*this).this_).inner),
            *get_3_5757((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<3>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_59c2_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_1fe9a(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ElementOfImpl_WasmOpcode(
            get_0_b09e((*(*this).this_).inner),
            *__Cr_get_T_1086_24f11::<*const ElementOfImplCorpusType, *const CopyableAny>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_d83a1(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_d1903::<Float32>(
            get_1_61c8((*(*this).this_).inner),
            __Cr_get_T_1086_491a7::<*const ElementOfImplCorpusType, *const CopyableAny>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<1>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_339_a389b(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_d1903::<Float32>(
            get_2_d332((*(*this).this_).inner),
            __Cr_get_T_1086_fec45::<*const ElementOfImplCorpusType, *const CopyableAny>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<2>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_0c9f_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_d79cd(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ElementOfImpl_WasmOpcode(
            get_0_61f6((*(*this).this_).inner),
            *__Cr_get_T_1086_3baf9::<*const ElementOfImplCorpusType, *const CopyableAny>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_27227(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_d1903::<Float32>(
            get_1_2199((*(*this).this_).inner),
            __Cr_get_T_1086_72bb9::<*const ElementOfImplCorpusType, *const CopyableAny>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<1>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_9136_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_04296(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ElementOfImpl_WasmOpcode(
            get_0_df2e((*(*this).this_).inner),
            *__Cr_get_T_1086_3285f::<*const ElementOfImplCorpusType, *const CopyableAny>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_63c6f(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ElementOfImpl_WasmOpcode(
            get_1_e1f2((*(*this).this_).inner),
            *__Cr_get_T_1086_084c3::<*const ElementOfImplCorpusType, *const CopyableAny>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<1>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_339_9d435(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_d1903::<Simd128>(
            get_2_0b3f((*(*this).this_).inner),
            __Cr_get_T_1086_c0815::<*const ElementOfImplCorpusType, *const CopyableAny>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<2>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_339_bc2cc(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_4b0bf::<vector_FuzzBinopOp>(
            get_3_c99d((*(*this).this_).inner),
            __Cr_get_T_1086_64bc9::<*const ElementOfImplCorpusType, *const CopyableAny>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<3>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_4064_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ElementOfImpl_WasmOpcode(
            get_0_0af7((*(*this).this_).inner),
            *get_0_c459((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_10(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_InRangeImpl_i32(
            get_10_d6cb((*(*this).this_).inner),
            *get_10_1421((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<10>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_11(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ArbitraryImpl_bool(
            get_11_334e((*(*this).this_).inner),
            *get_11_25e5((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<11>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ElementOfImpl_WasmOpcode(
            get_1_9afa((*(*this).this_).inner),
            *get_1_9340((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<1>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ElementOfImpl_WasmOpcode(
            get_2_1312((*(*this).this_).inner),
            *get_2_37e9((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<2>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_d381(
            get_3_aaa3((*(*this).this_).inner),
            get_3_f6e1((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<3>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_4(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_4ae1(
            get_4_831a((*(*this).this_).inner),
            get_4_6de1((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<4>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_5(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_4ae1(
            get_5_82a9((*(*this).this_).inner),
            get_5_8dce((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<5>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_6(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_4ae1(
            get_6_9ded((*(*this).this_).inner),
            get_6_76f6((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<6>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_7(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_4ae1(
            get_7_7e39((*(*this).this_).inner),
            get_7_8c5e((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<7>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_8(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_4ae1(
            get_8_9065((*(*this).this_).inner),
            get_8_0c45((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<8>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_9(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_4ae1(
            get_9_81a5((*(*this).this_).inner),
            get_9_711f((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<9>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_9d32_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ElementOfImpl_WasmOpcode(
            get_0_9799((*(*this).this_).inner),
            *get_0_ba62((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ElementOfImpl_WasmOpcode(
            get_1_b573((*(*this).this_).inner),
            *get_1_d30e((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<1>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ElementOfImpl_WasmOpcode(
            get_2_e3c6((*(*this).this_).inner),
            *get_2_636b((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<2>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ElementOfImpl_WasmOpcode(
            get_3_3721((*(*this).this_).inner),
            *get_3_13a4((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<3>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_4(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_98cb(
            get_4_4b1b((*(*this).this_).inner),
            get_4_6cfb((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<4>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_5(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_95aa(
            get_5_81ba((*(*this).this_).inner),
            get_5_eddc((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<5>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_6(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_InRangeImpl_u8(
            get_6_fc7d((*(*this).this_).inner),
            *get_6_e810((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<6>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_7(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_InRangeImpl_i32(
            get_7_fa9e((*(*this).this_).inner),
            *get_7_14d4((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<7>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_8(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ArbitraryImpl_bool(
            get_8_a351((*(*this).this_).inner),
            *get_8_760e((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<8>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_3863_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_2edc5(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ElementOfImpl_DriverActionKind(
            get_0_b095((*(*this).this_).inner),
            *__Cr_get_T_1086_8d299::<*const ElementOfImplCorpusType, *const u8>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_a223e(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ArbitraryImpl_u8(
            get_1_0723((*(*this).this_).inner),
            *__Cr_get_T_1086_e128f::<*const ElementOfImplCorpusType, *const u8>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<1>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_fe15_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_642d5(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ArbitraryImpl_u8(
            get_0_50cd((*(*this).this_).inner),
            *__Cr_get_T_1086_2b8bb::<*const u8, *const ElementOfImplCorpusType>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_176b4(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ElementOfImpl_EdgeKind(
            get_1_c00a((*(*this).this_).inner),
            *__Cr_get_T_1086_30b05::<*const u8, *const ElementOfImplCorpusType>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<1>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_9fb8_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_d7ca1(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_b673(
            get_0_ee87((*(*this).this_).inner),
            get_0_4872((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_0e3e6(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_7ff8(
            get_1_b668((*(*this).this_).inner),
            get_1_d745((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<1>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_339_047f6(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_1fe6(
            get_2_a6d9((*(*this).this_).inner),
            get_2_cae7((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<2>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_f425_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_aa23(
            get_0_25bd((*(*this).this_).inner),
            get_0_d864((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ElementOfImpl_DefaultExportKind(
            get_1_19e0((*(*this).this_).inner),
            *get_1_91c4((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<1>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_InRangeImpl_u8(
            get_2_39d7((*(*this).this_).inner),
            *get_2_1403((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<2>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_d939(
            get_3_a970((*(*this).this_).inner),
            get_3_845a((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<3>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_4(this: *const Self, I: integral_constant<usize>) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_f392(
            get_4_285a((*(*this).this_).inner),
            get_4_5a17((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<4>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_4cc5_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_f2cd8(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ElementOfImpl_WrapperKind(
            get_0_f8ac((*(*this).this_).inner),
            *__Cr_get_T_1086_a109f::<*const ElementOfImplCorpusType, *const u8>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_80a85(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ElementOfImpl_OpKind(
            get_1_3fad((*(*this).this_).inner),
            *__Cr_get_T_1086_b7b3b::<*const ElementOfImplCorpusType, *const u8>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<1>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_339_9726d(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ElementOfImpl_OpKind(
            get_2_c3a2((*(*this).this_).inner),
            *__Cr_get_T_1086_18ce7::<*const ElementOfImplCorpusType, *const u8>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<2>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_339_c7216(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ArbitraryImpl_u8(
            get_3_c155((*(*this).this_).inner),
            *__Cr_get_T_1086_cebdb::<*const ElementOfImplCorpusType, *const u8>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<3>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_19d5_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_f21ba(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ElementOfImpl_ThenSettleKind(
            get_0_53f6((*(*this).this_).inner),
            *__Cr_get_T_1086_7899b::<*const ElementOfImplCorpusType, *const u8>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_7d573(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ElementOfImpl_OpKind(
            get_1_6bed((*(*this).this_).inner),
            *__Cr_get_T_1086_5bf33::<*const ElementOfImplCorpusType, *const u8>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<1>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_339_ea01e(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ArbitraryImpl_u8(
            get_2_7695((*(*this).this_).inner),
            *__Cr_get_T_1086_cbc09::<*const ElementOfImplCorpusType, *const u8>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<2>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_4080_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_e59f2(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_2363(
            __Cr_get_T_1094_2d401::<AggregateOfImpl_FieldType_1_661c>((*(*this).this_).inner),
            __Cr_get_T_1086_dd313::<*const tuple_f893>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_2943_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_317b2(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_63d7(
            get_0_b11b((*(*this).this_).inner),
            get_0_4779((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_3830e(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ArbitraryImpl_bool(
            get_1_ee9c((*(*this).this_).inner),
            *get_1_d24e((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<1>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_6002_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_f90a3(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_727d(
            get_0_6e4e((*(*this).this_).inner),
            get_0_32ef((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_ff530(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_727d(
            get_1_449c((*(*this).this_).inner),
            get_1_cfd4((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<1>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_9e05_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_13530(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_80eb(
            __Cr_get_T_1094_2d401::<SequenceContainerOfImpl_6df2>((*(*this).this_).inner),
            __Cr_get_T_1086_dd313::<*const list_24c3>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_8164_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_41b58(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ElementOfImpl_ValueType(
            __Cr_get_T_1094_2d401::<ElementOfImpl<ValueType, vector_ValueType>>((*(*this).this_).inner),
            *__Cr_get_T_1086_dd313::<*const ElementOfImplCorpusType>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_2f53_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_0ddcb(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_1cfb(
            get_0_f986((*(*this).this_).inner),
            get_0_afc7((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_e990d(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_ElementOfImpl_bool(
            get_1_899d((*(*this).this_).inner),
            *get_1_185f((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<1>(),
            string::to_string_view(str_out),
        );
    }
}

impl AggregatePrinter_f465_PrintFormattedAggregateValue_Lambda_339 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_fd61f(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        rt::local!(str_out, string);
        string::ctor(str_out);
        let _str_out = rt::guard(str_out);
        PrintValue_c7f8(
            __Cr_get_T_1094_2d401::<SequenceContainerOfImpl_vector_FieldType_ad7d>((*(*this).this_).inner),
            __Cr_get_T_1086_dd313::<*const list_c801>((*this).bound),
            FormatRawSink::new_string_void(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_FormatRawSink(
            *(*this).out,
            I.to_usize::<0>(),
            string::to_string_view(str_out),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_40cb9<DomainT, Inner0, Inner1, T, U, V, W>
{
    pub print_one: *const internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_2aa91<
        DomainT,
        Inner0,
        Inner1,
        T,
        U,
        V,
        W,
    >,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, T, U)>,
}

pub type AggregatePrinter_2f53_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_40cb9<
        AggregateOfImpl_RecursionGroup_1_5817,
        SequenceContainerOfImpl_vector_SubType_db79,
        ElementOfImpl<bool, vector_bool>,
        list_c7b7,
        ElementOfImplCorpusType,
        __tuple_impl_df00,
        __tuple_impl_7923,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_c7c39<DomainT, Inner0, T> {
    pub print_one: *const internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_a6fcf<DomainT, Inner0, T>,
}

pub type AggregatePrinter_bb20_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_c7c39<
        AggregateOfImpl_tuple_string_0_4be0,
        MapImpl_fn_Domain_Value,
        __Cr_tuple_39ed7<CopyableAny>,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_577a7<
    DomainT,
    Inner0,
    Inner1,
    Inner2,
    Inner3,
    T,
    U,
    V,
    W,
    X,
    Y,
> {
    pub print_one: *const internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_c8ee9<
        DomainT,
        Inner0,
        Inner1,
        Inner2,
        Inner3,
        T,
        U,
        V,
        W,
        X,
        Y,
    >,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, Inner3, T, U, V, W)>,
}

pub type AggregatePrinter_166f_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_577a7<
        AggregateOfImpl_array_i32_4_0_8b08,
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        i32,
        i32,
        i32,
        i32,
        __tuple_impl_0d2a,
        __Cr___tuple_impl_1bf51<*const i32>,
    >;

pub type AggregatePrinter_bcc3_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_c7c39<
        AggregateOfImpl_c116,
        AggregateOfImpl_ModuleGraphSpec_b23a,
        tuple_fff1,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_ee417<
    DomainT,
    Inner0,
    Inner1,
    Inner2,
    T,
    U,
    V,
    W,
    X,
> {
    pub print_one: *const internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_339_3801b<
        DomainT,
        Inner0,
        Inner1,
        Inner2,
        T,
        U,
        V,
        W,
        X,
    >,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, T, U, V)>,
}

pub type AggregatePrinter_59c2_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_ee417<
        AggregateOfImpl_fdc7,
        ElementOfImpl_WasmOpcode,
        Domain<Float32>,
        Domain<Float32>,
        ElementOfImplCorpusType,
        CopyableAny,
        CopyableAny,
        __tuple_impl_ca9e,
        __Cr___tuple_impl_ef43b<*const ElementOfImplCorpusType, *const CopyableAny>,
    >;

pub type AggregatePrinter_41fb_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_c7c39<
        AggregateOfImpl_tuple_string_0_cf4a,
        ArbitraryImpl_string,
        string,
    >;

pub type AggregatePrinter_9fb8_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_ee417<
        AggregateOfImpl_ModuleGraphSpec_b23a,
        SequenceContainerOfImpl_4edc,
        SequenceContainerOfImpl_0fef,
        SequenceContainerOfImpl_cccd,
        list_6dd3,
        list_ElementOfImplCorpusType,
        list_tuple_ElementOfImplCorpusType_u8,
        __tuple_impl_b181,
        __tuple_impl_1eca,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_9d32_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_9d32_PrintFormattedAggregateValue_Lambda_339,
}

pub type AggregatePrinter_9136_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_577a7<
        AggregateOfImpl_860a,
        ElementOfImpl_WasmOpcode,
        ElementOfImpl_WasmOpcode,
        Domain<Simd128>,
        FilterImpl<vector_FuzzBinopOp>,
        ElementOfImplCorpusType,
        ElementOfImplCorpusType,
        CopyableAny,
        CopyableAny,
        __Cr___tuple_impl_c7c5_0c7c5,
        __Cr___tuple_impl_30883<*const ElementOfImplCorpusType, *const CopyableAny>,
    >;

pub type AggregatePrinter_a05a_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_ee417<
        AggregateOfImpl_array_Simd128_3_fe02,
        Domain<Simd128>,
        Domain<Simd128>,
        Domain<Simd128>,
        CopyableAny,
        CopyableAny,
        CopyableAny,
        __tuple_impl_bdd7,
        __Cr___tuple_impl_71311<*const CopyableAny>,
    >;

pub type AggregatePrinter_70d8_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_40cb9<
        AggregateOfImpl_85b5,
        SequenceContainerOfImpl_vector_i32_InRangeImpl_i32,
        InRangeImpl<i32>,
        vector_i32,
        i32,
        __tuple_impl_ca44,
        __Cr___tuple_impl_509b5<*const vector_i32, *const i32>,
    >;

pub type AggregatePrinter_3236_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_ee417<
        AggregateOfImpl_6a30,
        InGrammarImpl_PatternNode,
        Domain_Flags,
        Domain<vector_u16>,
        ASTNode,
        CopyableAny,
        CopyableAny,
        __tuple_impl_cb8e,
        __Cr___tuple_impl_0466d<*const ASTNode, *const CopyableAny>,
    >;

pub type AggregatePrinter_3863_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_40cb9<
        AggregateOfImpl_DriverActionSpec_3f17,
        ElementOfImpl_DriverActionKind,
        ArbitraryImpl<u8>,
        ElementOfImplCorpusType,
        u8,
        __tuple_impl_da61,
        __Cr___tuple_impl_236c9<*const ElementOfImplCorpusType, *const u8>,
    >;

pub type AggregatePrinter_0f92_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_ee417<
        AggregateOfImpl_daa3,
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
        i32,
        i32,
        vector_JsType,
        __tuple_impl_b895,
        __Cr___tuple_impl_35c87<*const i32, *const vector_JsType>,
    >;

pub type AggregatePrinter_f465_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_c7c39<
        AggregateOfImpl_StructType_1_323a,
        SequenceContainerOfImpl_vector_FieldType_ad7d,
        list_c801,
    >;

pub type AggregatePrinter_da80_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_577a7<
        AggregateOfImpl_array_Simd128_4_f915,
        Domain<Simd128>,
        Domain<Simd128>,
        Domain<Simd128>,
        Domain<Simd128>,
        CopyableAny,
        CopyableAny,
        CopyableAny,
        CopyableAny,
        __tuple_impl_72e5,
        __Cr___tuple_impl_1adcf<*const CopyableAny>,
    >;

pub type AggregatePrinter_9e05_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_c7c39<
        AggregateOfImpl_Module_1_7774,
        SequenceContainerOfImpl_6df2,
        list_24c3,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_4064_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_4064_PrintFormattedAggregateValue_Lambda_339,
}

pub type AggregatePrinter_69c2_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_40cb9<
        AggregateOfImpl_ef16,
        SequenceContainerOfImpl_string_InRangeImpl_i8,
        SequenceContainerOfImpl_string_InRangeImpl_i8,
        string,
        string,
        __tuple_impl_6ce4,
        __Cr___tuple_impl_de653<*const string>,
    >;

pub type AggregatePrinter_0c9f_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_40cb9<
        AggregateOfImpl_501d,
        ElementOfImpl_WasmOpcode,
        Domain<Float32>,
        ElementOfImplCorpusType,
        CopyableAny,
        __tuple_impl_4a9f,
        __Cr___tuple_impl_aa877<*const ElementOfImplCorpusType, *const CopyableAny>,
    >;

pub type AggregatePrinter_d3af_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_c7c39<
        AggregateOfImpl_tuple_i32_0_InRangeImpl_i32,
        InRangeImpl<i32>,
        i32,
    >;

pub type AggregatePrinter_6002_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_40cb9<
        AggregateOfImpl_FunctionType_1_8b68,
        SequenceContainerOfImpl_vector_ValType_dc8a,
        SequenceContainerOfImpl_vector_ValType_dc8a,
        list_98dd,
        list_98dd,
        __tuple_impl_30aa,
        __tuple_impl_3a27,
    >;

pub type AggregatePrinter_d1b5_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_577a7<
        AggregateOfImpl_a0e1,
        ElementOfImpl_WasmOpcode,
        AggregateOfImpl_array_Simd128_3_fe02,
        InRangeImpl<i32>,
        ArbitraryImpl_bool,
        ElementOfImplCorpusType,
        tuple_CopyableAny_aefe,
        i32,
        bool,
        __tuple_impl_0162,
        __tuple_impl_505c,
    >;

pub type AggregatePrinter_2f23_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_ee417<
        AggregateOfImpl_fd18,
        InGrammarImpl_PatternNode,
        Domain_Flags,
        Domain<vector_JsType>,
        ASTNode,
        CopyableAny,
        CopyableAny,
        __tuple_impl_7588,
        __Cr___tuple_impl_0466d<*const ASTNode, *const CopyableAny>,
    >;

pub type AggregatePrinter_22ca_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_40cb9<
        AggregateOfImpl_array_Simd128_2_fa4c,
        Domain<Simd128>,
        Domain<Simd128>,
        CopyableAny,
        CopyableAny,
        __tuple_impl_eabc,
        __Cr___tuple_impl_373bb<*const CopyableAny>,
    >;

pub type AggregatePrinter_4957_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_40cb9<
        AggregateOfImpl_0700,
        AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
        AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
        list_i32,
        list_i32,
        __tuple_impl_c86d,
        __Cr___tuple_impl_f4d9d<*const list_i32>,
    >;

pub type AggregatePrinter_5e45_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_40cb9<
        AggregateOfImpl_22b7,
        ArbitraryImpl_string,
        Domain<Value>,
        string,
        CopyableAny,
        __tuple_impl_0955,
        __Cr___tuple_impl_15775<*const string, *const CopyableAny>,
    >;

pub type AggregatePrinter_3a62_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_c7c39<
        AggregateOfImpl_0512,
        SequenceContainerOfImpl_vector_Module_Domain_Module,
        list_CopyableAny,
    >;

pub type AggregatePrinter_8164_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_c7c39<
        AggregateOfImpl_NumType_1_7ad2,
        ElementOfImpl<ValueType, vector_ValueType>,
        ElementOfImplCorpusType,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_f425_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_f425_PrintFormattedAggregateValue_Lambda_339,
}

pub type AggregatePrinter_4cc5_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_577a7<
        AggregateOfImpl_StmtSpec_1_041e,
        ElementOfImpl_WrapperKind,
        ElementOfImpl_OpKind,
        ElementOfImpl_OpKind,
        ArbitraryImpl<u8>,
        ElementOfImplCorpusType,
        ElementOfImplCorpusType,
        ElementOfImplCorpusType,
        u8,
        __tuple_impl_82a2,
        __Cr___tuple_impl_de887<*const ElementOfImplCorpusType, *const u8>,
    >;

pub type AggregatePrinter_19d5_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_ee417<
        AggregateOfImpl_ThenExportSpec_1_e32b,
        ElementOfImpl_ThenSettleKind,
        ElementOfImpl_OpKind,
        ArbitraryImpl<u8>,
        ElementOfImplCorpusType,
        ElementOfImplCorpusType,
        u8,
        __tuple_impl_6d97,
        __Cr___tuple_impl_9d9cf<*const ElementOfImplCorpusType, *const u8>,
    >;

pub type AggregatePrinter_2943_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_40cb9<
        AggregateOfImpl_FieldType_1_661c,
        OneOfImpl_a0e3,
        ArbitraryImpl_bool,
        variant_1f78,
        bool,
        __tuple_impl_db2c,
        __tuple_impl_21e9,
    >;

pub type AggregatePrinter_14a4_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_577a7<
        AggregateOfImpl_a415,
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
        ArbitraryImpl_bool,
        i32,
        i32,
        vector_JsType,
        bool,
        __tuple_impl_f7e0,
        __tuple_impl_41d2,
    >;

pub type AggregatePrinter_4080_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_c7c39<
        AggregateOfImpl_ArrayType_1_e6c3,
        AggregateOfImpl_FieldType_1_661c,
        tuple_f893,
    >;

pub type AggregatePrinter_fe15_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_40cb9<
        AggregateOfImpl_EdgeSpec_1_4dbe,
        ArbitraryImpl<u8>,
        ElementOfImpl_EdgeKind,
        u8,
        ElementOfImplCorpusType,
        __tuple_impl_c92a,
        __Cr___tuple_impl_27517<*const u8, *const ElementOfImplCorpusType>,
    >;

pub type AggregatePrinter_4fe4_PrintFormattedAggregateValue_Lambda_347 =
    internal_AggregatePrinter_PrintFormattedAggregateValue_Lambda_347_577a7<
        AggregateOfImpl_0eec,
        AggregateOfImpl_array_Simd128_4_f915,
        Domain<FuzzExtMulPairwiseTree>,
        InRangeImpl<i32>,
        ArbitraryImpl_bool,
        tuple_CopyableAny_7dda,
        CopyableAny,
        i32,
        bool,
        __tuple_impl_f250,
        __tuple_impl_4276,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_fd57_PrintFormattedAggregateValue_Lambda_347 {
    pub print_one: *const AggregatePrinter_fd57_PrintFormattedAggregateValue_Lambda_339,
}

impl AggregatePrinter_166f_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_6804(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
        Is_4: integral_constant<usize>,
    ) {
        AggregatePrinter_166f_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_67ee3((*this).print_one, Is);
        AggregatePrinter_166f_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_55f6b((*this).print_one, Is_2);
        AggregatePrinter_166f_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_339_bcadc((*this).print_one, Is_3);
        AggregatePrinter_166f_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_3_integral_constant_usize_3_const_339_a0235((*this).print_one, Is_4);
    }
}

impl AggregatePrinter_fd57_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_c490(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
        Is_4: integral_constant<usize>,
        Is_5: integral_constant<usize>,
        Is_6: integral_constant<usize>,
        Is_7: integral_constant<usize>,
        Is_8: integral_constant<usize>,
        Is_9: integral_constant<usize>,
        Is_10: integral_constant<usize>,
        Is_11: integral_constant<usize>,
        Is_12: integral_constant<usize>,
        Is_13: integral_constant<usize>,
        Is_14: integral_constant<usize>,
        Is_15: integral_constant<usize>,
        Is_16: integral_constant<usize>,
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
    pub unsafe fn call_481a(this: *const Self, Is: integral_constant<usize>, Is_2: integral_constant<usize>) {
        AggregatePrinter_22ca_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_8a68a((*this).print_one, Is);
        AggregatePrinter_22ca_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_7c40f((*this).print_one, Is_2);
    }
}

impl AggregatePrinter_a05a_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_ce05(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
    ) {
        AggregatePrinter_a05a_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_24c3f((*this).print_one, Is);
        AggregatePrinter_a05a_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_5a261((*this).print_one, Is_2);
        AggregatePrinter_a05a_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_339_bda56((*this).print_one, Is_3);
    }
}

impl AggregatePrinter_da80_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_535e(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
        Is_4: integral_constant<usize>,
    ) {
        AggregatePrinter_da80_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_b4706((*this).print_one, Is);
        AggregatePrinter_da80_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_9b7da((*this).print_one, Is_2);
        AggregatePrinter_da80_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_339_1a4d9((*this).print_one, Is_3);
        AggregatePrinter_da80_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_3_integral_constant_usize_3_const_339_8808e((*this).print_one, Is_4);
    }
}

impl AggregatePrinter_5e45_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_1b76(this: *const Self, Is: integral_constant<usize>, Is_2: integral_constant<usize>) {
        AggregatePrinter_5e45_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_f6fc0((*this).print_one, Is);
        AggregatePrinter_5e45_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_8259a((*this).print_one, Is_2);
    }
}

impl AggregatePrinter_14a4_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_a6b9(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
        Is_4: integral_constant<usize>,
    ) {
        AggregatePrinter_14a4_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_feccf((*this).print_one, Is);
        AggregatePrinter_14a4_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_f8c86((*this).print_one, Is_2);
        AggregatePrinter_14a4_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_339_1d5f0((*this).print_one, Is_3);
        AggregatePrinter_14a4_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_3_integral_constant_usize_3_const_339_d71ca((*this).print_one, Is_4);
    }
}

impl AggregatePrinter_0f92_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_9368(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
    ) {
        AggregatePrinter_0f92_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_198a0((*this).print_one, Is);
        AggregatePrinter_0f92_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_c81df((*this).print_one, Is_2);
        AggregatePrinter_0f92_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_339_bab68((*this).print_one, Is_3);
    }
}

impl AggregatePrinter_d3af_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_347_1526c(
        this: *const Self,
        Is: integral_constant<usize>,
    ) {
        AggregatePrinter_d3af_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_50bb1((*this).print_one, Is);
    }
}

impl AggregatePrinter_4fe4_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_47f8(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
        Is_4: integral_constant<usize>,
    ) {
        AggregatePrinter_4fe4_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_d822a((*this).print_one, Is);
        AggregatePrinter_4fe4_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_85035((*this).print_one, Is_2);
        AggregatePrinter_4fe4_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_339_a2ab9((*this).print_one, Is_3);
        AggregatePrinter_4fe4_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_3_integral_constant_usize_3_const_339_eac03((*this).print_one, Is_4);
    }
}

impl AggregatePrinter_4957_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_a116(this: *const Self, Is: integral_constant<usize>, Is_2: integral_constant<usize>) {
        AggregatePrinter_4957_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_2b725((*this).print_one, Is);
        AggregatePrinter_4957_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_480a4((*this).print_one, Is_2);
    }
}

impl AggregatePrinter_69c2_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_9a92(this: *const Self, Is: integral_constant<usize>, Is_2: integral_constant<usize>) {
        AggregatePrinter_69c2_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_f0a88((*this).print_one, Is);
        AggregatePrinter_69c2_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_41466((*this).print_one, Is_2);
    }
}

impl AggregatePrinter_2f23_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_1c44(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
    ) {
        AggregatePrinter_2f23_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_4369b((*this).print_one, Is);
        AggregatePrinter_2f23_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_85b8b((*this).print_one, Is_2);
        AggregatePrinter_2f23_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_339_3fde3((*this).print_one, Is_3);
    }
}

impl AggregatePrinter_3236_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_2fee(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
    ) {
        AggregatePrinter_3236_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_99cdc((*this).print_one, Is);
        AggregatePrinter_3236_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_8afcb((*this).print_one, Is_2);
        AggregatePrinter_3236_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_339_3d80c((*this).print_one, Is_3);
    }
}

impl AggregatePrinter_41fb_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_347_e69ac(
        this: *const Self,
        Is: integral_constant<usize>,
    ) {
        AggregatePrinter_41fb_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_bc855((*this).print_one, Is);
    }
}

impl AggregatePrinter_bb20_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_347_b8f38(
        this: *const Self,
        Is: integral_constant<usize>,
    ) {
        AggregatePrinter_bb20_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_f04f1((*this).print_one, Is);
    }
}

impl AggregatePrinter_70d8_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_7468(this: *const Self, Is: integral_constant<usize>, Is_2: integral_constant<usize>) {
        AggregatePrinter_70d8_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_9a898((*this).print_one, Is);
        AggregatePrinter_70d8_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_7c86d((*this).print_one, Is_2);
    }
}

impl AggregatePrinter_3a62_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_347_b1683(
        this: *const Self,
        Is: integral_constant<usize>,
    ) {
        AggregatePrinter_3a62_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_d59db((*this).print_one, Is);
    }
}

impl AggregatePrinter_bcc3_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_347_d8d41(
        this: *const Self,
        Is: integral_constant<usize>,
    ) {
        AggregatePrinter_bcc3_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_95103((*this).print_one, Is);
    }
}

impl AggregatePrinter_d1b5_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_a912(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
        Is_4: integral_constant<usize>,
    ) {
        AggregatePrinter_d1b5_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_fba74((*this).print_one, Is);
        AggregatePrinter_d1b5_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_42c2a((*this).print_one, Is_2);
        AggregatePrinter_d1b5_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_339_27997((*this).print_one, Is_3);
        AggregatePrinter_d1b5_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_3_integral_constant_usize_3_const_339_3b9e1((*this).print_one, Is_4);
    }
}

impl AggregatePrinter_59c2_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_d70c(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
    ) {
        AggregatePrinter_59c2_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_1fe9a((*this).print_one, Is);
        AggregatePrinter_59c2_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_d83a1((*this).print_one, Is_2);
        AggregatePrinter_59c2_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_339_a389b((*this).print_one, Is_3);
    }
}

impl AggregatePrinter_0c9f_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_05ab(this: *const Self, Is: integral_constant<usize>, Is_2: integral_constant<usize>) {
        AggregatePrinter_0c9f_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_d79cd((*this).print_one, Is);
        AggregatePrinter_0c9f_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_27227((*this).print_one, Is_2);
    }
}

impl AggregatePrinter_9136_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_40a4(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
        Is_4: integral_constant<usize>,
    ) {
        AggregatePrinter_9136_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_04296((*this).print_one, Is);
        AggregatePrinter_9136_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_63c6f((*this).print_one, Is_2);
        AggregatePrinter_9136_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_339_9d435((*this).print_one, Is_3);
        AggregatePrinter_9136_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_3_integral_constant_usize_3_const_339_bc2cc((*this).print_one, Is_4);
    }
}

impl AggregatePrinter_4064_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_f180(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
        Is_4: integral_constant<usize>,
        Is_5: integral_constant<usize>,
        Is_6: integral_constant<usize>,
        Is_7: integral_constant<usize>,
        Is_8: integral_constant<usize>,
        Is_9: integral_constant<usize>,
        Is_10: integral_constant<usize>,
        Is_11: integral_constant<usize>,
        Is_12: integral_constant<usize>,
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
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
        Is_4: integral_constant<usize>,
        Is_5: integral_constant<usize>,
        Is_6: integral_constant<usize>,
        Is_7: integral_constant<usize>,
        Is_8: integral_constant<usize>,
        Is_9: integral_constant<usize>,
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
    pub unsafe fn call_6880(this: *const Self, Is: integral_constant<usize>, Is_2: integral_constant<usize>) {
        AggregatePrinter_3863_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_2edc5((*this).print_one, Is);
        AggregatePrinter_3863_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_a223e((*this).print_one, Is_2);
    }
}

impl AggregatePrinter_fe15_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_7519(this: *const Self, Is: integral_constant<usize>, Is_2: integral_constant<usize>) {
        AggregatePrinter_fe15_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_642d5((*this).print_one, Is);
        AggregatePrinter_fe15_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_176b4((*this).print_one, Is_2);
    }
}

impl AggregatePrinter_9fb8_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_78a8(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
    ) {
        AggregatePrinter_9fb8_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_d7ca1((*this).print_one, Is);
        AggregatePrinter_9fb8_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_0e3e6((*this).print_one, Is_2);
        AggregatePrinter_9fb8_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_339_047f6((*this).print_one, Is_3);
    }
}

impl AggregatePrinter_f425_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_4dc3(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
        Is_4: integral_constant<usize>,
        Is_5: integral_constant<usize>,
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
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
        Is_4: integral_constant<usize>,
    ) {
        AggregatePrinter_4cc5_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_f2cd8((*this).print_one, Is);
        AggregatePrinter_4cc5_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_80a85((*this).print_one, Is_2);
        AggregatePrinter_4cc5_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_339_9726d((*this).print_one, Is_3);
        AggregatePrinter_4cc5_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_3_integral_constant_usize_3_const_339_c7216((*this).print_one, Is_4);
    }
}

impl AggregatePrinter_19d5_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_7025(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
    ) {
        AggregatePrinter_19d5_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_f21ba((*this).print_one, Is);
        AggregatePrinter_19d5_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_7d573((*this).print_one, Is_2);
        AggregatePrinter_19d5_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_339_ea01e((*this).print_one, Is_3);
    }
}

impl AggregatePrinter_4080_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_347_f1a44(
        this: *const Self,
        Is: integral_constant<usize>,
    ) {
        AggregatePrinter_4080_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_e59f2((*this).print_one, Is);
    }
}

impl AggregatePrinter_2943_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_55e5(this: *const Self, Is: integral_constant<usize>, Is_2: integral_constant<usize>) {
        AggregatePrinter_2943_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_317b2((*this).print_one, Is);
        AggregatePrinter_2943_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_3830e((*this).print_one, Is_2);
    }
}

impl AggregatePrinter_6002_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_219d(this: *const Self, Is: integral_constant<usize>, Is_2: integral_constant<usize>) {
        AggregatePrinter_6002_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_f90a3((*this).print_one, Is);
        AggregatePrinter_6002_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_ff530((*this).print_one, Is_2);
    }
}

impl AggregatePrinter_9e05_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_347_243bd(
        this: *const Self,
        Is: integral_constant<usize>,
    ) {
        AggregatePrinter_9e05_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_13530((*this).print_one, Is);
    }
}

impl AggregatePrinter_8164_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_347_664f9(
        this: *const Self,
        Is: integral_constant<usize>,
    ) {
        AggregatePrinter_8164_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_41b58((*this).print_one, Is);
    }
}

impl AggregatePrinter_2f53_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn call_f342(this: *const Self, Is: integral_constant<usize>, Is_2: integral_constant<usize>) {
        AggregatePrinter_2f53_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_0ddcb((*this).print_one, Is);
        AggregatePrinter_2f53_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_339_e990d((*this).print_one, Is_2);
    }
}

impl AggregatePrinter_f465_PrintFormattedAggregateValue_Lambda_347 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_347_f59b4(
        this: *const Self,
        Is: integral_constant<usize>,
    ) {
        AggregatePrinter_f465_PrintFormattedAggregateValue_Lambda_339::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_339_fd61f((*this).print_one, Is);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_VariantPrinter_68fc3<Inner0, Inner1, Inner2, Inner3, T> {
    pub inner: *const __Cr_tuple_78ba7<Inner0, Inner1, Inner2, Inner3, T>,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, Inner3)>,
}

pub type VariantPrinter_Domain_Value_c3ea =
    internal_VariantPrinter_68fc3<Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>, __tuple_impl_9901>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_VariantPrinter_98591<Inner0, Inner1, Inner2, T> {
    pub inner: *const __Cr_tuple_5e5fd<Inner0, Inner1, Inner2, T>,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2)>,
}

pub type VariantPrinter_Domain_Value_ad88 =
    internal_VariantPrinter_98591<Domain<Value>, MapImpl_fn_fb3d, MapImpl_fn_9d1d, __tuple_impl_8387>;

pub type VariantPrinter_fecb = internal_VariantPrinter_98591<
    AggregateOfImpl_FunctionType_1_8b68,
    AggregateOfImpl_StructType_1_323a,
    AggregateOfImpl_ArrayType_1_e6c3,
    __tuple_impl_a29b,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_VariantPrinter_56465<Inner0, Inner1, T> {
    pub inner: *const __Cr_tuple_273e7<Inner0, Inner1, T>,
    pub _of: std::marker::PhantomData<(Inner0, Inner1)>,
}

pub type VariantPrinter_70a0 =
    internal_VariantPrinter_56465<AggregateOfImpl_NumType_1_7ad2, MapImpl_Lambda_3383, __tuple_impl_ac59>;

pub type VariantPrinter_a002 = internal_VariantPrinter_56465<
    AggregateOfImpl_RecursionGroup_1_5817,
    AggregateOfImpl_RecursionGroup_1_5817,
    __tuple_impl_da3f,
>;

pub type VariantPrinter_250b =
    internal_VariantPrinter_56465<BitFlagCombinationOfImpl_Flag, BitFlagCombinationOfImpl_Flag, __tuple_impl_477c>;

pub type VariantPrinter_e039 =
    internal_VariantPrinter_56465<ElementOfImpl<i32, vector_i32>, ArbitraryImpl<i32>, __tuple_impl_2246>;

pub type VariantPrinter_c13d = internal_VariantPrinter_68fc3<
    ElementOfImpl<vector_JsType, vector_vector_u8>,
    SequenceContainerOfImpl_vector_u8_8317,
    SequenceContainerOfImpl_vector_u8_7bbb,
    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
    __tuple_impl_c66a,
>;

pub type VariantPrinter_f640 = internal_VariantPrinter_68fc3<
    ElementOfImpl<vector_u16, vector_vector_u16>,
    SequenceContainerOfImpl_vector_u16_fa3a,
    SequenceContainerOfImpl_vector_u16_fd77,
    SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16,
    __tuple_impl_4588,
>;

pub type VariantPrinter_13de =
    internal_VariantPrinter_56465<ElementOfImpl<u32, vector_BigO>, InRangeImpl<u32>, __tuple_impl_9fdf>;

pub type VariantPrinter_1b4b = internal_VariantPrinter_98591<
    ElementOfImpl<FuzzExtMulPairwiseTree, vector_FuzzExtMulPairwiseTree>,
    ElementOfImpl<FuzzExtMulPairwiseTree, vector_FuzzExtMulPairwiseTree>,
    MapImpl_Lambda_e246,
    __tuple_impl_2678,
>;

pub type VariantPrinter_456d =
    internal_VariantPrinter_56465<ElementOfImpl_GenericKind, InRangeImpl<u32>, __tuple_impl_ae3b>;

pub type VariantPrinter_InRangeImpl_i8_ElementOfImpl_i8 =
    internal_VariantPrinter_56465<InRangeImpl<i8>, ElementOfImpl<i8, vector_i8>, __tuple_impl_7b67>;

pub type VariantPrinter_b0fb =
    internal_VariantPrinter_56465<MapImpl_Lambda_5faa, MapImpl_Lambda_e38c, __tuple_impl_d4aa>;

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
            variant_CopyableAny_dc04::__Cr_index_const_f7d35(v),
            VariantPrinter_Domain_Value_c3ea_PrintCorpusValue_1196_Lambda {
                this_: this,
                v,
                out: &raw mut out,
                mode: &raw mut mode,
                _of: std::marker::PhantomData,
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
            variant_CopyableAny_f486::__Cr_index_const_c68d5(v),
            VariantPrinter_Domain_Value_ad88_PrintCorpusValue_aef4_Lambda {
                this_: this,
                v,
                out: &raw mut out,
                mode: &raw mut mode,
                _of: std::marker::PhantomData,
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
            VariantPrinter_fecb_PrintCorpusValue_cdd1_Lambda {
                this_: this,
                v,
                out: &raw mut out,
                mode: &raw mut mode,
                _of: std::marker::PhantomData,
            },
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
            VariantPrinter_70a0_PrintCorpusValue_a76e_Lambda {
                this_: this,
                v,
                out: &raw mut out,
                mode: &raw mut mode,
                _of: std::marker::PhantomData,
            },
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
            variant_37e9::__Cr_index_const_791c8(v),
            VariantPrinter_a002_PrintCorpusValue_245b_Lambda { this_: this, v, out: &raw mut out, mode: &raw mut mode },
        );
    }
}

impl VariantPrinter_250b {
    #[inline]
    pub unsafe fn PrintCorpusValue_variant_Flag_Flag(
        this: *const Self,
        v: *const variant_ExitCodeT_SignalT,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        // The source code version will work as long as the types are unambiguous.
        // Printing the whole variant type to call the explicit constructor might be
        // an issue.
        internal_Switch_2_Lambda_usize_Lambda_63_b737e(
            (*v).__Cr_index_const_55223(),
            VariantPrinter_250b_PrintCorpusValue_variant_Flag_Flag_Lambda {
                this_: this,
                v,
                out: &raw mut out,
                mode: &raw mut mode,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl VariantPrinter_e039 {
    #[inline]
    pub unsafe fn PrintCorpusValue_eba5(
        this: *const Self,
        v: *const __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        // The source code version will work as long as the types are unambiguous.
        // Printing the whole variant type to call the explicit constructor might be
        // an issue.
        internal_Switch_2_Lambda_usize_Lambda_63_960de(
            (*v).__Cr_index_const_55223(),
            VariantPrinter_e039_PrintCorpusValue_eba5_Lambda {
                this_: this,
                v,
                out: &raw mut out,
                mode: &raw mut mode,
                _of: std::marker::PhantomData,
            },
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
            variant_d3fa::__Cr_index_const_f7d35(v),
            VariantPrinter_c13d_PrintCorpusValue_7579_Lambda {
                this_: this,
                v,
                out: &raw mut out,
                mode: &raw mut mode,
                _of: std::marker::PhantomData,
            },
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
            variant_e1d0::__Cr_index_const_f7d35(v),
            VariantPrinter_f640_PrintCorpusValue_eba5_Lambda {
                this_: this,
                v,
                out: &raw mut out,
                mode: &raw mut mode,
                _of: std::marker::PhantomData,
            },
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
            (*v).__Cr_index_const_55223(),
            VariantPrinter_13de_PrintCorpusValue_c4f9_Lambda {
                this_: this,
                v,
                out: &raw mut out,
                mode: &raw mut mode,
                _of: std::marker::PhantomData,
            },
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
            variant_ede0::__Cr_index_const_8e5e9(v),
            VariantPrinter_1b4b_PrintCorpusValue_e0ae_Lambda {
                this_: this,
                v,
                out: &raw mut out,
                mode: &raw mut mode,
                _of: std::marker::PhantomData,
            },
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
            (*v).__Cr_index_const_55223(),
            VariantPrinter_456d_PrintCorpusValue_7041_Lambda {
                this_: this,
                v,
                out: &raw mut out,
                mode: &raw mut mode,
                _of: std::marker::PhantomData,
            },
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
            (*v).__Cr_index_const_55223(),
            VariantPrinter_InRangeImpl_i8_ElementOfImpl_i8_PrintCorpusValue_aa45_Lambda {
                this_: this,
                v,
                out: &raw mut out,
                mode: &raw mut mode,
                _of: std::marker::PhantomData,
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
            VariantPrinter_b0fb_PrintCorpusValue_3969_Lambda {
                this_: this,
                v,
                out: &raw mut out,
                mode: &raw mut mode,
                _of: std::marker::PhantomData,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_VariantPrinter_PrintCorpusValue_Lambda_362_ed7bb<Inner0, Inner1, T, U> {
    pub this_: *const internal_VariantPrinter_56465<Inner0, Inner1, U>,
    pub v: *const T,
    pub out: *mut FormatRawSink,
    pub mode: *mut PrintMode,
    pub _of: std::marker::PhantomData<(Inner0, Inner1)>,
}

pub type VariantPrinter_InRangeImpl_i8_ElementOfImpl_i8_PrintCorpusValue_aa45_Lambda =
    internal_VariantPrinter_PrintCorpusValue_Lambda_362_ed7bb<
        InRangeImpl<i8>,
        ElementOfImpl<i8, vector_i8>,
        variant_i8_ElementOfImplCorpusType,
        __tuple_impl_7b67,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_VariantPrinter_PrintCorpusValue_Lambda_362_d0f65<Inner0, Inner1, Inner2, Inner3, T, U> {
    pub this_: *const internal_VariantPrinter_68fc3<Inner0, Inner1, Inner2, Inner3, U>,
    pub v: *const T,
    pub out: *mut FormatRawSink,
    pub mode: *mut PrintMode,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, Inner3)>,
}

pub type VariantPrinter_Domain_Value_c3ea_PrintCorpusValue_1196_Lambda =
    internal_VariantPrinter_PrintCorpusValue_Lambda_362_d0f65<
        Domain<Value>,
        Domain<Value>,
        Domain<Value>,
        Domain<Value>,
        variant_CopyableAny_dc04,
        __tuple_impl_9901,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_VariantPrinter_PrintCorpusValue_Lambda_362_0ed77<Inner0, Inner1, Inner2, T, U> {
    pub this_: *const internal_VariantPrinter_98591<Inner0, Inner1, Inner2, U>,
    pub v: *const T,
    pub out: *mut FormatRawSink,
    pub mode: *mut PrintMode,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2)>,
}

pub type VariantPrinter_fecb_PrintCorpusValue_cdd1_Lambda = internal_VariantPrinter_PrintCorpusValue_Lambda_362_0ed77<
    AggregateOfImpl_FunctionType_1_8b68,
    AggregateOfImpl_StructType_1_323a,
    AggregateOfImpl_ArrayType_1_e6c3,
    variant_00fe,
    __tuple_impl_a29b,
>;

pub type VariantPrinter_f640_PrintCorpusValue_eba5_Lambda = internal_VariantPrinter_PrintCorpusValue_Lambda_362_d0f65<
    ElementOfImpl<vector_u16, vector_vector_u16>,
    SequenceContainerOfImpl_vector_u16_fa3a,
    SequenceContainerOfImpl_vector_u16_fd77,
    SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16,
    variant_e1d0,
    __tuple_impl_4588,
>;

pub type VariantPrinter_e039_PrintCorpusValue_eba5_Lambda = internal_VariantPrinter_PrintCorpusValue_Lambda_362_ed7bb<
    ElementOfImpl<i32, vector_i32>,
    ArbitraryImpl<i32>,
    __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>,
    __tuple_impl_2246,
>;

pub type VariantPrinter_b0fb_PrintCorpusValue_3969_Lambda = internal_VariantPrinter_PrintCorpusValue_Lambda_362_ed7bb<
    MapImpl_Lambda_5faa,
    MapImpl_Lambda_e38c,
    variant_1f78,
    __tuple_impl_d4aa,
>;

pub type VariantPrinter_70a0_PrintCorpusValue_a76e_Lambda = internal_VariantPrinter_PrintCorpusValue_Lambda_362_ed7bb<
    AggregateOfImpl_NumType_1_7ad2,
    MapImpl_Lambda_3383,
    variant_09ab,
    __tuple_impl_ac59,
>;

pub type VariantPrinter_250b_PrintCorpusValue_variant_Flag_Flag_Lambda =
    internal_VariantPrinter_PrintCorpusValue_Lambda_362_ed7bb<
        BitFlagCombinationOfImpl_Flag,
        BitFlagCombinationOfImpl_Flag,
        variant_ExitCodeT_SignalT,
        __tuple_impl_477c,
    >;

pub type VariantPrinter_456d_PrintCorpusValue_7041_Lambda = internal_VariantPrinter_PrintCorpusValue_Lambda_362_ed7bb<
    ElementOfImpl_GenericKind,
    InRangeImpl<u32>,
    variant_ElementOfImplCorpusType_u32,
    __tuple_impl_ae3b,
>;

pub type VariantPrinter_13de_PrintCorpusValue_c4f9_Lambda = internal_VariantPrinter_PrintCorpusValue_Lambda_362_ed7bb<
    ElementOfImpl<u32, vector_BigO>,
    InRangeImpl<u32>,
    variant_ElementOfImplCorpusType_u32,
    __tuple_impl_9fdf,
>;

pub type VariantPrinter_Domain_Value_ad88_PrintCorpusValue_aef4_Lambda =
    internal_VariantPrinter_PrintCorpusValue_Lambda_362_0ed77<
        Domain<Value>,
        MapImpl_fn_fb3d,
        MapImpl_fn_9d1d,
        variant_CopyableAny_f486,
        __tuple_impl_8387,
    >;

pub type VariantPrinter_c13d_PrintCorpusValue_7579_Lambda = internal_VariantPrinter_PrintCorpusValue_Lambda_362_d0f65<
    ElementOfImpl<vector_JsType, vector_vector_u8>,
    SequenceContainerOfImpl_vector_u8_8317,
    SequenceContainerOfImpl_vector_u8_7bbb,
    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
    variant_d3fa,
    __tuple_impl_c66a,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_a002_PrintCorpusValue_245b_Lambda {
    pub this_: *const VariantPrinter_a002,
    pub v: *const variant_37e9,
    pub out: *mut FormatRawSink,
    pub mode: *mut PrintMode,
}

pub type VariantPrinter_1b4b_PrintCorpusValue_e0ae_Lambda = internal_VariantPrinter_PrintCorpusValue_Lambda_362_0ed77<
    ElementOfImpl<FuzzExtMulPairwiseTree, vector_FuzzExtMulPairwiseTree>,
    ElementOfImpl<FuzzExtMulPairwiseTree, vector_FuzzExtMulPairwiseTree>,
    MapImpl_Lambda_e246,
    variant_ede0,
    __tuple_impl_2678,
>;

impl VariantPrinter_Domain_Value_c3ea_PrintCorpusValue_1196_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_362_9c683(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_d1903::<Value>(
            get_0_Domain_Value_5c01((*(*this).this_).inner),
            get_0_CopyableAny_fa7a((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_362_4b09b(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_d1903::<Value>(
            get_1_Domain_Value_d1a0((*(*this).this_).inner),
            get_1_CopyableAny_e6b4((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_362_5bbd9(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_d1903::<Value>(
            get_2_Domain_Value_eee4((*(*this).this_).inner),
            get_2_CopyableAny_04f2((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_362_783ce(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_d1903::<Value>(
            get_3_Domain_Value_3fed((*(*this).this_).inner),
            get_3_CopyableAny_505c((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl VariantPrinter_Domain_Value_ad88_PrintCorpusValue_aef4_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_362_8df22(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_d1903::<Value>(
            get_0_Domain_Value_9943((*(*this).this_).inner),
            get_0_CopyableAny_7171((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_362_9d523(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        PrintValue_b264(
            get_1_Domain_Value_66cb((*(*this).this_).inner),
            __Cr_get_T_1378_a4a37::<
                CopyableAny,
                __Cr_tuple_39ed7<list_CopyableAny>,
                __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
            >((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_362_2aa14(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        PrintValue_4342(
            get_2_Domain_Value_4779((*(*this).this_).inner),
            __Cr_get_T_1378_52a39::<
                CopyableAny,
                __Cr_tuple_39ed7<list_CopyableAny>,
                __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
            >((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl VariantPrinter_fecb_PrintCorpusValue_cdd1_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_362_52973(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        PrintValue_190b(get_0_77bb((*(*this).this_).inner), get_0_5dc2((*this).v), *(*this).out, *(*this).mode);
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_362_f3a66(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        PrintValue_3bc0(get_1_fbf6((*(*this).this_).inner), get_1_1c26((*this).v), *(*this).out, *(*this).mode);
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_362_dd562(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        PrintValue_b206(get_2_0a6d((*(*this).this_).inner), get_2_5680((*this).v), *(*this).out, *(*this).mode);
    }
}

impl VariantPrinter_70a0_PrintCorpusValue_a76e_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_362_555c7(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        PrintValue_9354(get_0_9a9c((*(*this).this_).inner), get_0_96e7((*this).v), *(*this).out, *(*this).mode);
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_362_f7265(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        PrintValue_3e57(get_1_f4eb((*(*this).this_).inner), get_1_5b72((*this).v), *(*this).out, *(*this).mode);
    }
}

impl VariantPrinter_a002_PrintCorpusValue_245b_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant<usize>) {
        PrintValue_5819(get_0_6ab7((*(*this).this_).inner), get_0_56a9((*this).v), *(*this).out, *(*this).mode);
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant<usize>) {
        PrintValue_5819(get_1_e4cc((*(*this).this_).inner), get_1_3809((*this).v), *(*this).out, *(*this).mode);
    }
}

impl VariantPrinter_250b_PrintCorpusValue_variant_Flag_Flag_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_362_ebe86(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        PrintValue_BitFlagCombinationOfImpl_Flag(
            get_0_3f3c((*(*this).this_).inner),
            *__Cr_get_T_1378_1c6b7::<Flag, Flag>((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_362_01058(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        PrintValue_BitFlagCombinationOfImpl_Flag(
            get_1_b1f6((*(*this).this_).inner),
            *__Cr_get_T_1378_7ec69::<Flag, Flag>((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl VariantPrinter_e039_PrintCorpusValue_eba5_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_362_99ce7(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        PrintValue_ElementOfImpl_i32(
            get_0_0147((*(*this).this_).inner),
            *__Cr_get_T_1378_1c6b7::<ElementOfImplCorpusType, i32>((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_362_40303(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        PrintValue_ArbitraryImpl_i32(
            get_1_479c((*(*this).this_).inner),
            *__Cr_get_T_1378_7ec69::<ElementOfImplCorpusType, i32>((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl VariantPrinter_c13d_PrintCorpusValue_7579_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_362_76085(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        PrintValue_ElementOfImpl_vector_u8(
            get_0_02d5((*(*this).this_).inner),
            *__Cr_get_T_1378_c24db::<u8>((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_362_bbb4b(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        PrintValue_f6c0(
            get_1_3ebc((*(*this).this_).inner),
            __Cr_get_T_1378_45a01::<u8>((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_362_65741(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        PrintValue_0b82(
            get_2_b233((*(*this).this_).inner),
            __Cr_get_T_1378_99c31::<u8>((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_362_b9829(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        PrintValue_e095(
            get_3_6ebc((*(*this).this_).inner),
            __Cr_get_T_1378_a6db1::<u8>((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl VariantPrinter_f640_PrintCorpusValue_eba5_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_362_988e3(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        PrintValue_ElementOfImpl_vector_u16(
            get_0_4746((*(*this).this_).inner),
            *__Cr_get_T_1378_c24db::<u16>((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_362_761b9(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        PrintValue_bdc6(
            get_1_c3d3((*(*this).this_).inner),
            __Cr_get_T_1378_45a01::<u16>((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_362_b8bce(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        PrintValue_6287(
            get_2_9dac((*(*this).this_).inner),
            __Cr_get_T_1378_99c31::<u16>((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_362_8e0bf(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        PrintValue_71d4(
            get_3_461a((*(*this).this_).inner),
            __Cr_get_T_1378_a6db1::<u16>((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl VariantPrinter_13de_PrintCorpusValue_c4f9_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_362_984c7(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        PrintValue_ElementOfImpl_u32(
            get_0_6dc3((*(*this).this_).inner),
            *__Cr_get_T_1378_1c6b7::<ElementOfImplCorpusType, u32>((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_362_3190a(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        PrintValue_InRangeImpl_u32(
            get_1_a27b((*(*this).this_).inner),
            *__Cr_get_T_1378_7ec69::<ElementOfImplCorpusType, u32>((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl VariantPrinter_1b4b_PrintCorpusValue_e0ae_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_362_244a8(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        PrintValue_b9b8(get_0_6cd7((*(*this).this_).inner), *get_0_86fa((*this).v), *(*this).out, *(*this).mode);
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_362_008e4(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        PrintValue_b9b8(get_1_73ea((*(*this).this_).inner), *get_1_29e2((*this).v), *(*this).out, *(*this).mode);
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_362_d6489(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        PrintValue_9b4a(get_2_21da((*(*this).this_).inner), get_2_9d0d((*this).v), *(*this).out, *(*this).mode);
    }
}

impl VariantPrinter_456d_PrintCorpusValue_7041_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_362_d5ab1(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        PrintValue_ElementOfImpl_GenericKind(
            get_0_3c26((*(*this).this_).inner),
            *__Cr_get_T_1378_1c6b7::<ElementOfImplCorpusType, u32>((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_362_30612(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        PrintValue_InRangeImpl_u32(
            get_1_790e((*(*this).this_).inner),
            *__Cr_get_T_1378_7ec69::<ElementOfImplCorpusType, u32>((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl VariantPrinter_InRangeImpl_i8_ElementOfImpl_i8_PrintCorpusValue_aa45_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_362_bdcee(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        PrintValue_InRangeImpl_i8(
            get_0_InRangeImpl_i8_7e27((*(*this).this_).inner),
            *get_0_i8_ElementOfImplCorpusType_1378((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_362_c0ef5(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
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
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_362_275a3(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        PrintValue_4044(get_0_0957((*(*this).this_).inner), get_0_e767((*this).v), *(*this).out, *(*this).mode);
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_362_f669b(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        PrintValue_7941(get_1_e790((*(*this).this_).inner), get_1_cbca((*this).v), *(*this).out, *(*this).mode);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerPrinter<Domain, Inner> {
    pub inner_domain: *const Inner,
    pub _of: std::marker::PhantomData<Domain>,
}

pub type ContainerPrinter_66ba = ContainerPrinter<AssociativeContainerOfImpl_set_i32_InRangeImpl_i32, InRangeImpl<i32>>;

pub type ContainerPrinter_0d2f = ContainerPrinter<SequenceContainerOfImpl_vector_Value_Domain_Value, Domain<Value>>;

pub type ContainerPrinter_c091 = ContainerPrinter<SequenceContainerOfImpl_vector_i32_InRangeImpl_i32, InRangeImpl<i32>>;

pub type ContainerPrinter_e6b8 =
    ContainerPrinter<SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16, ArbitraryImpl<u16>>;

pub type ContainerPrinter_de26 = ContainerPrinter<SequenceContainerOfImpl_a678, Domain<FuzzBinopOp>>;

pub type ContainerPrinter_25f2 = ContainerPrinter<SequenceContainerOfImpl_vector_Module_Domain_Module, Domain<Module>>;

impl ContainerPrinter<AssociativeContainerOfImpl_map_string_Value_0029, AggregateOfImpl_22b7> {
    #[inline]
    pub unsafe fn PrintCorpusValue_list_tuple_string_CopyableAny_ref(
        this: *const Self,
        val: *const list_tuple_string_CopyableAny,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first = true;
        let mut begin_1 = list_tuple_string_CopyableAny::begin_const(val);
        let end_1 = list_tuple_string_CopyableAny::end_const(val);
        while __Cr_op_ne_T_T_7f2bb::<tuple_string_CopyableAny>(begin_1, end_1) {
            let v = begin_1.op_deref();
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            PrintValue_1bbc((*this).inner_domain, v, out, mode);
            __list_const_iterator::<tuple_string_CopyableAny>::op_inc(&raw mut begin_1);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

impl ContainerPrinter_66ba {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, val: *const list_i32, out: FormatRawSink, mode: PrintMode) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first = true;
        let mut begin_1 = list_i32::begin_const(val);
        let end_1 = list_i32::end_const(val);
        while __Cr_op_ne_T_T_7f2bb::<i32>(begin_1, end_1) {
            let v = begin_1.op_deref();
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            PrintValue_InRangeImpl_i32((*this).inner_domain, *v, out, mode);
            __list_const_iterator::<i32>::op_inc(&raw mut begin_1);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

impl<T: Copy>
    ContainerPrinter<
        SequenceContainerOfImpl<
            __Cr_vector_a38e9<T, allocator<T>>,
            Domain<T>,
            list_CopyableAny,
            bool,
            __Cr_optional_15d95<bool>,
        >,
        Domain<T>,
    >
{
    #[inline]
    pub unsafe fn PrintCorpusValue_list_CopyableAny_ref(
        this: *const Self,
        val: *const list_CopyableAny,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first = true;
        let mut begin_1 = list_CopyableAny::begin_const(val);
        let end_1 = list_CopyableAny::end_const(val);
        while __Cr_op_ne_T_T_7f2bb::<CopyableAny>(begin_1, end_1) {
            let v = begin_1.op_deref();
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_d1903::<T>(
                (*this).inner_domain,
                v,
                out,
                mode,
            );
            __list_const_iterator::<CopyableAny>::op_inc(&raw mut begin_1);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

impl ContainerPrinter_c091 {
    #[inline]
    pub unsafe fn PrintCorpusValue_vector_i32_ref(
        this: *const Self,
        val: *const vector_i32,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first = true;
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
    pub unsafe fn PrintCorpusValue_vector_u16_ref(
        this: *const Self,
        val: *const vector_u16,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first = true;
        for v in rt::each(vector_u16::begin_const(val).__i_, vector_u16::end_const(val).__i_) {
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            PrintValue_ArbitraryImpl_u16((*this).inner_domain, *v, out, mode);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

impl ContainerPrinter<SequenceContainerOfImpl_vector_u16_fd77, internal_MapImpl_Lambda_InRangeImpl_i8_ff510> {
    #[inline]
    pub unsafe fn PrintCorpusValue_list_tuple_i8_ref(
        this: *const Self,
        val: *const list_tuple_i8,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first = true;
        let mut begin_1 = list_tuple_i8::begin_const(val);
        let end_1 = list_tuple_i8::end_const(val);
        while __Cr_op_ne_T_T_7f2bb::<__Cr_tuple_39ed7<i8>>(begin_1, end_1) {
            let v = begin_1.op_deref();
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            domain_implementor_PrintValue_MapImpl_Lambda_InRangeImpl_i8_MapImpl_Lambda_InRangeImpl_i8_ref_tuple_i8_ref__0a69f((*this).inner_domain, v, out, mode);
            __list_const_iterator::<__Cr_tuple_39ed7<i8>>::op_inc(&raw mut begin_1);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

impl ContainerPrinter<SequenceContainerOfImpl_vector_u16_fa3a, MapImpl_Lambda_3ac6> {
    #[inline]
    pub unsafe fn PrintCorpusValue_list_ff33_ref(
        this: *const Self,
        val: *const list_ff33,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first = true;
        let mut begin_1 = list_ff33::begin_const(val);
        let end_1 = list_ff33::end_const(val);
        while __Cr_op_ne_T_T_7f2bb::<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>(begin_1, end_1) {
            let v = begin_1.op_deref();
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            PrintValue_214f((*this).inner_domain, v, out, mode);
            __list_const_iterator::<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>::op_inc(&raw mut begin_1);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

impl ContainerPrinter<SequenceContainerOfImpl_cccd, AggregateOfImpl_DriverActionSpec_3f17> {
    #[inline]
    pub unsafe fn PrintCorpusValue_list_tuple_ElementOfImplCorpusType_u8_ref(
        this: *const Self,
        val: *const list_tuple_ElementOfImplCorpusType_u8,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first = true;
        let mut begin_1 = list_tuple_ElementOfImplCorpusType_u8::begin_const(val);
        let end_1 = list_tuple_ElementOfImplCorpusType_u8::end_const(val);
        while __Cr_op_ne_T_T_7f2bb::<tuple_ElementOfImplCorpusType_u8>(begin_1, end_1) {
            let v = begin_1.op_deref();
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            PrintValue_46a0((*this).inner_domain, v, out, mode);
            __list_const_iterator::<tuple_ElementOfImplCorpusType_u8>::op_inc(&raw mut begin_1);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

impl ContainerPrinter<SequenceContainerOfImpl_vector_EdgeSpec_0b25, AggregateOfImpl_EdgeSpec_1_4dbe> {
    #[inline]
    pub unsafe fn PrintCorpusValue_list_tuple_u8_ElementOfImplCorpusType_ref(
        this: *const Self,
        val: *const list_tuple_u8_ElementOfImplCorpusType,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first = true;
        let mut begin_1 = list_tuple_u8_ElementOfImplCorpusType::begin_const(val);
        let end_1 = list_tuple_u8_ElementOfImplCorpusType::end_const(val);
        while __Cr_op_ne_T_T_7f2bb::<__Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>>(begin_1, end_1) {
            let v = begin_1.op_deref();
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

impl ContainerPrinter<SequenceContainerOfImpl_4edc, AggregateOfImpl_SourceModuleSpec_d111> {
    #[inline]
    pub unsafe fn PrintCorpusValue_list_6dd3_ref(
        this: *const Self,
        val: *const list_6dd3,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first = true;
        let mut begin_1 = list_6dd3::begin_const(val);
        let end_1 = list_6dd3::end_const(val);
        while __Cr_op_ne_T_T_7f2bb::<tuple_5bd2>(begin_1, end_1) {
            let v = begin_1.op_deref();
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            PrintValue_27aa((*this).inner_domain, v, out, mode);
            __list_const_iterator::<tuple_5bd2>::op_inc(&raw mut begin_1);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

impl ContainerPrinter<SequenceContainerOfImpl_vector_StmtSpec_3667, AggregateOfImpl_StmtSpec_1_041e> {
    #[inline]
    pub unsafe fn PrintCorpusValue_list_db77_ref(
        this: *const Self,
        val: *const list_db77,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first = true;
        let mut begin_1 = list_db77::begin_const(val);
        let end_1 = list_db77::end_const(val);
        while __Cr_op_ne_T_T_7f2bb::<tuple_59c5>(begin_1, end_1) {
            let v = begin_1.op_deref();
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            PrintValue_0945((*this).inner_domain, v, out, mode);
            __list_const_iterator::<tuple_59c5>::op_inc(&raw mut begin_1);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

impl ContainerPrinter<SequenceContainerOfImpl_0fef, ElementOfImpl_SyntheticModuleKind> {
    #[inline]
    pub unsafe fn PrintCorpusValue_list_ElementOfImplCorpusType_ref(
        this: *const Self,
        val: *const list_ElementOfImplCorpusType,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first = true;
        let mut begin_1 = list_ElementOfImplCorpusType::begin_const(val);
        let end_1 = list_ElementOfImplCorpusType::end_const(val);
        while __Cr_op_ne_T_T_7f2bb::<ElementOfImplCorpusType>(begin_1, end_1) {
            let v = begin_1.op_deref();
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            PrintValue_c3ec((*this).inner_domain, *v, out, mode);
            __list_const_iterator::<ElementOfImplCorpusType>::op_inc(&raw mut begin_1);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

impl ContainerPrinter<SequenceContainerOfImpl_vector_FieldType_ad7d, AggregateOfImpl_FieldType_1_661c> {
    #[inline]
    pub unsafe fn PrintCorpusValue_list_c801_ref(
        this: *const Self,
        val: *const list_c801,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first = true;
        let mut begin_1 = list_c801::begin_const(val);
        let end_1 = list_c801::end_const(val);
        while __Cr_op_ne_T_T_7f2bb::<tuple_f893>(begin_1, end_1) {
            let v = begin_1.op_deref();
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            PrintValue_2363((*this).inner_domain, v, out, mode);
            __list_const_iterator::<tuple_f893>::op_inc(&raw mut begin_1);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

impl ContainerPrinter<SequenceContainerOfImpl_6df2, OneOfImpl_8399> {
    #[inline]
    pub unsafe fn PrintCorpusValue_list_24c3_ref(
        this: *const Self,
        val: *const list_24c3,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first = true;
        let mut begin_1 = list_24c3::begin_const(val);
        let end_1 = list_24c3::end_const(val);
        while __Cr_op_ne_T_T_7f2bb::<variant_37e9>(begin_1, end_1) {
            let v = begin_1.op_deref();
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            PrintValue_921a((*this).inner_domain, v, out, mode);
            __list_const_iterator::<variant_37e9>::op_inc(&raw mut begin_1);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

impl ContainerPrinter<SequenceContainerOfImpl_vector_SubType_db79, MapImpl_Lambda_4042> {
    #[inline]
    pub unsafe fn PrintCorpusValue_list_c7b7_ref(
        this: *const Self,
        val: *const list_c7b7,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first = true;
        let mut begin_1 = list_c7b7::begin_const(val);
        let end_1 = list_c7b7::end_const(val);
        while __Cr_op_ne_T_T_7f2bb::<tuple_d73d>(begin_1, end_1) {
            let v = begin_1.op_deref();
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            PrintValue_4714((*this).inner_domain, v, out, mode);
            __list_const_iterator::<tuple_d73d>::op_inc(&raw mut begin_1);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

impl ContainerPrinter<SequenceContainerOfImpl_vector_ValType_dc8a, MapImpl_Lambda_5faa> {
    #[inline]
    pub unsafe fn PrintCorpusValue_list_98dd_ref(
        this: *const Self,
        val: *const list_98dd,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        Format(out, &FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first = true;
        let mut begin_1 = list_98dd::begin_const(val);
        let end_1 = list_98dd::end_const(val);
        while __Cr_op_ne_T_T_7f2bb::<__Cr_tuple_39ed7<variant_09ab>>(begin_1, end_1) {
            let v = begin_1.op_deref();
            if !first {
                Format(out, &FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            PrintValue_4044((*this).inner_domain, v, out, mode);
            __list_const_iterator::<__Cr_tuple_39ed7<variant_09ab>>::op_inc(&raw mut begin_1);
        }
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

#[inline]
pub unsafe fn ConsumeFileAndLineNumber(v: *mut basic_string_view<i8, char_traits_i8>) {
    // We're essentially matching the regexp "[^:]\:\d+ ", but manually since we
    // don't want to introduce a dependency on RE2.
    let mut pos: usize = 0;
    while pos < (*v).size() {
        pos = (*v).find(b':' as i8, pos);
        if pos == usize::MAX {
            return;
        }
        // Skip the colon.
        pos = pos.wrapping_add(1);
        if pos >= (*v).size() || isdigit(*(*v).op_index(pos) as i32) == 0 {
            // Colon not followed by a digit. Skip any subsequent colons and continue.
            while pos < (*v).size() && *(*v).op_index(pos) as u8 == b':' {
                pos = pos.wrapping_add(1);
            }
            continue;
        }
        // Skip the digits.
        pos = pos.wrapping_add(1);
        while pos < (*v).size() && isdigit(*(*v).op_index(pos) as i32) != 0 {
            pos = pos.wrapping_add(1);
        }
        if pos >= (*v).size() || *(*v).op_index(pos) as u8 != b' ' {
            continue;
        }
        // Skip the space.
        pos = pos.wrapping_add(1);
        basic_string_view::<i8, char_traits_i8>::remove_prefix(v, pos);
        return;
    }
}

pub unsafe fn GetFunctionName_Lambda_ref<F: Copy>(
    ret: *mut string,
    f: *const F,
    default_name: basic_string_view<i8, char_traits_i8>,
) {
    string::ctor_string_view_0(ret, default_name, rt::zeroed!(allocator<i8>));
}

pub unsafe fn GetFunctionName<T: Copy, U: Copy>(
    ret: *mut string,
    f: Option<unsafe fn(*mut T, *const U)>,
    default_name: basic_string_view<i8, char_traits_i8>,
) {
    {
        rt::local!(buffer, [i8; 1024]);
        if Symbolize(rt::fn_address(f) as *const rt::c_void, buffer as *mut i8, size_of::<[i8; 1024]>() as i32) {
            let mut v = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(buffer as *const i8);
            ConsumeSuffix(
                &raw mut v,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"()".as_ptr(),
                    __size_: 2,
                    _of: std::marker::PhantomData,
                },
            );
            ConsumeFileAndLineNumber(&raw mut v);
            ConsumeUnnecessaryNamespacePrefix(&raw mut v);
            string::ctor_string_view_0(ret, v, rt::zeroed!(allocator<i8>));
            return;
        }
    }
    string::ctor_string_view_0(ret, default_name, rt::zeroed!(allocator<i8>));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MappedPrinter_895f1<Mapper, Inner0> {
    pub mapper: *const Mapper,
    pub inner: *const __Cr_tuple_39ed7<Inner0>,
    pub map_fn_name: basic_string_view<i8, char_traits_i8>,
}

pub type MappedPrinter_Lambda_ArbitraryImpl_bool =
    internal_MappedPrinter_895f1<ArbitraryJsonPrimitive_Lambda<bool>, ArbitraryImpl_bool>;

pub type MappedPrinter_Lambda_ArbitraryImpl_f64 =
    internal_MappedPrinter_895f1<ArbitraryJsonPrimitive_Lambda<f64>, ArbitraryImpl_f64>;

pub type MappedPrinter_Lambda_ArbitraryImpl_string =
    internal_MappedPrinter_895f1<ArbitraryJsonPrimitive_Lambda<string>, ArbitraryImpl_string>;

pub type internal_MappedPrinter_Lambda_InRangeImpl_i8_f3bdf =
    internal_MappedPrinter_895f1<ArbitraryBytes_Lambda<u8>, InRangeImpl<i8>>;

pub type internal_MappedPrinter_Lambda_InRangeImpl_i8_6c4ec =
    internal_MappedPrinter_895f1<ArbitraryBytes_Lambda<u16>, InRangeImpl<i8>>;

pub type MappedPrinter_Lambda_9663 =
    internal_MappedPrinter_895f1<ArbitraryBytes_Lambda<u8>, OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>;

pub type MappedPrinter_Lambda_c74d =
    internal_MappedPrinter_895f1<ArbitraryBytes_Lambda<u16>, OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>;

pub type MappedPrinter_Lambda_ArbitraryImpl_u32 =
    internal_MappedPrinter_895f1<ArbitraryFloat32_Lambda_277, ArbitraryImpl<u32>>;

pub type MappedPrinter_Lambda_InRangeImpl_i32 =
    internal_MappedPrinter_895f1<ArbitraryBinopStructure_Lambda, InRangeImpl<i32>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_6af3 {
    pub mapper: *const ExtMulPairwiseTree_Lambda,
    pub inner: *const tuple_1b51,
    pub map_fn_name: basic_string_view<i8, char_traits_i8>,
}

pub type MappedPrinter_Lambda_83de = internal_MappedPrinter_895f1<
    internal_no_adl_ConstructorOf_Lambda_1075_c851b<AggregateOfImpl_NumType_1_7ad2>,
    AggregateOfImpl_NumType_1_7ad2,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MappedPrinter_39d97<Mapper, Inner0, Inner1, Inner2, T> {
    pub mapper: *const Mapper,
    pub inner: *const __Cr_tuple_5e5fd<Inner0, Inner1, Inner2, T>,
    pub map_fn_name: basic_string_view<i8, char_traits_i8>,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2)>,
}

pub type MappedPrinter_Lambda_8b28 = internal_MappedPrinter_39d97<
    ConstructorOf_FuzzBinopOp_6c6f_Lambda,
    InRangeImpl<i32>,
    InRangeImpl<i32>,
    MapImpl_Lambda_InRangeImpl_i32,
    __tuple_impl_ce5d,
>;

pub type MappedPrinter_Lambda_4ce7 = internal_MappedPrinter_39d97<
    ConstructorOf_RefType_d3ff_Lambda,
    VariantOfImpl_53a7,
    ElementOfImpl_SharedFlag,
    ElementOfImpl<Nullability, vector_Nullability>,
    __tuple_impl_69ad,
>;

pub type MappedPrinter_Lambda_1552 = internal_MappedPrinter_39d97<
    ConstructorOf_SubType_ccc0_Lambda,
    VariantOfImpl_fd79,
    ArbitraryImpl_bool,
    OneOfImpl_bebd,
    __tuple_impl_5c39,
>;

pub type MappedPrinter_Lambda_82ab = internal_MappedPrinter_895f1<
    internal_no_adl_ConstructorOf_Lambda_1075_c851b<VariantOfImpl_8c94>,
    VariantOfImpl_8c94,
>;

pub type MappedPrinter_fn_b300 = internal_MappedPrinter_895f1<
    Option<unsafe fn(*mut Value, *const map_string_Value)>,
    AssociativeContainerOfImpl_map_string_Value_0029,
>;

pub type MappedPrinter_fn_e17f = internal_MappedPrinter_895f1<
    Option<unsafe fn(*mut Value, *const __Cr_vector_Value_e452e)>,
    SequenceContainerOfImpl_vector_Value_Domain_Value,
>;

pub type MappedPrinter_fn_Domain_Value =
    internal_MappedPrinter_895f1<Option<unsafe fn(*mut string, *const Value)>, Domain<Value>>;

impl MappedPrinter_Lambda_ArbitraryImpl_bool {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_bool(
        this: *const Self,
        corpus_value: *const __Cr_tuple_39ed7<bool>,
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
                UnknownPrinter::PrintUserValue::<Value>(
                    &mut internal_AutodetectTypePrinter_658_d6e31(),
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
                let default_name: basic_string_view<i8, char_traits_i8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size_: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(
                        out,
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s(".as_ptr()),
                        {
                            GetFunctionName_Lambda_ref::<ArbitraryJsonPrimitive_Lambda<bool>>(
                                t_1.p(),
                                (*this).mapper,
                                default_name,
                            );
                            t_1.live()
                        },
                    );
                }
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
        corpus_value: *const __Cr_tuple_39ed7<f64>,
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
                UnknownPrinter::PrintUserValue::<Value>(
                    &mut internal_AutodetectTypePrinter_658_d6e31(),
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
                let default_name: basic_string_view<i8, char_traits_i8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size_: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(
                        out,
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s(".as_ptr()),
                        {
                            GetFunctionName_Lambda_ref::<ArbitraryJsonPrimitive_Lambda<f64>>(
                                t_1.p(),
                                (*this).mapper,
                                default_name,
                            );
                            t_1.live()
                        },
                    );
                }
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
        corpus_value: *const __Cr_tuple_39ed7<string>,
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
                UnknownPrinter::PrintUserValue::<Value>(
                    &mut internal_AutodetectTypePrinter_658_d6e31(),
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
                let default_name: basic_string_view<i8, char_traits_i8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size_: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(
                        out,
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s(".as_ptr()),
                        {
                            GetFunctionName_Lambda_ref::<ArbitraryJsonPrimitive_Lambda<string>>(
                                t_1.p(),
                                (*this).mapper,
                                default_name,
                            );
                            t_1.live()
                        },
                    );
                }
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

impl internal_MappedPrinter_895f1<ArbitraryFlags_Lambda_54, OneOfImpl_9ab7> {
    #[inline]
    pub unsafe fn PrintCorpusValue_tuple_variant_Flag_Flag(
        this: *const Self,
        corpus_value: *const __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = internal_ApplyIndex_1_Lambda_Lambda_54_52feb(
            MappedPrinter_Lambda_116f_PrintCorpusValue_tuple_variant_Flag_Flag_Lambda_507 { this_: this, corpus_value },
        );
        match mode {
            print_mode::kHumanReadable => {
                // In human readable mode we try and print the user value.
                UnknownPrinter::PrintUserValue::<Flags<i32, i32>>(
                    &mut internal_AutodetectTypePrinter_658_d6e31(),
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
                let default_name: basic_string_view<i8, char_traits_i8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size_: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(
                        out,
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s(".as_ptr()),
                        {
                            GetFunctionName_Lambda_ref::<ArbitraryFlags_Lambda_54>(
                                t_1.p(),
                                (*this).mapper,
                                default_name,
                            );
                            t_1.live()
                        },
                    );
                }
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
    pub unsafe fn internal_PrintCorpusValue_tuple_i8_tuple_i8_ref_FormatRawSink_PrintMode_const_504_880d7(
        this: *const Self,
        corpus_value: *const __Cr_tuple_39ed7<i8>,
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
                IntegralPrinter::PrintUserValue_u8(&internal_AutodetectTypePrinter_658_46841(), value, out, mode);
            }
            print_mode::kSourceCode => 'switch: {
                if (*this).map_fn_name.empty() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    IntegralPrinter::PrintUserValue_u8(&internal_AutodetectTypePrinter_658_46841(), value, out, mode);
                    break 'switch;
                }
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: basic_string_view<i8, char_traits_i8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size_: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(
                        out,
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s(".as_ptr()),
                        {
                            GetFunctionName_Lambda_ref::<ArbitraryBytes_Lambda<u8>>(
                                t_1.p(),
                                (*this).mapper,
                                default_name,
                            );
                            t_1.live()
                        },
                    );
                }
                let print_one =
                    internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_537_b63f7 {
                        out: &raw mut out,
                        this_: this,
                        corpus_value,
                        mode: &raw mut mode,
                    };
                internal_ApplyIndex_Lambda_54_f1f4f::<u8>(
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
    pub unsafe fn internal_PrintCorpusValue_tuple_i8_tuple_i8_ref_FormatRawSink_PrintMode_const_504_20e2a(
        this: *const Self,
        corpus_value: *const __Cr_tuple_39ed7<i8>,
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
                IntegralPrinter::PrintUserValue_u16(&internal_AutodetectTypePrinter_658_46841(), value, out, mode);
            }
            print_mode::kSourceCode => 'switch: {
                if (*this).map_fn_name.empty() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    IntegralPrinter::PrintUserValue_u16(&internal_AutodetectTypePrinter_658_46841(), value, out, mode);
                    break 'switch;
                }
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: basic_string_view<i8, char_traits_i8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size_: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(
                        out,
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s(".as_ptr()),
                        {
                            GetFunctionName_Lambda_ref::<ArbitraryBytes_Lambda<u16>>(
                                t_1.p(),
                                (*this).mapper,
                                default_name,
                            );
                            t_1.live()
                        },
                    );
                }
                let print_one =
                    internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_537_126e1 {
                        out: &raw mut out,
                        this_: this,
                        corpus_value,
                        mode: &raw mut mode,
                    };
                internal_ApplyIndex_Lambda_54_f1f4f::<u16>(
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
        corpus_value: *const __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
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
                IntegralPrinter::PrintUserValue_u16(&internal_AutodetectTypePrinter_658_46841(), value, out, mode);
            }
            print_mode::kSourceCode => 'switch: {
                if (*this).map_fn_name.empty() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    IntegralPrinter::PrintUserValue_u16(&internal_AutodetectTypePrinter_658_46841(), value, out, mode);
                    break 'switch;
                }
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: basic_string_view<i8, char_traits_i8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size_: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(
                        out,
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s(".as_ptr()),
                        {
                            GetFunctionName_Lambda_ref::<ArbitraryBytes_Lambda<u16>>(
                                t_1.p(),
                                (*this).mapper,
                                default_name,
                            );
                            t_1.live()
                        },
                    );
                }
                let print_one = MappedPrinter_Lambda_c74d_PrintCorpusValue_24af_Lambda_537 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                internal_ApplyIndex_Lambda_54_4fde9::<u16>(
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
        corpus_value: *const __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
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
                IntegralPrinter::PrintUserValue_u8(&internal_AutodetectTypePrinter_658_46841(), value, out, mode);
            }
            print_mode::kSourceCode => 'switch: {
                if (*this).map_fn_name.empty() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    IntegralPrinter::PrintUserValue_u8(&internal_AutodetectTypePrinter_658_46841(), value, out, mode);
                    break 'switch;
                }
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: basic_string_view<i8, char_traits_i8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size_: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(
                        out,
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s(".as_ptr()),
                        {
                            GetFunctionName_Lambda_ref::<ArbitraryBytes_Lambda<u8>>(
                                t_1.p(),
                                (*this).mapper,
                                default_name,
                            );
                            t_1.live()
                        },
                    );
                }
                let print_one = MappedPrinter_Lambda_9663_PrintCorpusValue_25f3_Lambda_537 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                internal_ApplyIndex_Lambda_54_4fde9::<u8>(MappedPrinter_Lambda_9663_PrintCorpusValue_25f3_Lambda_542 {
                    print_one: &raw const print_one,
                });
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
        corpus_value: *const __Cr_tuple_39ed7<u32>,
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
                    &mut internal_AutodetectTypePrinter_658_23bff(),
                    &raw const value,
                    out,
                    mode,
                );
            }
            print_mode::kSourceCode => 'switch: {
                if (*this).map_fn_name.empty() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    CustomPrinter::PrintUserValue_Float32_void(
                        &mut internal_AutodetectTypePrinter_658_23bff(),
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
                let default_name: basic_string_view<i8, char_traits_i8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size_: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(
                        out,
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s(".as_ptr()),
                        {
                            GetFunctionName_Lambda_ref::<ArbitraryFloat32_Lambda_277>(
                                t_1.p(),
                                (*this).mapper,
                                default_name,
                            );
                            t_1.live()
                        },
                    );
                }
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
        corpus_value: *const __Cr_tuple_39ed7<i32>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = internal_ApplyIndex_1_Lambda_Lambda_54_da31b(
            MappedPrinter_Lambda_InRangeImpl_i32_PrintCorpusValue_tuple_i32_Lambda_507 { this_: this, corpus_value },
        );
        match mode {
            print_mode::kHumanReadable => {
                // In human readable mode we try and print the user value.
                IntegralPrinter::PrintUserValue_bool(&internal_AutodetectTypePrinter_658_46841(), value, out, mode);
            }
            print_mode::kSourceCode => 'switch: {
                if (*this).map_fn_name.empty() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    IntegralPrinter::PrintUserValue_bool(&internal_AutodetectTypePrinter_658_46841(), value, out, mode);
                    break 'switch;
                }
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: basic_string_view<i8, char_traits_i8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size_: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(
                        out,
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s(".as_ptr()),
                        {
                            GetFunctionName_Lambda_ref::<ArbitraryBinopStructure_Lambda>(
                                t_1.p(),
                                (*this).mapper,
                                default_name,
                            );
                            t_1.live()
                        },
                    );
                }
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

impl internal_MappedPrinter_895f1<ArbitrarySimd_Lambda_651, AggregateOfImpl_array_i32_4_0_8b08> {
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
                    &mut internal_AutodetectTypePrinter_658_23bff(),
                    &raw const value,
                    out,
                    mode,
                );
            }
            print_mode::kSourceCode => 'switch: {
                if (*this).map_fn_name.empty() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    CustomPrinter::PrintUserValue_Simd128_void(
                        &mut internal_AutodetectTypePrinter_658_23bff(),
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
                let default_name: basic_string_view<i8, char_traits_i8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size_: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(
                        out,
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s(".as_ptr()),
                        {
                            GetFunctionName_Lambda_ref::<ArbitrarySimd_Lambda_651>(
                                t_1.p(),
                                (*this).mapper,
                                default_name,
                            );
                            t_1.live()
                        },
                    );
                }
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
                    &mut internal_AutodetectTypePrinter_658_c09b9(),
                    &raw const value,
                    out,
                    mode,
                );
            }
            print_mode::kSourceCode => 'switch: {
                if (*this).map_fn_name.empty() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    AutodetectAggregatePrinter::PrintUserValue_FuzzExtMulPairwiseTree(
                        &mut internal_AutodetectTypePrinter_658_c09b9(),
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
                let default_name: basic_string_view<i8, char_traits_i8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size_: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(
                        out,
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s(".as_ptr()),
                        {
                            GetFunctionName_Lambda_ref::<ExtMulPairwiseTree_Lambda>(
                                t_1.p(),
                                (*this).mapper,
                                default_name,
                            );
                            t_1.live()
                        },
                    );
                }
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
        corpus_value: *const __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>,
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
                UnknownPrinter::PrintUserValue::<ValType>(
                    &mut internal_AutodetectTypePrinter_658_d6e31(),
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
                let default_name: basic_string_view<i8, char_traits_i8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size_: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(
                        out,
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s(".as_ptr()),
                        {
                            GetFunctionName_Lambda_ref::<
                                internal_no_adl_ConstructorOf_Lambda_1075_c851b<AggregateOfImpl_NumType_1_7ad2>,
                            >(t_1.p(), (*this).mapper, default_name);
                            t_1.live()
                        },
                    );
                }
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
            MappedPrinter_Lambda_8b28_PrintCorpusValue_tuple_i32_i32_tuple_i32_Lambda_507 {
                this_: this,
                corpus_value,
                _of: std::marker::PhantomData,
            },
        );
        match mode {
            print_mode::kHumanReadable => {
                // In human readable mode we try and print the user value.
                AutodetectAggregatePrinter::PrintUserValue_FuzzBinopOp(
                    &mut internal_AutodetectTypePrinter_658_c09b9(),
                    &raw const value,
                    out,
                    mode,
                );
            }
            print_mode::kSourceCode => 'switch: {
                if (*this).map_fn_name.empty() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    AutodetectAggregatePrinter::PrintUserValue_FuzzBinopOp(
                        &mut internal_AutodetectTypePrinter_658_c09b9(),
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
                let default_name: basic_string_view<i8, char_traits_i8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size_: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(
                        out,
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s(".as_ptr()),
                        {
                            GetFunctionName_Lambda_ref::<ConstructorOf_FuzzBinopOp_6c6f_Lambda>(
                                t_1.p(),
                                (*this).mapper,
                                default_name,
                            );
                            t_1.live()
                        },
                    );
                }
                let print_one = MappedPrinter_Lambda_8b28_PrintCorpusValue_tuple_i32_i32_tuple_i32_Lambda_537 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                    _of: std::marker::PhantomData,
                };
                internal_ApplyIndex_3_Lambda_Lambda_54_d625e(
                    MappedPrinter_Lambda_8b28_PrintCorpusValue_tuple_i32_i32_tuple_i32_Lambda_542 {
                        print_one: &raw const print_one,
                        _of: std::marker::PhantomData,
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
                _of: std::marker::PhantomData,
            });
        match mode {
            print_mode::kHumanReadable => {
                // In human readable mode we try and print the user value.
                UnknownPrinter::PrintUserValue::<RefType>(
                    &mut internal_AutodetectTypePrinter_658_d6e31(),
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
                let default_name: basic_string_view<i8, char_traits_i8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size_: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(
                        out,
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s(".as_ptr()),
                        {
                            GetFunctionName_Lambda_ref::<ConstructorOf_RefType_d3ff_Lambda>(
                                t_1.p(),
                                (*this).mapper,
                                default_name,
                            );
                            t_1.live()
                        },
                    );
                }
                let print_one = MappedPrinter_Lambda_4ce7_PrintCorpusValue_ab1f_Lambda_537 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                    _of: std::marker::PhantomData,
                };
                internal_ApplyIndex_3_Lambda_Lambda_54_b7848(
                    MappedPrinter_Lambda_4ce7_PrintCorpusValue_ab1f_Lambda_542 {
                        print_one: &raw const print_one,
                        _of: std::marker::PhantomData,
                    },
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
            MappedPrinter_Lambda_1552_PrintCorpusValue_c6f4_Lambda_507 {
                this_: this,
                corpus_value,
                _of: std::marker::PhantomData,
            },
        );
        let _value = rt::guard(&raw mut value);
        match mode {
            print_mode::kHumanReadable => {
                // In human readable mode we try and print the user value.
                UnknownPrinter::PrintUserValue::<SubType>(
                    &mut internal_AutodetectTypePrinter_658_d6e31(),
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
                let default_name: basic_string_view<i8, char_traits_i8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size_: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(
                        out,
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s(".as_ptr()),
                        {
                            GetFunctionName_Lambda_ref::<ConstructorOf_SubType_ccc0_Lambda>(
                                t_1.p(),
                                (*this).mapper,
                                default_name,
                            );
                            t_1.live()
                        },
                    );
                }
                let print_one = MappedPrinter_Lambda_1552_PrintCorpusValue_c6f4_Lambda_537 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                    _of: std::marker::PhantomData,
                };
                internal_ApplyIndex_3_Lambda_Lambda_54_4630b(
                    MappedPrinter_Lambda_1552_PrintCorpusValue_c6f4_Lambda_542 {
                        print_one: &raw const print_one,
                        _of: std::marker::PhantomData,
                    },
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
        corpus_value: *const __Cr_tuple_39ed7<variant_09ab>,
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
                UnknownPrinter::PrintUserValue::<ValType>(
                    &mut internal_AutodetectTypePrinter_658_d6e31(),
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
                let default_name: basic_string_view<i8, char_traits_i8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size_: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(
                        out,
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s(".as_ptr()),
                        {
                            GetFunctionName_Lambda_ref::<
                                internal_no_adl_ConstructorOf_Lambda_1075_c851b<VariantOfImpl_8c94>,
                            >(t_1.p(), (*this).mapper, default_name);
                            t_1.live()
                        },
                    );
                }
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
        corpus_value: *const __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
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
                UnknownPrinter::PrintUserValue::<Value>(
                    &mut internal_AutodetectTypePrinter_658_d6e31(),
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
                let default_name: basic_string_view<i8, char_traits_i8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size_: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(
                        out,
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s(".as_ptr()),
                        {
                            GetFunctionName::<Value, map_string_Value>(t_1.p(), *(*this).mapper, default_name);
                            t_1.live()
                        },
                    );
                }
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
        corpus_value: *const __Cr_tuple_39ed7<list_CopyableAny>,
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
                UnknownPrinter::PrintUserValue::<Value>(
                    &mut internal_AutodetectTypePrinter_658_d6e31(),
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
                let default_name: basic_string_view<i8, char_traits_i8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size_: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(
                        out,
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s(".as_ptr()),
                        {
                            GetFunctionName::<Value, __Cr_vector_Value_e452e>(t_1.p(), *(*this).mapper, default_name);
                            t_1.live()
                        },
                    );
                }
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
        corpus_value: *const __Cr_tuple_39ed7<CopyableAny>,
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
                internal_AutodetectTypePrinter_658_ad147().PrintUserValue_string(&raw const value, out, mode);
            }
            print_mode::kSourceCode => {
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: basic_string_view<i8, char_traits_i8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size_: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t_1, string);
                    Format_string(
                        out,
                        &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s(".as_ptr()),
                        {
                            GetFunctionName::<string, Value>(t_1.p(), *(*this).mapper, default_name);
                            t_1.live()
                        },
                    );
                }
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
pub struct internal_MappedPrinter_PrintCorpusValue_Lambda_507_31b85<Mapper, Inner0, CorpusT> {
    pub this_: *const internal_MappedPrinter_895f1<Mapper, Inner0>,
    pub corpus_value: *const CorpusT,
}

pub type MappedPrinter_Lambda_c74d_PrintCorpusValue_24af_Lambda_507 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_507_31b85<
        ArbitraryBytes_Lambda<u16>,
        OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
        __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
    >;

pub type MappedPrinter_Lambda_9663_PrintCorpusValue_25f3_Lambda_507 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_507_31b85<
        ArbitraryBytes_Lambda<u8>,
        OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
        __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MappedPrinter_PrintCorpusValue_Lambda_507_45e11<Mapper, Inner0, Inner1, Inner2, CorpusT, T> {
    pub this_: *const internal_MappedPrinter_39d97<Mapper, Inner0, Inner1, Inner2, T>,
    pub corpus_value: *const CorpusT,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2)>,
}

pub type MappedPrinter_Lambda_4ce7_PrintCorpusValue_ab1f_Lambda_507 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_507_45e11<
        ConstructorOf_RefType_d3ff_Lambda,
        VariantOfImpl_53a7,
        ElementOfImpl_SharedFlag,
        ElementOfImpl<Nullability, vector_Nullability>,
        tuple_7caf,
        __tuple_impl_69ad,
    >;

pub type MappedPrinter_Lambda_ArbitraryImpl_u32_PrintCorpusValue_tuple_u32_Lambda_507 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_507_31b85<
        ArbitraryFloat32_Lambda_277,
        ArbitraryImpl<u32>,
        __Cr_tuple_39ed7<u32>,
    >;

pub type MappedPrinter_Lambda_82ab_PrintCorpusValue_6e1b_Lambda_507 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_507_31b85<
        internal_no_adl_ConstructorOf_Lambda_1075_c851b<VariantOfImpl_8c94>,
        VariantOfImpl_8c94,
        __Cr_tuple_39ed7<variant_09ab>,
    >;

pub type internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_507_c2072 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_507_31b85<
        ArbitraryBytes_Lambda<u8>,
        InRangeImpl<i8>,
        __Cr_tuple_39ed7<i8>,
    >;

pub type internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_507_e1314 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_507_31b85<
        ArbitraryBytes_Lambda<u16>,
        InRangeImpl<i8>,
        __Cr_tuple_39ed7<i8>,
    >;

pub type MappedPrinter_fn_Domain_Value_PrintCorpusValue_tuple_CopyableAny_Lambda_507 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_507_31b85<
        Option<unsafe fn(*mut string, *const Value)>,
        Domain<Value>,
        __Cr_tuple_39ed7<CopyableAny>,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_6af3_PrintCorpusValue_de7b_Lambda_507 {
    pub this_: *const MappedPrinter_Lambda_6af3,
    pub corpus_value: *const tuple_cefd,
}

pub type MappedPrinter_fn_b300_PrintCorpusValue_6629_Lambda_507 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_507_31b85<
        Option<unsafe fn(*mut Value, *const map_string_Value)>,
        AssociativeContainerOfImpl_map_string_Value_0029,
        __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    >;

pub type MappedPrinter_Lambda_83de_PrintCorpusValue_5263_Lambda_507 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_507_31b85<
        internal_no_adl_ConstructorOf_Lambda_1075_c851b<AggregateOfImpl_NumType_1_7ad2>,
        AggregateOfImpl_NumType_1_7ad2,
        __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>,
    >;

pub type MappedPrinter_Lambda_116f_PrintCorpusValue_tuple_variant_Flag_Flag_Lambda_507 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_507_31b85<
        ArbitraryFlags_Lambda_54,
        OneOfImpl_9ab7,
        __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>,
    >;

pub type MappedPrinter_fn_e17f_PrintCorpusValue_tuple_list_CopyableAny_Lambda_507 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_507_31b85<
        Option<unsafe fn(*mut Value, *const __Cr_vector_Value_e452e)>,
        SequenceContainerOfImpl_vector_Value_Domain_Value,
        __Cr_tuple_39ed7<list_CopyableAny>,
    >;

pub type MappedPrinter_Lambda_InRangeImpl_i32_PrintCorpusValue_tuple_i32_Lambda_507 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_507_31b85<
        ArbitraryBinopStructure_Lambda,
        InRangeImpl<i32>,
        __Cr_tuple_39ed7<i32>,
    >;

pub type MappedPrinter_Lambda_ArbitraryImpl_string_PrintCorpusValue_tuple_string_Lambda_507 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_507_31b85<
        ArbitraryJsonPrimitive_Lambda<string>,
        ArbitraryImpl_string,
        __Cr_tuple_39ed7<string>,
    >;

pub type MappedPrinter_Lambda_1552_PrintCorpusValue_c6f4_Lambda_507 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_507_45e11<
        ConstructorOf_SubType_ccc0_Lambda,
        VariantOfImpl_fd79,
        ArbitraryImpl_bool,
        OneOfImpl_bebd,
        tuple_d73d,
        __tuple_impl_5c39,
    >;

pub type MappedPrinter_Lambda_8b28_PrintCorpusValue_tuple_i32_i32_tuple_i32_Lambda_507 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_507_45e11<
        ConstructorOf_FuzzBinopOp_6c6f_Lambda,
        InRangeImpl<i32>,
        InRangeImpl<i32>,
        MapImpl_Lambda_InRangeImpl_i32,
        tuple_i32_i32_tuple_i32,
        __tuple_impl_ce5d,
    >;

pub type MappedPrinter_Lambda_ArbitraryImpl_bool_PrintCorpusValue_tuple_bool_Lambda_507 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_507_31b85<
        ArbitraryJsonPrimitive_Lambda<bool>,
        ArbitraryImpl_bool,
        __Cr_tuple_39ed7<bool>,
    >;

pub type MappedPrinter_Lambda_a1cf_PrintCorpusValue_tuple_array_i32_4_Lambda_507 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_507_31b85<
        ArbitrarySimd_Lambda_651,
        AggregateOfImpl_array_i32_4_0_8b08,
        tuple_array_i32_4,
    >;

pub type MappedPrinter_Lambda_ArbitraryImpl_f64_PrintCorpusValue_tuple_f64_Lambda_507 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_507_31b85<
        ArbitraryJsonPrimitive_Lambda<f64>,
        ArbitraryImpl_f64,
        __Cr_tuple_39ed7<f64>,
    >;

impl MappedPrinter_Lambda_ArbitraryImpl_bool_PrintCorpusValue_tuple_bool_Lambda_507 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_507_32e75(
        ret: *mut Value,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        ArbitraryJsonPrimitive_Lambda::<bool>::call_bool_ref(
            ret,
            (*(*this).this_).mapper,
            DomainBase_ArbitraryImpl_bool_bool::GetValue(
                __Cr_get_T_1094_2d401::<ArbitraryImpl_bool>((*(*this).this_).inner)
                    as *const DomainBase_ArbitraryImpl_bool_bool,
                *__Cr_get_T_1094_2d401::<bool>((*this).corpus_value),
            ),
        );
    }
}

impl MappedPrinter_Lambda_ArbitraryImpl_f64_PrintCorpusValue_tuple_f64_Lambda_507 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_507_a79ed(
        ret: *mut Value,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        ArbitraryJsonPrimitive_Lambda::<f64>::call(
            ret,
            (*(*this).this_).mapper,
            DomainBase_ArbitraryImpl_f64_f64::GetValue(
                __Cr_get_T_1094_2d401::<ArbitraryImpl_f64>((*(*this).this_).inner)
                    as *const DomainBase_ArbitraryImpl_f64_f64,
                *__Cr_get_T_1094_2d401::<f64>((*this).corpus_value),
            ),
        );
    }
}

impl MappedPrinter_Lambda_ArbitraryImpl_string_PrintCorpusValue_tuple_string_Lambda_507 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_507_caf77(
        ret: *mut Value,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, string);
            ArbitraryJsonPrimitive_Lambda::<string>::call_string_ref(ret, (*(*this).this_).mapper, {
                ContainerOfImplBase_80f1::GetValue_string_ref(
                    t_1.p(),
                    __Cr_get_T_1094_2d401::<ArbitraryImpl_string>((*(*this).this_).inner)
                        as *const ContainerOfImplBase_80f1,
                    __Cr_get_T_1094_2d401::<string>((*this).corpus_value),
                );
                t_1.live()
            });
        }
    }
}

impl MappedPrinter_Lambda_116f_PrintCorpusValue_tuple_variant_Flag_Flag_Lambda_507 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_507_f43ad(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> Flags<i32, i32> {
        ArbitraryFlags_Lambda_54::call_Flag(
            (*(*this).this_).mapper,
            OneOfImpl_9ab7::GetValue_variant_Flag_Flag_ref(
                __Cr_get_T_1094_2d401::<OneOfImpl_9ab7>((*(*this).this_).inner),
                __Cr_get_T_1094_2d401::<variant_ExitCodeT_SignalT>((*this).corpus_value),
            ),
        )
    }
}

impl internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_507_e1314 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_507_19015(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> u16 {
        ArbitraryBytes_Lambda::<u16>::local_call_i8_ref_const_1ec20(
            (*(*this).this_).mapper,
            DomainBase_InRangeImpl_i8_i8::GetValue(
                __Cr_get_T_1094_2d401::<InRangeImpl<i8>>((*(*this).this_).inner) as *const DomainBase_InRangeImpl_i8_i8,
                *__Cr_get_T_1094_2d401::<i8>((*this).corpus_value),
            ),
        )
    }
}

impl internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_507_c2072 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_507_3f24a(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> u8 {
        ArbitraryBytes_Lambda::<u8>::local_call_i8_ref_const_e8a33(
            (*(*this).this_).mapper,
            DomainBase_InRangeImpl_i8_i8::GetValue(
                __Cr_get_T_1094_2d401::<InRangeImpl<i8>>((*(*this).this_).inner) as *const DomainBase_InRangeImpl_i8_i8,
                *__Cr_get_T_1094_2d401::<i8>((*this).corpus_value),
            ),
        )
    }
}

impl MappedPrinter_Lambda_9663_PrintCorpusValue_25f3_Lambda_507 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_507_d15e1(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> u8 {
        ArbitraryBytes_Lambda::<u8>::local_call_i8_ref_const_e8a33(
            (*(*this).this_).mapper,
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8::GetValue_variant_i8_ElementOfImplCorpusType_ref(
                __Cr_get_T_1094_2d401::<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>((*(*this).this_).inner),
                __Cr_get_T_1094_2d401::<variant_i8_ElementOfImplCorpusType>((*this).corpus_value),
            ),
        )
    }
}

impl MappedPrinter_Lambda_c74d_PrintCorpusValue_24af_Lambda_507 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_507_d0f3a(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> u16 {
        ArbitraryBytes_Lambda::<u16>::local_call_i8_ref_const_1ec20(
            (*(*this).this_).mapper,
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8::GetValue_variant_i8_ElementOfImplCorpusType_ref(
                __Cr_get_T_1094_2d401::<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>((*(*this).this_).inner),
                __Cr_get_T_1094_2d401::<variant_i8_ElementOfImplCorpusType>((*this).corpus_value),
            ),
        )
    }
}

impl MappedPrinter_Lambda_ArbitraryImpl_u32_PrintCorpusValue_tuple_u32_Lambda_507 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_507_3aab4(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> Float32 {
        ArbitraryFloat32_Lambda_277::call(
            (*(*this).this_).mapper,
            DomainBase_ArbitraryImpl_u32_u32::GetValue(
                __Cr_get_T_1094_2d401::<ArbitraryImpl<u32>>((*(*this).this_).inner)
                    as *const DomainBase_ArbitraryImpl_u32_u32,
                *__Cr_get_T_1094_2d401::<u32>((*this).corpus_value),
            ),
        )
    }
}

impl MappedPrinter_Lambda_InRangeImpl_i32_PrintCorpusValue_tuple_i32_Lambda_507 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_507_3da55(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> bool {
        ArbitraryBinopStructure_Lambda::call(
            (*(*this).this_).mapper,
            DomainBase_InRangeImpl_i32_i32::GetValue(
                __Cr_get_T_1094_2d401::<InRangeImpl<i32>>((*(*this).this_).inner)
                    as *const DomainBase_InRangeImpl_i32_i32,
                *__Cr_get_T_1094_2d401::<i32>((*this).corpus_value),
            ),
        )
    }
}

impl MappedPrinter_Lambda_a1cf_PrintCorpusValue_tuple_array_i32_4_Lambda_507 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_507_84b24(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> Simd128 {
        ArbitrarySimd_Lambda_651::call(
            (*(*this).this_).mapper,
            AggregateOfImpl_array_i32_4_0_8b08::GetValue_array_i32_4_ref(
                __Cr_get_T_1094_2d401::<AggregateOfImpl_array_i32_4_0_8b08>((*(*this).this_).inner),
                *__Cr_get_T_1094_2d401::<__Cr_array_b7f31<i32, 4>>((*this).corpus_value),
            ),
        )
    }
}

impl MappedPrinter_Lambda_6af3_PrintCorpusValue_de7b_Lambda_507 {
    #[inline]
    pub unsafe fn call_ed9b(
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
        I_4: integral_constant<usize>,
        I_5: integral_constant<usize>,
        I_6: integral_constant<usize>,
        I_7: integral_constant<usize>,
        I_8: integral_constant<usize>,
        I_9: integral_constant<usize>,
        I_10: integral_constant<usize>,
        I_11: integral_constant<usize>,
        I_12: integral_constant<usize>,
        I_13: integral_constant<usize>,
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
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_507_58953(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> ValType {
        internal_no_adl_ConstructorOf_Lambda_1075_c851b::<AggregateOfImpl_NumType_1_7ad2>::call_NumType(
            (*(*this).this_).mapper,
            AggregateOfImpl_NumType_1_7ad2::GetValue_tuple_ElementOfImplCorpusType_ref(
                __Cr_get_T_1094_2d401::<AggregateOfImpl_NumType_1_7ad2>((*(*this).this_).inner),
                __Cr_get_T_1094_2d401::<__Cr_tuple_39ed7<usize>>((*this).corpus_value),
            ),
        )
    }
}

impl MappedPrinter_Lambda_8b28_PrintCorpusValue_tuple_i32_i32_tuple_i32_Lambda_507 {
    #[inline]
    pub unsafe fn call_6a82(
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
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
            MapImpl_Lambda_InRangeImpl_i32::GetValue_tuple_i32_ref(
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
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
    ) -> RefType {
        ConstructorOf_RefType_d3ff_Lambda::call_7cf8(
            (*(*this).this_).mapper,
            VariantOfImpl_53a7::GetValue_variant_ElementOfImplCorpusType_u32_ref(
                get_0_1319((*(*this).this_).inner),
                get_0_e12d((*this).corpus_value),
            ),
            ElementOfImpl_SharedFlag::internal_GetValue_ElementOfImplCorpusType_const_b261d(
                get_1_6275((*(*this).this_).inner),
                *get_1_f527((*this).corpus_value),
            ),
            ElementOfImpl::<Nullability, vector_Nullability>::internal_GetValue_ElementOfImplCorpusType_const_b261d(
                get_2_8a2d((*(*this).this_).inner),
                *get_2_b0b8((*this).corpus_value),
            ),
        )
    }
}

impl MappedPrinter_Lambda_1552_PrintCorpusValue_c6f4_Lambda_507 {
    #[inline]
    pub unsafe fn call_a8ff(
        ret: *mut SubType,
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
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
                &mut OneOfImpl_bebd::GetValue_variant_ElementOfImplCorpusType_u32_ref(
                    get_2_fa6f((*(*this).this_).inner),
                    get_2_9c2a((*this).corpus_value),
                ),
            );
        }
    }
}

impl MappedPrinter_Lambda_82ab_PrintCorpusValue_6e1b_Lambda_507 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_507_846ab(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> ValType {
        internal_no_adl_ConstructorOf_Lambda_1075_c851b::<VariantOfImpl_8c94>::call_variant_NumType_RefType(
            (*(*this).this_).mapper,
            &mut VariantOfImpl_8c94::GetValue(
                __Cr_get_T_1094_2d401::<VariantOfImpl_8c94>((*(*this).this_).inner),
                __Cr_get_T_1094_2d401::<variant_09ab>((*this).corpus_value),
            ),
        )
    }
}

impl MappedPrinter_fn_b300_PrintCorpusValue_6629_Lambda_507 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_507_babe4(
        ret: *mut Value,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, map_string_Value);
            rt::known(*(*(*this).this_).mapper)(ret, {
                ContainerOfImplBase_7ef9::GetValue_list_tuple_string_CopyableAny_ref(
                    t_1.p(),
                    __Cr_get_T_1094_2d401::<AssociativeContainerOfImpl_map_string_Value_0029>((*(*this).this_).inner)
                        as *const ContainerOfImplBase_7ef9,
                    __Cr_get_T_1094_2d401::<list_tuple_string_CopyableAny>((*this).corpus_value),
                );
                t_1.live()
            });
        }
    }
}

impl MappedPrinter_fn_e17f_PrintCorpusValue_tuple_list_CopyableAny_Lambda_507 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_507_1bed2(
        ret: *mut Value,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, __Cr_vector_Value_e452e);
            rt::known(*(*(*this).this_).mapper)(ret, {
                ContainerOfImplBase_69ee::internal_GetValue_list_CopyableAny_ref_const_06e35(
                    t_1.p(),
                    __Cr_get_T_1094_2d401::<SequenceContainerOfImpl_vector_Value_Domain_Value>((*(*this).this_).inner)
                        as *const ContainerOfImplBase_69ee,
                    __Cr_get_T_1094_2d401::<list_CopyableAny>((*this).corpus_value),
                );
                t_1.live()
            });
        }
    }
}

impl MappedPrinter_fn_Domain_Value_PrintCorpusValue_tuple_CopyableAny_Lambda_507 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_507_3d1b5(
        ret: *mut string,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, Value);
            rt::known(*(*(*this).this_).mapper)(ret, {
                Domain::<Value>::fuzztest_GetValue_CopyableAny_ref_const_9e2d5(
                    t_1.p(),
                    __Cr_get_T_1094_2d401::<Domain<Value>>((*(*this).this_).inner),
                    __Cr_get_T_1094_2d401::<CopyableAny>((*this).corpus_value),
                );
                t_1.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MappedPrinter_PrintCorpusValue_Lambda_537_489b9<Mapper, Inner0, CorpusT> {
    pub out: *mut FormatRawSink,
    pub this_: *const internal_MappedPrinter_895f1<Mapper, Inner0>,
    pub corpus_value: *const CorpusT,
    pub mode: *mut PrintMode,
}

pub type MappedPrinter_Lambda_c74d_PrintCorpusValue_24af_Lambda_537 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_537_489b9<
        ArbitraryBytes_Lambda<u16>,
        OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
        __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
    >;

pub type MappedPrinter_Lambda_9663_PrintCorpusValue_25f3_Lambda_537 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_537_489b9<
        ArbitraryBytes_Lambda<u8>,
        OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
        __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MappedPrinter_PrintCorpusValue_Lambda_537_9f063<Mapper, Inner0, Inner1, Inner2, CorpusT, T> {
    pub out: *mut FormatRawSink,
    pub this_: *const internal_MappedPrinter_39d97<Mapper, Inner0, Inner1, Inner2, T>,
    pub corpus_value: *const CorpusT,
    pub mode: *mut PrintMode,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2)>,
}

pub type MappedPrinter_Lambda_4ce7_PrintCorpusValue_ab1f_Lambda_537 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_537_9f063<
        ConstructorOf_RefType_d3ff_Lambda,
        VariantOfImpl_53a7,
        ElementOfImpl_SharedFlag,
        ElementOfImpl<Nullability, vector_Nullability>,
        tuple_7caf,
        __tuple_impl_69ad,
    >;

pub type MappedPrinter_Lambda_ArbitraryImpl_u32_PrintCorpusValue_tuple_u32_Lambda_537 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_537_489b9<
        ArbitraryFloat32_Lambda_277,
        ArbitraryImpl<u32>,
        __Cr_tuple_39ed7<u32>,
    >;

pub type MappedPrinter_Lambda_82ab_PrintCorpusValue_6e1b_Lambda_537 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_537_489b9<
        internal_no_adl_ConstructorOf_Lambda_1075_c851b<VariantOfImpl_8c94>,
        VariantOfImpl_8c94,
        __Cr_tuple_39ed7<variant_09ab>,
    >;

pub type internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_537_b63f7 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_537_489b9<
        ArbitraryBytes_Lambda<u8>,
        InRangeImpl<i8>,
        __Cr_tuple_39ed7<i8>,
    >;

pub type internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_537_126e1 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_537_489b9<
        ArbitraryBytes_Lambda<u16>,
        InRangeImpl<i8>,
        __Cr_tuple_39ed7<i8>,
    >;

pub type MappedPrinter_fn_Domain_Value_PrintCorpusValue_tuple_CopyableAny_Lambda_537 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_537_489b9<
        Option<unsafe fn(*mut string, *const Value)>,
        Domain<Value>,
        __Cr_tuple_39ed7<CopyableAny>,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_6af3_PrintCorpusValue_de7b_Lambda_537 {
    pub out: *mut FormatRawSink,
    pub this_: *const MappedPrinter_Lambda_6af3,
    pub corpus_value: *const tuple_cefd,
    pub mode: *mut PrintMode,
}

pub type MappedPrinter_fn_b300_PrintCorpusValue_6629_Lambda_537 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_537_489b9<
        Option<unsafe fn(*mut Value, *const map_string_Value)>,
        AssociativeContainerOfImpl_map_string_Value_0029,
        __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    >;

pub type MappedPrinter_Lambda_83de_PrintCorpusValue_5263_Lambda_537 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_537_489b9<
        internal_no_adl_ConstructorOf_Lambda_1075_c851b<AggregateOfImpl_NumType_1_7ad2>,
        AggregateOfImpl_NumType_1_7ad2,
        __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>,
    >;

pub type MappedPrinter_Lambda_116f_PrintCorpusValue_tuple_variant_Flag_Flag_Lambda_537 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_537_489b9<
        ArbitraryFlags_Lambda_54,
        OneOfImpl_9ab7,
        __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>,
    >;

pub type MappedPrinter_fn_e17f_PrintCorpusValue_tuple_list_CopyableAny_Lambda_537 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_537_489b9<
        Option<unsafe fn(*mut Value, *const __Cr_vector_Value_e452e)>,
        SequenceContainerOfImpl_vector_Value_Domain_Value,
        __Cr_tuple_39ed7<list_CopyableAny>,
    >;

pub type MappedPrinter_Lambda_InRangeImpl_i32_PrintCorpusValue_tuple_i32_Lambda_537 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_537_489b9<
        ArbitraryBinopStructure_Lambda,
        InRangeImpl<i32>,
        __Cr_tuple_39ed7<i32>,
    >;

pub type MappedPrinter_Lambda_ArbitraryImpl_string_PrintCorpusValue_tuple_string_Lambda_537 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_537_489b9<
        ArbitraryJsonPrimitive_Lambda<string>,
        ArbitraryImpl_string,
        __Cr_tuple_39ed7<string>,
    >;

pub type MappedPrinter_Lambda_1552_PrintCorpusValue_c6f4_Lambda_537 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_537_9f063<
        ConstructorOf_SubType_ccc0_Lambda,
        VariantOfImpl_fd79,
        ArbitraryImpl_bool,
        OneOfImpl_bebd,
        tuple_d73d,
        __tuple_impl_5c39,
    >;

pub type MappedPrinter_Lambda_8b28_PrintCorpusValue_tuple_i32_i32_tuple_i32_Lambda_537 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_537_9f063<
        ConstructorOf_FuzzBinopOp_6c6f_Lambda,
        InRangeImpl<i32>,
        InRangeImpl<i32>,
        MapImpl_Lambda_InRangeImpl_i32,
        tuple_i32_i32_tuple_i32,
        __tuple_impl_ce5d,
    >;

pub type MappedPrinter_Lambda_ArbitraryImpl_bool_PrintCorpusValue_tuple_bool_Lambda_537 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_537_489b9<
        ArbitraryJsonPrimitive_Lambda<bool>,
        ArbitraryImpl_bool,
        __Cr_tuple_39ed7<bool>,
    >;

pub type MappedPrinter_Lambda_a1cf_PrintCorpusValue_tuple_array_i32_4_Lambda_537 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_537_489b9<
        ArbitrarySimd_Lambda_651,
        AggregateOfImpl_array_i32_4_0_8b08,
        tuple_array_i32_4,
    >;

pub type MappedPrinter_Lambda_ArbitraryImpl_f64_PrintCorpusValue_tuple_f64_Lambda_537 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_537_489b9<
        ArbitraryJsonPrimitive_Lambda<f64>,
        ArbitraryImpl_f64,
        __Cr_tuple_39ed7<f64>,
    >;

impl MappedPrinter_Lambda_ArbitraryImpl_bool_PrintCorpusValue_tuple_bool_Lambda_537 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_537_af545(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_ArbitraryImpl_bool(
            __Cr_get_T_1094_2d401::<ArbitraryImpl_bool>((*(*this).this_).inner),
            *__Cr_get_T_1094_2d401::<bool>((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinter_Lambda_ArbitraryImpl_f64_PrintCorpusValue_tuple_f64_Lambda_537 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_537_7e078(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_ArbitraryImpl_f64(
            __Cr_get_T_1094_2d401::<ArbitraryImpl_f64>((*(*this).this_).inner),
            *__Cr_get_T_1094_2d401::<f64>((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinter_Lambda_ArbitraryImpl_string_PrintCorpusValue_tuple_string_Lambda_537 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_537_13d2f(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue::<ArbitraryImpl_string, ArbitraryImpl<i8>>(
            __Cr_get_T_1094_2d401::<ArbitraryImpl_string>((*(*this).this_).inner),
            __Cr_get_T_1094_2d401::<string>((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinter_Lambda_116f_PrintCorpusValue_tuple_variant_Flag_Flag_Lambda_537 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_537_e1e4e(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_6e67(
            __Cr_get_T_1094_2d401::<OneOfImpl_9ab7>((*(*this).this_).inner),
            __Cr_get_T_1094_2d401::<variant_ExitCodeT_SignalT>((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl<T: Copy>
    internal_MappedPrinter_PrintCorpusValue_Lambda_537_489b9<
        ArbitraryBytes_Lambda<T>,
        InRangeImpl<i8>,
        __Cr_tuple_39ed7<i8>,
    >
{
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_const_537_34d03(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_InRangeImpl_i8(
            __Cr_get_T_1094_2d401::<InRangeImpl<i8>>((*(*this).this_).inner),
            *__Cr_get_T_1094_2d401::<i8>((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl<T: Copy>
    internal_MappedPrinter_PrintCorpusValue_Lambda_537_489b9<
        ArbitraryBytes_Lambda<T>,
        OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
        __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
    >
{
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_const_537_1d8e9(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_461f(
            __Cr_get_T_1094_2d401::<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>((*(*this).this_).inner),
            __Cr_get_T_1094_2d401::<variant_i8_ElementOfImplCorpusType>((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinter_Lambda_ArbitraryImpl_u32_PrintCorpusValue_tuple_u32_Lambda_537 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_537_7c123(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_ArbitraryImpl_u32(
            __Cr_get_T_1094_2d401::<ArbitraryImpl<u32>>((*(*this).this_).inner),
            *__Cr_get_T_1094_2d401::<u32>((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinter_Lambda_InRangeImpl_i32_PrintCorpusValue_tuple_i32_Lambda_537 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_537_fefd2(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_InRangeImpl_i32(
            __Cr_get_T_1094_2d401::<InRangeImpl<i32>>((*(*this).this_).inner),
            *__Cr_get_T_1094_2d401::<i32>((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinter_Lambda_a1cf_PrintCorpusValue_tuple_array_i32_4_Lambda_537 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_537_2e206(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_1277(
            __Cr_get_T_1094_2d401::<AggregateOfImpl_array_i32_4_0_8b08>((*(*this).this_).inner),
            __Cr_get_T_1094_2d401::<__Cr_array_b7f31<i32, 4>>((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinter_Lambda_6af3_PrintCorpusValue_de7b_Lambda_537 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant<usize>) {
        if I.to_usize::<0>() != 0 {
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
    pub unsafe fn call_integral_constant_usize_10(this: *const Self, I: integral_constant<usize>) {
        if I.to_usize::<10>() != 0 {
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
    pub unsafe fn call_integral_constant_usize_11(this: *const Self, I: integral_constant<usize>) {
        if I.to_usize::<11>() != 0 {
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
    pub unsafe fn call_integral_constant_usize_12(this: *const Self, I: integral_constant<usize>) {
        if I.to_usize::<12>() != 0 {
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
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant<usize>) {
        if I.to_usize::<1>() != 0 {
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
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant<usize>) {
        if I.to_usize::<2>() != 0 {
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
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant<usize>) {
        if I.to_usize::<3>() != 0 {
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
    pub unsafe fn call_integral_constant_usize_4(this: *const Self, I: integral_constant<usize>) {
        if I.to_usize::<4>() != 0 {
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
    pub unsafe fn call_integral_constant_usize_5(this: *const Self, I: integral_constant<usize>) {
        if I.to_usize::<5>() != 0 {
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
    pub unsafe fn call_integral_constant_usize_6(this: *const Self, I: integral_constant<usize>) {
        if I.to_usize::<6>() != 0 {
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
    pub unsafe fn call_integral_constant_usize_7(this: *const Self, I: integral_constant<usize>) {
        if I.to_usize::<7>() != 0 {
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
    pub unsafe fn call_integral_constant_usize_8(this: *const Self, I: integral_constant<usize>) {
        if I.to_usize::<8>() != 0 {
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
    pub unsafe fn call_integral_constant_usize_9(this: *const Self, I: integral_constant<usize>) {
        if I.to_usize::<9>() != 0 {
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
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_537_6cdf6(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_9354(
            __Cr_get_T_1094_2d401::<AggregateOfImpl_NumType_1_7ad2>((*(*this).this_).inner),
            __Cr_get_T_1094_2d401::<__Cr_tuple_39ed7<usize>>((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinter_Lambda_8b28_PrintCorpusValue_tuple_i32_i32_tuple_i32_Lambda_537 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_537_6d0f4(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() != 0 {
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
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_537_36153(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<1>() != 0 {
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
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_537_c0d8a(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<2>() != 0 {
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
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_537_42ebd(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() != 0 {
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
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_537_33ec4(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<1>() != 0 {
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
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_537_fc62e(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<2>() != 0 {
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
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_537_8229b(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() != 0 {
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
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_537_323de(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<1>() != 0 {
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
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_537_82a77(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<2>() != 0 {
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
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_537_3e029(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_6041(
            __Cr_get_T_1094_2d401::<VariantOfImpl_8c94>((*(*this).this_).inner),
            __Cr_get_T_1094_2d401::<variant_09ab>((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinter_fn_b300_PrintCorpusValue_6629_Lambda_537 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_537_39552(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_ba5f(
            __Cr_get_T_1094_2d401::<AssociativeContainerOfImpl_map_string_Value_0029>((*(*this).this_).inner),
            __Cr_get_T_1094_2d401::<list_tuple_string_CopyableAny>((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinter_fn_e17f_PrintCorpusValue_tuple_list_CopyableAny_Lambda_537 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_537_47d83(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        PrintValue_list_CopyableAny_ref::<Value>(
            __Cr_get_T_1094_2d401::<SequenceContainerOfImpl_vector_Value_Domain_Value>((*(*this).this_).inner),
            __Cr_get_T_1094_2d401::<list_CopyableAny>((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinter_fn_Domain_Value_PrintCorpusValue_tuple_CopyableAny_Lambda_537 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_537_3dd52(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() != 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_d1903::<Value>(
            __Cr_get_T_1094_2d401::<Domain<Value>>((*(*this).this_).inner),
            __Cr_get_T_1094_2d401::<CopyableAny>((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MappedPrinter_PrintCorpusValue_Lambda_542_d8b7f<Mapper, Inner0, CorpusT> {
    pub print_one: *const internal_MappedPrinter_PrintCorpusValue_Lambda_537_489b9<Mapper, Inner0, CorpusT>,
}

pub type internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_542_ecf74 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_542_d8b7f<
        ArbitraryBytes_Lambda<u8>,
        InRangeImpl<i8>,
        __Cr_tuple_39ed7<i8>,
    >;

pub type MappedPrinter_fn_b300_PrintCorpusValue_6629_Lambda_542 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_542_d8b7f<
        Option<unsafe fn(*mut Value, *const map_string_Value)>,
        AssociativeContainerOfImpl_map_string_Value_0029,
        __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MappedPrinter_PrintCorpusValue_Lambda_542_f838d<Mapper, Inner0, Inner1, Inner2, CorpusT, T> {
    pub print_one:
        *const internal_MappedPrinter_PrintCorpusValue_Lambda_537_9f063<Mapper, Inner0, Inner1, Inner2, CorpusT, T>,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2)>,
}

pub type MappedPrinter_Lambda_8b28_PrintCorpusValue_tuple_i32_i32_tuple_i32_Lambda_542 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_542_f838d<
        ConstructorOf_FuzzBinopOp_6c6f_Lambda,
        InRangeImpl<i32>,
        InRangeImpl<i32>,
        MapImpl_Lambda_InRangeImpl_i32,
        tuple_i32_i32_tuple_i32,
        __tuple_impl_ce5d,
    >;

pub type MappedPrinter_Lambda_ArbitraryImpl_bool_PrintCorpusValue_tuple_bool_Lambda_542 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_542_d8b7f<
        ArbitraryJsonPrimitive_Lambda<bool>,
        ArbitraryImpl_bool,
        __Cr_tuple_39ed7<bool>,
    >;

pub type MappedPrinter_Lambda_ArbitraryImpl_string_PrintCorpusValue_tuple_string_Lambda_542 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_542_d8b7f<
        ArbitraryJsonPrimitive_Lambda<string>,
        ArbitraryImpl_string,
        __Cr_tuple_39ed7<string>,
    >;

pub type MappedPrinter_Lambda_82ab_PrintCorpusValue_6e1b_Lambda_542 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_542_d8b7f<
        internal_no_adl_ConstructorOf_Lambda_1075_c851b<VariantOfImpl_8c94>,
        VariantOfImpl_8c94,
        __Cr_tuple_39ed7<variant_09ab>,
    >;

pub type MappedPrinter_Lambda_ArbitraryImpl_f64_PrintCorpusValue_tuple_f64_Lambda_542 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_542_d8b7f<
        ArbitraryJsonPrimitive_Lambda<f64>,
        ArbitraryImpl_f64,
        __Cr_tuple_39ed7<f64>,
    >;

pub type MappedPrinter_fn_e17f_PrintCorpusValue_tuple_list_CopyableAny_Lambda_542 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_542_d8b7f<
        Option<unsafe fn(*mut Value, *const __Cr_vector_Value_e452e)>,
        SequenceContainerOfImpl_vector_Value_Domain_Value,
        __Cr_tuple_39ed7<list_CopyableAny>,
    >;

pub type MappedPrinter_Lambda_116f_PrintCorpusValue_tuple_variant_Flag_Flag_Lambda_542 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_542_d8b7f<
        ArbitraryFlags_Lambda_54,
        OneOfImpl_9ab7,
        __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>,
    >;

pub type MappedPrinter_Lambda_InRangeImpl_i32_PrintCorpusValue_tuple_i32_Lambda_542 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_542_d8b7f<
        ArbitraryBinopStructure_Lambda,
        InRangeImpl<i32>,
        __Cr_tuple_39ed7<i32>,
    >;

pub type MappedPrinter_Lambda_9663_PrintCorpusValue_25f3_Lambda_542 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_542_d8b7f<
        ArbitraryBytes_Lambda<u8>,
        OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
        __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
    >;

pub type MappedPrinter_Lambda_4ce7_PrintCorpusValue_ab1f_Lambda_542 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_542_f838d<
        ConstructorOf_RefType_d3ff_Lambda,
        VariantOfImpl_53a7,
        ElementOfImpl_SharedFlag,
        ElementOfImpl<Nullability, vector_Nullability>,
        tuple_7caf,
        __tuple_impl_69ad,
    >;

pub type internal_MappedPrinter_Lambda_InRangeImpl_i8_PrintCorpusValue_tuple_i8_Lambda_542_5a032 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_542_d8b7f<
        ArbitraryBytes_Lambda<u16>,
        InRangeImpl<i8>,
        __Cr_tuple_39ed7<i8>,
    >;

pub type MappedPrinter_Lambda_a1cf_PrintCorpusValue_tuple_array_i32_4_Lambda_542 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_542_d8b7f<
        ArbitrarySimd_Lambda_651,
        AggregateOfImpl_array_i32_4_0_8b08,
        tuple_array_i32_4,
    >;

pub type MappedPrinter_Lambda_83de_PrintCorpusValue_5263_Lambda_542 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_542_d8b7f<
        internal_no_adl_ConstructorOf_Lambda_1075_c851b<AggregateOfImpl_NumType_1_7ad2>,
        AggregateOfImpl_NumType_1_7ad2,
        __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>,
    >;

pub type MappedPrinter_Lambda_ArbitraryImpl_u32_PrintCorpusValue_tuple_u32_Lambda_542 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_542_d8b7f<
        ArbitraryFloat32_Lambda_277,
        ArbitraryImpl<u32>,
        __Cr_tuple_39ed7<u32>,
    >;

pub type MappedPrinter_Lambda_c74d_PrintCorpusValue_24af_Lambda_542 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_542_d8b7f<
        ArbitraryBytes_Lambda<u16>,
        OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
        __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
    >;

pub type MappedPrinter_Lambda_1552_PrintCorpusValue_c6f4_Lambda_542 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_542_f838d<
        ConstructorOf_SubType_ccc0_Lambda,
        VariantOfImpl_fd79,
        ArbitraryImpl_bool,
        OneOfImpl_bebd,
        tuple_d73d,
        __tuple_impl_5c39,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter_Lambda_6af3_PrintCorpusValue_de7b_Lambda_542 {
    pub print_one: *const MappedPrinter_Lambda_6af3_PrintCorpusValue_de7b_Lambda_537,
}

pub type MappedPrinter_fn_Domain_Value_PrintCorpusValue_tuple_CopyableAny_Lambda_542 =
    internal_MappedPrinter_PrintCorpusValue_Lambda_542_d8b7f<
        Option<unsafe fn(*mut string, *const Value)>,
        Domain<Value>,
        __Cr_tuple_39ed7<CopyableAny>,
    >;

impl MappedPrinter_Lambda_ArbitraryImpl_bool_PrintCorpusValue_tuple_bool_Lambda_542 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_542_4d8cc(
        this: *const Self,
        Is: integral_constant<usize>,
    ) {
        MappedPrinter_Lambda_ArbitraryImpl_bool_PrintCorpusValue_tuple_bool_Lambda_537::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_537_af545((*this).print_one, Is);
    }
}

impl MappedPrinter_Lambda_ArbitraryImpl_f64_PrintCorpusValue_tuple_f64_Lambda_542 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_542_515fc(
        this: *const Self,
        Is: integral_constant<usize>,
    ) {
        MappedPrinter_Lambda_ArbitraryImpl_f64_PrintCorpusValue_tuple_f64_Lambda_537::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_537_7e078((*this).print_one, Is);
    }
}

impl MappedPrinter_Lambda_ArbitraryImpl_string_PrintCorpusValue_tuple_string_Lambda_542 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_542_6dd9c(
        this: *const Self,
        Is: integral_constant<usize>,
    ) {
        MappedPrinter_Lambda_ArbitraryImpl_string_PrintCorpusValue_tuple_string_Lambda_537::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_537_13d2f((*this).print_one, Is);
    }
}

impl MappedPrinter_Lambda_116f_PrintCorpusValue_tuple_variant_Flag_Flag_Lambda_542 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_542_1ed7d(
        this: *const Self,
        Is: integral_constant<usize>,
    ) {
        MappedPrinter_Lambda_116f_PrintCorpusValue_tuple_variant_Flag_Flag_Lambda_537::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_537_e1e4e((*this).print_one, Is);
    }
}

impl<T: Copy>
    internal_MappedPrinter_PrintCorpusValue_Lambda_542_d8b7f<
        ArbitraryBytes_Lambda<T>,
        InRangeImpl<i8>,
        __Cr_tuple_39ed7<i8>,
    >
{
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_const_542_57cd5(
        this: *const Self,
        Is: integral_constant<usize>,
    ) {
        internal_MappedPrinter_PrintCorpusValue_Lambda_537_489b9::<
            ArbitraryBytes_Lambda<T>,
            InRangeImpl<i8>,
            __Cr_tuple_39ed7<i8>,
        >::internal_call_integral_constant_usize_0_const_537_34d03((*this).print_one, Is);
    }
}

impl<T: Copy>
    internal_MappedPrinter_PrintCorpusValue_Lambda_542_d8b7f<
        ArbitraryBytes_Lambda<T>,
        OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
        __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
    >
{
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_const_542_905b3(
        this: *const Self,
        Is: integral_constant<usize>,
    ) {
        internal_MappedPrinter_PrintCorpusValue_Lambda_537_489b9::<
            ArbitraryBytes_Lambda<T>,
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
            __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
        >::internal_call_integral_constant_usize_0_const_537_1d8e9((*this).print_one, Is);
    }
}

impl MappedPrinter_Lambda_ArbitraryImpl_u32_PrintCorpusValue_tuple_u32_Lambda_542 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_542_56404(
        this: *const Self,
        Is: integral_constant<usize>,
    ) {
        MappedPrinter_Lambda_ArbitraryImpl_u32_PrintCorpusValue_tuple_u32_Lambda_537::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_537_7c123((*this).print_one, Is);
    }
}

impl MappedPrinter_Lambda_InRangeImpl_i32_PrintCorpusValue_tuple_i32_Lambda_542 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_542_7f968(
        this: *const Self,
        Is: integral_constant<usize>,
    ) {
        MappedPrinter_Lambda_InRangeImpl_i32_PrintCorpusValue_tuple_i32_Lambda_537::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_537_fefd2((*this).print_one, Is);
    }
}

impl MappedPrinter_Lambda_a1cf_PrintCorpusValue_tuple_array_i32_4_Lambda_542 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_542_97da3(
        this: *const Self,
        Is: integral_constant<usize>,
    ) {
        MappedPrinter_Lambda_a1cf_PrintCorpusValue_tuple_array_i32_4_Lambda_537::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_537_2e206((*this).print_one, Is);
    }
}

impl MappedPrinter_Lambda_6af3_PrintCorpusValue_de7b_Lambda_542 {
    #[inline]
    pub unsafe fn call_27f6(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
        Is_4: integral_constant<usize>,
        Is_5: integral_constant<usize>,
        Is_6: integral_constant<usize>,
        Is_7: integral_constant<usize>,
        Is_8: integral_constant<usize>,
        Is_9: integral_constant<usize>,
        Is_10: integral_constant<usize>,
        Is_11: integral_constant<usize>,
        Is_12: integral_constant<usize>,
        Is_13: integral_constant<usize>,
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
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_542_9d48c(
        this: *const Self,
        Is: integral_constant<usize>,
    ) {
        MappedPrinter_Lambda_83de_PrintCorpusValue_5263_Lambda_537::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_537_6cdf6((*this).print_one, Is);
    }
}

impl MappedPrinter_Lambda_8b28_PrintCorpusValue_tuple_i32_i32_tuple_i32_Lambda_542 {
    #[inline]
    pub unsafe fn call_9f7a(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
    ) {
        MappedPrinter_Lambda_8b28_PrintCorpusValue_tuple_i32_i32_tuple_i32_Lambda_537::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_537_6d0f4((*this).print_one, Is);
        MappedPrinter_Lambda_8b28_PrintCorpusValue_tuple_i32_i32_tuple_i32_Lambda_537::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_537_36153((*this).print_one, Is_2);
        MappedPrinter_Lambda_8b28_PrintCorpusValue_tuple_i32_i32_tuple_i32_Lambda_537::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_537_c0d8a((*this).print_one, Is_3);
    }
}

impl MappedPrinter_Lambda_4ce7_PrintCorpusValue_ab1f_Lambda_542 {
    #[inline]
    pub unsafe fn call_25ae(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
    ) {
        MappedPrinter_Lambda_4ce7_PrintCorpusValue_ab1f_Lambda_537::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_537_42ebd((*this).print_one, Is);
        MappedPrinter_Lambda_4ce7_PrintCorpusValue_ab1f_Lambda_537::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_537_33ec4((*this).print_one, Is_2);
        MappedPrinter_Lambda_4ce7_PrintCorpusValue_ab1f_Lambda_537::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_537_fc62e((*this).print_one, Is_3);
    }
}

impl MappedPrinter_Lambda_1552_PrintCorpusValue_c6f4_Lambda_542 {
    #[inline]
    pub unsafe fn call_f6fd(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
    ) {
        MappedPrinter_Lambda_1552_PrintCorpusValue_c6f4_Lambda_537::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_537_8229b((*this).print_one, Is);
        MappedPrinter_Lambda_1552_PrintCorpusValue_c6f4_Lambda_537::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_537_323de((*this).print_one, Is_2);
        MappedPrinter_Lambda_1552_PrintCorpusValue_c6f4_Lambda_537::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_537_82a77((*this).print_one, Is_3);
    }
}

impl MappedPrinter_Lambda_82ab_PrintCorpusValue_6e1b_Lambda_542 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_542_650b5(
        this: *const Self,
        Is: integral_constant<usize>,
    ) {
        MappedPrinter_Lambda_82ab_PrintCorpusValue_6e1b_Lambda_537::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_537_3e029((*this).print_one, Is);
    }
}

impl MappedPrinter_fn_b300_PrintCorpusValue_6629_Lambda_542 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_542_91e9a(
        this: *const Self,
        Is: integral_constant<usize>,
    ) {
        MappedPrinter_fn_b300_PrintCorpusValue_6629_Lambda_537::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_537_39552((*this).print_one, Is);
    }
}

impl MappedPrinter_fn_e17f_PrintCorpusValue_tuple_list_CopyableAny_Lambda_542 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_542_00911(
        this: *const Self,
        Is: integral_constant<usize>,
    ) {
        MappedPrinter_fn_e17f_PrintCorpusValue_tuple_list_CopyableAny_Lambda_537::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_537_47d83((*this).print_one, Is);
    }
}

impl MappedPrinter_fn_Domain_Value_PrintCorpusValue_tuple_CopyableAny_Lambda_542 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_542_c14cb(
        this: *const Self,
        Is: integral_constant<usize>,
    ) {
        MappedPrinter_fn_Domain_Value_PrintCorpusValue_tuple_CopyableAny_Lambda_537::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_537_3dd52((*this).print_one, Is);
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
        v: *const __Cr_array_b7f31<i32, 4>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_array_i32_4_4(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_array_i32_4_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_array_i32_4(),
        );
        internal_ApplyIndex_4_Lambda_Lambda_54_e0569(
            AutodetectAggregatePrinter_PrintUserValue_array_i32_4_Lambda_618 {
                print_one: &raw const print_one,
                _of: std::marker::PhantomData,
            },
        );
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_array_u8_16(
        this: *mut Self,
        v: *const __Cr_array_b7f31<u8, 16>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_array_u8_16_16(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_array_u8_16(),
        );
        internal_ApplyIndex_16_Lambda_Lambda_54_f3a97(
            AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_618 {
                print_one: &raw const print_one,
                _of: std::marker::PhantomData,
            },
        );
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_array_Simd128_2(
        this: *mut Self,
        v: *const __Cr_array_b7f31<Simd128, 2>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_array_Simd128_2_2(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_array_Simd128_2_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_array_Simd128_2(),
        );
        internal_ApplyIndex_2_Lambda_Lambda_54_5b1f1(
            AutodetectAggregatePrinter_PrintUserValue_array_Simd128_2_Lambda_618 {
                print_one: &raw const print_one,
                _of: std::marker::PhantomData,
            },
        );
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_array_Simd128_3(
        this: *mut Self,
        v: *const __Cr_array_b7f31<Simd128, 3>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_array_Simd128_3_3(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_array_Simd128_3_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_array_Simd128_3(),
        );
        internal_ApplyIndex_3_Lambda_Lambda_54_b82a9(
            AutodetectAggregatePrinter_PrintUserValue_array_Simd128_3_Lambda_618 {
                print_one: &raw const print_one,
                _of: std::marker::PhantomData,
            },
        );
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_array_Simd128_4(
        this: *mut Self,
        v: *const __Cr_array_b7f31<Simd128, 4>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_array_Simd128_4_4(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_array_Simd128_4_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_array_Simd128_4(),
        );
        internal_ApplyIndex_4_Lambda_Lambda_54_2b483(
            AutodetectAggregatePrinter_PrintUserValue_array_Simd128_4_Lambda_618 {
                print_one: &raw const print_one,
                _of: std::marker::PhantomData,
            },
        );
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_pair_string_Value(
        this: *mut Self,
        v: *const pair<string, Value>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate_const_pair_string_Value_2(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_pair_string_Value_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_pair_string_Value(),
        );
        internal_ApplyIndex_2_Lambda_Lambda_54_f4c3e(
            AutodetectAggregatePrinter_PrintUserValue_pair_string_Value_Lambda_618 {
                print_one: &raw const print_one,
                _of: std::marker::PhantomData,
            },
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
        let print_one = AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<
            tuple_i32_i32_vector_u8_bool,
            tuple_i32_ref_i32_ref_a331,
        > {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_tuple_i32_i32_vector_u8_bool(),
        );
        internal_ApplyIndex_4_Lambda_Lambda_54_9ec5d(AutodetectAggregatePrinter_PrintUserValue_Lambda_618::<
            tuple_i32_i32_vector_u8_bool,
            tuple_i32_ref_i32_ref_a331,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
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
        let print_one = AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<
            tuple_i32_i32_vector_u8,
            __Cr_tuple_i32_ref_i32_ref_vector_u8_ref_78261,
        > {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_tuple_i32_i32_vector_u8(),
        );
        internal_ApplyIndex_3_Lambda_Lambda_54_4d24e(AutodetectAggregatePrinter_PrintUserValue_Lambda_618::<
            tuple_i32_i32_vector_u8,
            __Cr_tuple_i32_ref_i32_ref_vector_u8_ref_78261,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_tuple_i32(
        this: *mut Self,
        v: *const __Cr_tuple_39ed7<i32>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate::<i32>(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_tuple_i32_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_tuple_i32(),
        );
        internal_ApplyIndex_1_Lambda_Lambda_54_40e7c(AutodetectAggregatePrinter_PrintUserValue_tuple_i32_Lambda_618 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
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
        let print_one = AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_array_Simd128_4_a123, tuple_cdce> {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_3dd4(),
        );
        internal_ApplyIndex_4_Lambda_Lambda_54_2acd1(AutodetectAggregatePrinter_PrintUserValue_Lambda_618::<
            tuple_array_Simd128_4_a123,
            tuple_cdce,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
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
        let print_one = AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<
            tuple_set_i32_set_i32,
            tuple_set_i32_ref_set_i32_ref,
        > {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_tuple_set_i32_set_i32(),
        );
        internal_ApplyIndex_2_Lambda_Lambda_54_914bf(AutodetectAggregatePrinter_PrintUserValue_Lambda_618::<
            tuple_set_i32_set_i32,
            tuple_set_i32_ref_set_i32_ref,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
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
        let print_one = AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<
            tuple_string_string,
            __Cr_tuple_string_ref_string_ref_63dea,
        > {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_tuple_string_string(),
        );
        internal_ApplyIndex_2_Lambda_Lambda_54_79b65(AutodetectAggregatePrinter_PrintUserValue_Lambda_618::<
            tuple_string_string,
            __Cr_tuple_string_ref_string_ref_63dea,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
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
        let print_one = AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<
            tuple_string_Flags_vector_u8,
            tuple_string_ref_85d2,
        > {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_tuple_string_Flags_vector_u8(),
        );
        internal_ApplyIndex_3_Lambda_Lambda_54_e573a(AutodetectAggregatePrinter_PrintUserValue_Lambda_618::<
            tuple_string_Flags_vector_u8,
            tuple_string_ref_85d2,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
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
        let print_one = AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<
            tuple_string_Flags_vector_u16,
            tuple_string_ref_4e6b,
        > {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_tuple_string_Flags_vector_u16(),
        );
        internal_ApplyIndex_3_Lambda_Lambda_54_b3777(AutodetectAggregatePrinter_PrintUserValue_Lambda_618::<
            tuple_string_Flags_vector_u16,
            tuple_string_ref_4e6b,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_tuple_string(
        this: *mut Self,
        v: *const __Cr_tuple_39ed7<string>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate::<string>(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_tuple_string_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_tuple_string(),
        );
        internal_ApplyIndex_1_Lambda_Lambda_54_d12f2(
            AutodetectAggregatePrinter_PrintUserValue_tuple_string_Lambda_618 {
                print_one: &raw const print_one,
                _of: std::marker::PhantomData,
            },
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
        let print_one = AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<
            tuple_vector_i32_i32,
            __Cr_tuple_vector_i32_ref_i32_ref_ba3ab,
        > {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_tuple_vector_i32_i32(),
        );
        internal_ApplyIndex_2_Lambda_Lambda_54_86235(AutodetectAggregatePrinter_PrintUserValue_Lambda_618::<
            tuple_vector_i32_i32,
            __Cr_tuple_vector_i32_ref_i32_ref_ba3ab,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_tuple_vector_Module(
        this: *mut Self,
        v: *const __Cr_tuple_39ed7<vector_Module>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate::<vector_Module>(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_tuple_vector_Module_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_tuple_vector_Module(),
        );
        internal_ApplyIndex_Lambda_54_a5151::<__Cr_tuple_39ed7<vector_Module>, Module>(
            AutodetectAggregatePrinter_PrintUserValue_tuple_vector_Module_Lambda_618 {
                print_one: &raw const print_one,
                _of: std::marker::PhantomData,
            },
        );
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn PrintUserValue_tuple_ModuleGraphSpec(
        this: *mut Self,
        v: *const __Cr_tuple_39ed7<ModuleGraphSpec>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = DetectBindAggregate::<ModuleGraphSpec>(v);
        let print_one = AutodetectAggregatePrinter_PrintUserValue_tuple_ModuleGraphSpec_Lambda_610 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_tuple_ModuleGraphSpec(),
        );
        internal_ApplyIndex_1_Lambda_Lambda_54_954e0(
            AutodetectAggregatePrinter_PrintUserValue_tuple_ModuleGraphSpec_Lambda_618 {
                print_one: &raw const print_one,
                _of: std::marker::PhantomData,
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
        let print_one =
            AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_7741, tuple_WasmOpcode_ref_8bdb> {
                out: &raw mut out,
                bound: &raw mut bound,
                mode: &raw mut mode,
                _of: std::marker::PhantomData,
            };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_9142(),
        );
        internal_ApplyIndex_4_Lambda_Lambda_54_6046e(AutodetectAggregatePrinter_PrintUserValue_Lambda_618::<
            tuple_WasmOpcode_7741,
            tuple_WasmOpcode_ref_8bdb,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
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
        let print_one = AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<
            tuple_WasmOpcode_Float32_Float32,
            tuple_WasmOpcode_ref_b009,
        > {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_tuple_WasmOpcode_Float32_Float32(),
        );
        internal_ApplyIndex_3_Lambda_Lambda_54_11796(AutodetectAggregatePrinter_PrintUserValue_Lambda_618::<
            tuple_WasmOpcode_Float32_Float32,
            tuple_WasmOpcode_ref_b009,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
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
        let print_one = AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<
            tuple_WasmOpcode_Float32,
            tuple_WasmOpcode_ref_Float32_ref,
        > {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_tuple_WasmOpcode_Float32(),
        );
        internal_ApplyIndex_2_Lambda_Lambda_54_235c1(AutodetectAggregatePrinter_PrintUserValue_Lambda_618::<
            tuple_WasmOpcode_Float32,
            tuple_WasmOpcode_ref_Float32_ref,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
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
        let print_one =
            AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_ca5a, tuple_WasmOpcode_ref_f45b> {
                out: &raw mut out,
                bound: &raw mut bound,
                mode: &raw mut mode,
                _of: std::marker::PhantomData,
            };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_b5d2(),
        );
        internal_ApplyIndex_4_Lambda_Lambda_54_41f18(AutodetectAggregatePrinter_PrintUserValue_Lambda_618::<
            tuple_WasmOpcode_ca5a,
            tuple_WasmOpcode_ref_f45b,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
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
        let print_one =
            AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_913c, tuple_WasmOpcode_ref_eda1> {
                out: &raw mut out,
                bound: &raw mut bound,
                mode: &raw mut mode,
                _of: std::marker::PhantomData,
            };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_6e8f(),
        );
        internal_ApplyIndex_12_Lambda_Lambda_54_dbfd4(AutodetectAggregatePrinter_PrintUserValue_Lambda_618::<
            tuple_WasmOpcode_913c,
            tuple_WasmOpcode_ref_eda1,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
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
        let print_one =
            AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_25df, tuple_WasmOpcode_ref_d830> {
                out: &raw mut out,
                bound: &raw mut bound,
                mode: &raw mut mode,
                _of: std::marker::PhantomData,
            };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_0c81(),
        );
        internal_ApplyIndex_9_Lambda_Lambda_54_1188b(AutodetectAggregatePrinter_PrintUserValue_Lambda_618::<
            tuple_WasmOpcode_25df,
            tuple_WasmOpcode_ref_d830,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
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
        let print_one =
            AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<FuzzBinopOp, tuple_u8_ref_u8_ref_bool_ref> {
                out: &raw mut out,
                bound: &raw mut bound,
                mode: &raw mut mode,
                _of: std::marker::PhantomData,
            };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_FuzzBinopOp(),
        );
        internal_ApplyIndex_3_Lambda_Lambda_54_bc1e8(AutodetectAggregatePrinter_PrintUserValue_Lambda_618::<
            FuzzBinopOp,
            tuple_u8_ref_u8_ref_bool_ref,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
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
        let print_one =
            AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<FuzzExtMulPairwiseOp, tuple_WasmOpcode_ref_2ed7> {
                out: &raw mut out,
                bound: &raw mut bound,
                mode: &raw mut mode,
                _of: std::marker::PhantomData,
            };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_FuzzExtMulPairwiseOp(),
        );
        internal_ApplyIndex_4_Lambda_Lambda_54_e8306(AutodetectAggregatePrinter_PrintUserValue_Lambda_618::<
            FuzzExtMulPairwiseOp,
            tuple_WasmOpcode_ref_2ed7,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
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
        let print_one = AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<FuzzExtMulPairwiseTree, tuple_6b53> {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_FuzzExtMulPairwiseTree(),
        );
        internal_ApplyIndex_7_Lambda_Lambda_54_85ac9(AutodetectAggregatePrinter_PrintUserValue_Lambda_618::<
            FuzzExtMulPairwiseTree,
            tuple_6b53,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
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
        let print_one = AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<ValueType, __Cr_tuple_ae173> {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_ValueType(),
        );
        internal_ApplyIndex_Lambda_54_fb35d::<
            AutodetectAggregatePrinter_PrintUserValue_Lambda_618<ValueType, __Cr_tuple_ae173>,
        >(AutodetectAggregatePrinter_PrintUserValue_Lambda_618::<ValueType, __Cr_tuple_ae173> {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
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
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_ArrayType(),
        );
        internal_ApplyIndex_1_Lambda_Lambda_54_59e34(AutodetectAggregatePrinter_PrintUserValue_ArrayType_Lambda_618 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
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
        let print_one = AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<FieldType, tuple_ValType_ref_bool_ref> {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_FieldType(),
        );
        internal_ApplyIndex_2_Lambda_Lambda_54_1847e(AutodetectAggregatePrinter_PrintUserValue_Lambda_618::<
            FieldType,
            tuple_ValType_ref_bool_ref,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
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
        let print_one = AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<FunctionType, tuple_7b50> {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_FunctionType(),
        );
        internal_ApplyIndex_2_Lambda_Lambda_54_224fe(AutodetectAggregatePrinter_PrintUserValue_Lambda_618::<
            FunctionType,
            tuple_7b50,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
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
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_Module(),
        );
        internal_ApplyIndex_Lambda_54_a5151::<Module, RecursionGroup>(
            AutodetectAggregatePrinter_PrintUserValue_Module_Lambda_618 {
                print_one: &raw const print_one,
                _of: std::marker::PhantomData,
            },
        );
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
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_NumType(),
        );
        internal_ApplyIndex_1_Lambda_Lambda_54_c4e27(AutodetectAggregatePrinter_PrintUserValue_NumType_Lambda_618 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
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
        let print_one =
            AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<RecursionGroup, tuple_vector_SubType_ref_bool_ref> {
                out: &raw mut out,
                bound: &raw mut bound,
                mode: &raw mut mode,
                _of: std::marker::PhantomData,
            };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_RecursionGroup(),
        );
        internal_ApplyIndex_2_Lambda_Lambda_54_06aa3(AutodetectAggregatePrinter_PrintUserValue_Lambda_618::<
            RecursionGroup,
            tuple_vector_SubType_ref_bool_ref,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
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
            _of: std::marker::PhantomData,
        };
        Format_string_view(
            out,
            &str_format_internal_FormatSpecTemplate_19611::<524292>::new(c"%s{".as_ptr()),
            &GetTypeNameIfUserDefined_StructType(),
        );
        internal_ApplyIndex_Lambda_54_a5151::<StructType, FieldType>(
            AutodetectAggregatePrinter_PrintUserValue_StructType_Lambda_618 {
                print_one: &raw const print_one,
                _of: std::marker::PhantomData,
            },
        );
        Format(out, &FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_Lambda_610<T, U> {
    pub out: *mut FormatRawSink,
    pub bound: *mut U,
    pub mode: *mut PrintMode,
    pub _of: std::marker::PhantomData<T>,
}

pub type AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610 =
    AutodetectAggregatePrinter_PrintUserValue_Lambda_610<__Cr_array_b7f31<u8, 16>, tuple_u8_ref_u8_ref_4417>;

pub type AutodetectAggregatePrinter_PrintUserValue_StructType_Lambda_610 =
    AutodetectAggregatePrinter_PrintUserValue_Lambda_610<StructType, __Cr_tuple_39ed7<*const vector_FieldType>>;

pub type AutodetectAggregatePrinter_PrintUserValue_Module_Lambda_610 =
    AutodetectAggregatePrinter_PrintUserValue_Lambda_610<Module, __Cr_tuple_39ed7<*const vector_RecursionGroup>>;

pub type AutodetectAggregatePrinter_PrintUserValue_ArrayType_Lambda_610 =
    AutodetectAggregatePrinter_PrintUserValue_Lambda_610<ArrayType, __Cr_tuple_39ed7<*const FieldType>>;

pub type AutodetectAggregatePrinter_PrintUserValue_array_Simd128_4_Lambda_610 =
    AutodetectAggregatePrinter_PrintUserValue_Lambda_610<__Cr_array_b7f31<Simd128, 4>, tuple_Simd128_ref_efc2>;

pub type AutodetectAggregatePrinter_PrintUserValue_tuple_string_Lambda_610 =
    AutodetectAggregatePrinter_PrintUserValue_Lambda_610<__Cr_tuple_39ed7<string>, __Cr_tuple_39ed7<*const string>>;

pub type AutodetectAggregatePrinter_PrintUserValue_pair_string_Value_Lambda_610 =
    AutodetectAggregatePrinter_PrintUserValue_Lambda_610<pair<string, Value>, tuple_string_ref_Value_ref>;

pub type AutodetectAggregatePrinter_PrintUserValue_array_Simd128_3_Lambda_610 =
    AutodetectAggregatePrinter_PrintUserValue_Lambda_610<__Cr_array_b7f31<Simd128, 3>, tuple_Simd128_ref_c67b>;

pub type AutodetectAggregatePrinter_PrintUserValue_array_i32_4_Lambda_610 =
    AutodetectAggregatePrinter_PrintUserValue_Lambda_610<
        __Cr_array_b7f31<i32, 4>,
        __Cr_tuple_i32_ref_i32_ref_i32_ref_i32_ref_6d381,
    >;

pub type AutodetectAggregatePrinter_PrintUserValue_array_Simd128_2_Lambda_610 =
    AutodetectAggregatePrinter_PrintUserValue_Lambda_610<__Cr_array_b7f31<Simd128, 2>, tuple_Simd128_ref_Simd128_ref>;

pub type AutodetectAggregatePrinter_PrintUserValue_NumType_Lambda_610 =
    AutodetectAggregatePrinter_PrintUserValue_Lambda_610<NumType, __Cr_tuple_39ed7<*const ValueType>>;

pub type AutodetectAggregatePrinter_PrintUserValue_tuple_ModuleGraphSpec_Lambda_610 =
    AutodetectAggregatePrinter_PrintUserValue_Lambda_610<
        __Cr_tuple_39ed7<ModuleGraphSpec>,
        __Cr_tuple_39ed7<*const ModuleGraphSpec>,
    >;

pub type AutodetectAggregatePrinter_PrintUserValue_tuple_vector_Module_Lambda_610 =
    AutodetectAggregatePrinter_PrintUserValue_Lambda_610<
        __Cr_tuple_39ed7<vector_Module>,
        __Cr_tuple_39ed7<*const vector_Module>,
    >;

pub type AutodetectAggregatePrinter_PrintUserValue_tuple_i32_Lambda_610 =
    AutodetectAggregatePrinter_PrintUserValue_Lambda_610<__Cr_tuple_39ed7<i32>, __Cr_tuple_39ed7<*const i32>>;

impl AutodetectAggregatePrinter_PrintUserValue_array_i32_4_Lambda_610 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_bb09b(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_i32(
            &internal_AutodetectTypePrinter_658_46841(),
            *__Cr_get_tuple_i32_ref_i32_ref_i32_ref_i32_ref_ref_1086_28365::<*const i32>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_f9e79(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<1>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_i32(
            &internal_AutodetectTypePrinter_658_46841(),
            *__Cr_get_tuple_i32_ref_i32_ref_i32_ref_i32_ref_ref_1086_f5e13::<*const i32>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_5b2b1(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<2>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_i32(
            &internal_AutodetectTypePrinter_658_46841(),
            *__Cr_get_tuple_i32_ref_i32_ref_i32_ref_i32_ref_ref_1086_e703f::<*const i32>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_610_90862(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<3>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_i32(
            &internal_AutodetectTypePrinter_658_46841(),
            *__Cr_get_tuple_i32_ref_i32_ref_i32_ref_i32_ref_ref_1086_29715::<*const i32>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_aa8d2(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &internal_AutodetectTypePrinter_658_46841(),
            *__Cr_get_T_1086_e8f4d::<*const u8>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_10_integral_constant_usize_10_const_610_13cd3(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<10>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &internal_AutodetectTypePrinter_658_46841(),
            *__Cr_get_T_1086_18215::<*const u8>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_11_integral_constant_usize_11_const_610_5ec3e(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<11>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &internal_AutodetectTypePrinter_658_46841(),
            *__Cr_get_T_1086_16b43::<*const u8>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_12(this: *const Self, I: integral_constant<usize>) {
        if I.to_usize::<12>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &internal_AutodetectTypePrinter_658_46841(),
            *__Cr_get_T_1086_09dd7::<*const u8>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_13(this: *const Self, I: integral_constant<usize>) {
        if I.to_usize::<13>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &internal_AutodetectTypePrinter_658_46841(),
            *__Cr_get_T_1086_3e63d::<*const u8>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_14(this: *const Self, I: integral_constant<usize>) {
        if I.to_usize::<14>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &internal_AutodetectTypePrinter_658_46841(),
            *__Cr_get_T_1086_85a2b::<*const u8>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_15(this: *const Self, I: integral_constant<usize>) {
        if I.to_usize::<15>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &internal_AutodetectTypePrinter_658_46841(),
            *__Cr_get_T_1086_62765::<*const u8>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_71bbc(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<1>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &internal_AutodetectTypePrinter_658_46841(),
            *__Cr_get_T_1086_7ae05::<*const u8>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_f1bcc(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<2>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &internal_AutodetectTypePrinter_658_46841(),
            *__Cr_get_T_1086_e06a1::<*const u8>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_610_c8a51(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<3>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &internal_AutodetectTypePrinter_658_46841(),
            *__Cr_get_T_1086_2212f::<*const u8>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_4_integral_constant_usize_4_const_610_46763(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<4>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &internal_AutodetectTypePrinter_658_46841(),
            *__Cr_get_T_1086_022f3::<*const u8>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_5_integral_constant_usize_5_const_610_f33a4(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<5>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &internal_AutodetectTypePrinter_658_46841(),
            *__Cr_get_T_1086_5b9e9::<*const u8>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_6_integral_constant_usize_6_const_610_0ab5b(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<6>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &internal_AutodetectTypePrinter_658_46841(),
            *__Cr_get_T_1086_4b98f::<*const u8>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_7_integral_constant_usize_7_const_610_3fcfa(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<7>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &internal_AutodetectTypePrinter_658_46841(),
            *__Cr_get_T_1086_81b4d::<*const u8>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_8_integral_constant_usize_8_const_610_393b3(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<8>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &internal_AutodetectTypePrinter_658_46841(),
            *__Cr_get_T_1086_f83fd::<*const u8>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_9_integral_constant_usize_9_const_610_76f0e(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<9>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &internal_AutodetectTypePrinter_658_46841(),
            *__Cr_get_T_1086_fc0fd::<*const u8>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_array_Simd128_2_Lambda_610 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_98bb5(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::PrintUserValue_Simd128_void(
            &mut internal_AutodetectTypePrinter_658_23bff(),
            get_0_Simd128_ref_Simd128_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_a1c6d(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<1>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::PrintUserValue_Simd128_void(
            &mut internal_AutodetectTypePrinter_658_23bff(),
            get_1_Simd128_ref_Simd128_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_array_Simd128_3_Lambda_610 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_b0ba8(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::PrintUserValue_Simd128_void(
            &mut internal_AutodetectTypePrinter_658_23bff(),
            get_0_Simd128_ref_4ad5((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_27026(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<1>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::PrintUserValue_Simd128_void(
            &mut internal_AutodetectTypePrinter_658_23bff(),
            get_1_Simd128_ref_d4a3((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_7b652(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<2>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::PrintUserValue_Simd128_void(
            &mut internal_AutodetectTypePrinter_658_23bff(),
            get_2_Simd128_ref_f029((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_array_Simd128_4_Lambda_610 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_ccc15(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::PrintUserValue_Simd128_void(
            &mut internal_AutodetectTypePrinter_658_23bff(),
            get_0_Simd128_ref_6a53((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_5edd6(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<1>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::PrintUserValue_Simd128_void(
            &mut internal_AutodetectTypePrinter_658_23bff(),
            get_1_Simd128_ref_0a22((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_c1661(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<2>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::PrintUserValue_Simd128_void(
            &mut internal_AutodetectTypePrinter_658_23bff(),
            get_2_Simd128_ref_e1e5((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_610_98262(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<3>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::PrintUserValue_Simd128_void(
            &mut internal_AutodetectTypePrinter_658_23bff(),
            get_3_Simd128_ref_9a09((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_pair_string_Value_Lambda_610 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_edf07(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        internal_AutodetectTypePrinter_658_ad147().PrintUserValue_string(
            get_0_string_ref_Value_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_cf1de(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<1>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue::<Value>(
            &mut internal_AutodetectTypePrinter_658_d6e31(),
            get_1_string_ref_Value_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_610<tuple_i32_i32_vector_u8_bool, tuple_i32_ref_i32_ref_a331> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_e51f2(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_i32(
            &internal_AutodetectTypePrinter_658_46841(),
            *__Cr_get_T_1086_a459b::<*const i32, *const vector_JsType, *const bool>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_b2876(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<1>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_i32(
            &internal_AutodetectTypePrinter_658_46841(),
            *__Cr_get_T_1086_e6171::<*const i32, *const vector_JsType, *const bool>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_e4a44(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<2>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue::<vector_JsType>(
            &mut internal_AutodetectTypePrinter_658_d6e31(),
            __Cr_get_T_1086_d19f7::<*const i32, *const vector_JsType, *const bool>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_610_77331(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<3>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_bool(
            &internal_AutodetectTypePrinter_658_46841(),
            *__Cr_get_T_1086_9ce53::<*const i32, *const vector_JsType, *const bool>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl
    AutodetectAggregatePrinter_PrintUserValue_Lambda_610<
        tuple_i32_i32_vector_u8,
        __Cr_tuple_i32_ref_i32_ref_vector_u8_ref_78261,
    >
{
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_7f54c(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_i32(
            &internal_AutodetectTypePrinter_658_46841(),
            *__Cr_get_tuple_i32_ref_i32_ref_vector_u8_ref_ref_1086_acd3f::<*const i32, *const vector_JsType>(
                (*this).bound,
            ),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_f534c(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<1>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_i32(
            &internal_AutodetectTypePrinter_658_46841(),
            *__Cr_get_tuple_i32_ref_i32_ref_vector_u8_ref_ref_1086_4ce17::<*const i32, *const vector_JsType>(
                (*this).bound,
            ),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_2faca(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<2>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue::<vector_JsType>(
            &mut internal_AutodetectTypePrinter_658_d6e31(),
            __Cr_get_tuple_i32_ref_i32_ref_vector_u8_ref_ref_1086_37f05::<*const i32, *const vector_JsType>(
                (*this).bound,
            ),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_i32_Lambda_610 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_b0ad7(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_i32(
            &internal_AutodetectTypePrinter_658_46841(),
            *__Cr_get_T_1086_dd313::<*const i32>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_610<tuple_array_Simd128_4_a123, tuple_cdce> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_fea30(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::PrintUserValue_array_Simd128_4(
            &mut internal_AutodetectTypePrinter_658_c09b9(),
            get_0_671b((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_e6c3e(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<1>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::PrintUserValue_FuzzExtMulPairwiseTree(
            &mut internal_AutodetectTypePrinter_658_c09b9(),
            get_1_6625((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_6b0a3(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<2>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_i32(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_2_19fa((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_610_f569b(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<3>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_bool(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_3_a41f((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_610<tuple_set_i32_set_i32, tuple_set_i32_ref_set_i32_ref> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_cd861(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue::<set_i32>(
            &mut internal_AutodetectTypePrinter_658_d6e31(),
            get_0_set_i32_ref_set_i32_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_d06aa(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<1>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue::<set_i32>(
            &mut internal_AutodetectTypePrinter_658_d6e31(),
            get_1_set_i32_ref_set_i32_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_610<tuple_string_string, __Cr_tuple_string_ref_string_ref_63dea> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_9dfc9(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        internal_AutodetectTypePrinter_658_ad147().PrintUserValue_string(
            __Cr_get_tuple_string_ref_string_ref_ref_1086_1c71d::<*const string>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_ac195(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<1>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        internal_AutodetectTypePrinter_658_ad147().PrintUserValue_string(
            __Cr_get_tuple_string_ref_string_ref_ref_1086_c83ff::<*const string>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_610<tuple_string_Flags_vector_u8, tuple_string_ref_85d2> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_f8994(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        internal_AutodetectTypePrinter_658_ad147().PrintUserValue_string(
            get_0_string_ref_a898((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_87ad9(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<1>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue::<Flags<i32, i32>>(
            &mut internal_AutodetectTypePrinter_658_d6e31(),
            get_1_string_ref_e4d1((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_25ef6(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<2>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue::<vector_JsType>(
            &mut internal_AutodetectTypePrinter_658_d6e31(),
            get_2_string_ref_cdb6((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_610<tuple_string_Flags_vector_u16, tuple_string_ref_4e6b> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_a47c0(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        internal_AutodetectTypePrinter_658_ad147().PrintUserValue_string(
            get_0_string_ref_2535((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_4a091(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<1>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue::<Flags<i32, i32>>(
            &mut internal_AutodetectTypePrinter_658_d6e31(),
            get_1_string_ref_658d((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_1de9a(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<2>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue::<vector_u16>(
            &mut internal_AutodetectTypePrinter_658_d6e31(),
            get_2_string_ref_784a((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_string_Lambda_610 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_3dc00(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        internal_AutodetectTypePrinter_658_ad147().PrintUserValue_string(
            __Cr_get_T_1086_dd313::<*const string>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl
    AutodetectAggregatePrinter_PrintUserValue_Lambda_610<tuple_vector_i32_i32, __Cr_tuple_vector_i32_ref_i32_ref_ba3ab>
{
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_c4b36(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue::<vector_i32>(
            &mut internal_AutodetectTypePrinter_658_d6e31(),
            __Cr_get_tuple_vector_i32_ref_i32_ref_ref_1086_4c319::<*const vector_i32, *const i32>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_88e77(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<1>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_i32(
            &internal_AutodetectTypePrinter_658_46841(),
            *__Cr_get_tuple_vector_i32_ref_i32_ref_ref_1086_a1371::<*const vector_i32, *const i32>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl<T: Copy, U: Copy>
    AutodetectAggregatePrinter_PrintUserValue_Lambda_610<T, __Cr_tuple_39ed7<*const __Cr_vector_a38e9<U, allocator<U>>>>
{
    #[inline]
    pub unsafe fn call(this: *const Self, I: integral_constant<usize>) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue::<__Cr_vector_a38e9<U, allocator<U>>>(
            &mut internal_AutodetectTypePrinter_658_d6e31(),
            __Cr_get_T_1086_dd313::<*const __Cr_vector_a38e9<U, allocator<U>>>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_ModuleGraphSpec_Lambda_610 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_a9096(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::PrintUserValue_ModuleGraphSpec_void(
            &mut internal_AutodetectTypePrinter_658_23bff(),
            __Cr_get_T_1086_dd313::<*const ModuleGraphSpec>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_610<tuple_WasmOpcode_7741, tuple_WasmOpcode_ref_8bdb> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_ac6e8(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_0_WasmOpcode_ref_20bf((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_406d1(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<1>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::PrintUserValue_array_Simd128_3(
            &mut internal_AutodetectTypePrinter_658_c09b9(),
            get_1_WasmOpcode_ref_a6d8((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_ac5ec(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<2>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_i32(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_2_WasmOpcode_ref_ad2f((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_610_1e9ec(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<3>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_bool(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_3_WasmOpcode_ref_2589((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_610<tuple_WasmOpcode_Float32_Float32, tuple_WasmOpcode_ref_b009> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_9e0c1(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_0_WasmOpcode_ref_9cfd((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_b49b7(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<1>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::PrintUserValue_Float32_void(
            &mut internal_AutodetectTypePrinter_658_23bff(),
            get_1_WasmOpcode_ref_20ed((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_a674a(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<2>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::PrintUserValue_Float32_void(
            &mut internal_AutodetectTypePrinter_658_23bff(),
            get_2_WasmOpcode_ref_b743((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_610<tuple_WasmOpcode_Float32, tuple_WasmOpcode_ref_Float32_ref> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_48775(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_0_WasmOpcode_ref_Float32_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_574e6(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<1>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::PrintUserValue_Float32_void(
            &mut internal_AutodetectTypePrinter_658_23bff(),
            get_1_WasmOpcode_ref_Float32_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_610<tuple_WasmOpcode_ca5a, tuple_WasmOpcode_ref_f45b> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_16456(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_0_WasmOpcode_ref_655b((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_01b28(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<1>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_1_WasmOpcode_ref_383e((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_b9a9a(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<2>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::PrintUserValue_Simd128_void(
            &mut internal_AutodetectTypePrinter_658_23bff(),
            get_2_WasmOpcode_ref_0d53((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_610_51693(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<3>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue::<vector_FuzzBinopOp>(
            &mut internal_AutodetectTypePrinter_658_d6e31(),
            get_3_WasmOpcode_ref_ae65((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_610<tuple_WasmOpcode_913c, tuple_WasmOpcode_ref_eda1> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_6cdb7(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_0_WasmOpcode_ref_ea20((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_10_integral_constant_usize_10_const_610_876b9(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<10>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_i32(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_10_0677((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_11_integral_constant_usize_11_const_610_7cf2e(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<11>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_bool(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_11_6243((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_aa93f(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<1>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_1_WasmOpcode_ref_9627((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_3237a(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<2>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_2_WasmOpcode_ref_9a01((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_610_88b16(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<3>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::PrintUserValue_array_Simd128_4(
            &mut internal_AutodetectTypePrinter_658_c09b9(),
            get_3_WasmOpcode_ref_a795((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_4_integral_constant_usize_4_const_610_ebdbb(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<4>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::PrintUserValue_array_u8_16(
            &mut internal_AutodetectTypePrinter_658_c09b9(),
            get_4_WasmOpcode_ref_4e20((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_5_integral_constant_usize_5_const_610_17c5d(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<5>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::PrintUserValue_array_u8_16(
            &mut internal_AutodetectTypePrinter_658_c09b9(),
            get_5_WasmOpcode_ref_e248((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_6_integral_constant_usize_6_const_610_b2b4f(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<6>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::PrintUserValue_array_u8_16(
            &mut internal_AutodetectTypePrinter_658_c09b9(),
            get_6_WasmOpcode_ref_3307((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_7_integral_constant_usize_7_const_610_91284(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<7>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::PrintUserValue_array_u8_16(
            &mut internal_AutodetectTypePrinter_658_c09b9(),
            get_7_WasmOpcode_ref_ac9a((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_8_integral_constant_usize_8_const_610_4f5dd(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<8>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::PrintUserValue_array_u8_16(
            &mut internal_AutodetectTypePrinter_658_c09b9(),
            get_8_WasmOpcode_ref_ab2c((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_9_integral_constant_usize_9_const_610_c8ad7(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<9>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::PrintUserValue_array_u8_16(
            &mut internal_AutodetectTypePrinter_658_c09b9(),
            get_9_WasmOpcode_ref_965a((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_610<tuple_WasmOpcode_25df, tuple_WasmOpcode_ref_d830> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_9991b(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_0_WasmOpcode_ref_ddcd((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_49180(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<1>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_1_WasmOpcode_ref_5d6a((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_06123(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<2>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_2_WasmOpcode_ref_343e((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_610_4124c(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<3>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_3_WasmOpcode_ref_7f92((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_4_integral_constant_usize_4_const_610_c8eda(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<4>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::PrintUserValue_array_Simd128_2(
            &mut internal_AutodetectTypePrinter_658_c09b9(),
            get_4_WasmOpcode_ref_c1aa((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_5_integral_constant_usize_5_const_610_0f71d(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<5>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_i32(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_5_WasmOpcode_ref_5629((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_6_integral_constant_usize_6_const_610_75713(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<6>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_6_WasmOpcode_ref_112c((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_7_integral_constant_usize_7_const_610_1e5a9(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<7>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_i32(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_7_WasmOpcode_ref_76d6((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_8_integral_constant_usize_8_const_610_96a8d(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<8>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_bool(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_8_WasmOpcode_ref_ec94((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_610<FuzzBinopOp, tuple_u8_ref_u8_ref_bool_ref> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_31b0f(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_0_u8_ref_u8_ref_bool_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_07d1e(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<1>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_1_u8_ref_u8_ref_bool_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_91922(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<2>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_bool(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_2_u8_ref_u8_ref_bool_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_610<FuzzExtMulPairwiseOp, tuple_WasmOpcode_ref_2ed7> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_d7ca1(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_0_WasmOpcode_ref_b14d((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_8ff82(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<1>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_1_WasmOpcode_ref_b859((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_72787(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<2>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_2_WasmOpcode_ref_1be8((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_610_ae693(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<3>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_3_WasmOpcode_ref_43c5((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_610<FuzzExtMulPairwiseTree, tuple_6b53> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_3c9b5(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::PrintUserValue_FuzzExtMulPairwiseOp(
            &mut internal_AutodetectTypePrinter_658_c09b9(),
            get_0_0fa0((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_0f0ef(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<1>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::PrintUserValue_FuzzExtMulPairwiseOp(
            &mut internal_AutodetectTypePrinter_658_c09b9(),
            get_1_29ce((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_d9cf6(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<2>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_2_5a86((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_610_eb19e(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<3>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_u8(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_3_bb6c((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_4_integral_constant_usize_4_const_610_a406e(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<4>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_bool(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_4_2927((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_5_integral_constant_usize_5_const_610_9666e(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<5>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_5_39f2((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_6_integral_constant_usize_6_const_610_07d2a(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<6>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_bool(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_6_794e((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_ArrayType_Lambda_610 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_b4ed2(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::PrintUserValue_FieldType(
            &mut internal_AutodetectTypePrinter_658_c09b9(),
            __Cr_get_T_1086_dd313::<*const FieldType>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_610<FieldType, tuple_ValType_ref_bool_ref> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_fef2a(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue::<ValType>(
            &mut internal_AutodetectTypePrinter_658_d6e31(),
            get_0_ValType_ref_bool_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_d0307(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<1>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_bool(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_1_ValType_ref_bool_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_610<FunctionType, tuple_7b50> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_f59db(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue::<vector_ValType>(
            &mut internal_AutodetectTypePrinter_658_d6e31(),
            get_0_2681((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_0d330(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<1>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue::<vector_ValType>(
            &mut internal_AutodetectTypePrinter_658_d6e31(),
            get_1_6cda((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_NumType_Lambda_610 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_8c297(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::PrintUserValue_ValueType(
            &mut internal_AutodetectTypePrinter_658_c09b9(),
            __Cr_get_T_1086_dd313::<*const ValueType>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_610<RecursionGroup, tuple_vector_SubType_ref_bool_ref> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_57c09(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<0>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::PrintUserValue::<vector_SubType>(
            &mut internal_AutodetectTypePrinter_658_d6e31(),
            get_0_vector_SubType_ref_bool_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_a100c(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        if I.to_usize::<1>() > 0 {
            Format(*(*this).out, &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::PrintUserValue_bool(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_1_vector_SubType_ref_bool_ref((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter_PrintUserValue_Lambda_618<T, U> {
    pub print_one: *const AutodetectAggregatePrinter_PrintUserValue_Lambda_610<T, U>,
    pub _of: std::marker::PhantomData<T>,
}

pub type AutodetectAggregatePrinter_PrintUserValue_tuple_ModuleGraphSpec_Lambda_618 =
    AutodetectAggregatePrinter_PrintUserValue_Lambda_618<
        __Cr_tuple_39ed7<ModuleGraphSpec>,
        __Cr_tuple_39ed7<*const ModuleGraphSpec>,
    >;

pub type AutodetectAggregatePrinter_PrintUserValue_tuple_vector_Module_Lambda_618 =
    AutodetectAggregatePrinter_PrintUserValue_Lambda_618<
        __Cr_tuple_39ed7<vector_Module>,
        __Cr_tuple_39ed7<*const vector_Module>,
    >;

pub type AutodetectAggregatePrinter_PrintUserValue_Module_Lambda_618 =
    AutodetectAggregatePrinter_PrintUserValue_Lambda_618<Module, __Cr_tuple_39ed7<*const vector_RecursionGroup>>;

pub type AutodetectAggregatePrinter_PrintUserValue_tuple_i32_Lambda_618 =
    AutodetectAggregatePrinter_PrintUserValue_Lambda_618<__Cr_tuple_39ed7<i32>, __Cr_tuple_39ed7<*const i32>>;

pub type AutodetectAggregatePrinter_PrintUserValue_array_Simd128_3_Lambda_618 =
    AutodetectAggregatePrinter_PrintUserValue_Lambda_618<__Cr_array_b7f31<Simd128, 3>, tuple_Simd128_ref_c67b>;

pub type AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_618 =
    AutodetectAggregatePrinter_PrintUserValue_Lambda_618<__Cr_array_b7f31<u8, 16>, tuple_u8_ref_u8_ref_4417>;

pub type AutodetectAggregatePrinter_PrintUserValue_NumType_Lambda_618 =
    AutodetectAggregatePrinter_PrintUserValue_Lambda_618<NumType, __Cr_tuple_39ed7<*const ValueType>>;

pub type AutodetectAggregatePrinter_PrintUserValue_array_Simd128_4_Lambda_618 =
    AutodetectAggregatePrinter_PrintUserValue_Lambda_618<__Cr_array_b7f31<Simd128, 4>, tuple_Simd128_ref_efc2>;

pub type AutodetectAggregatePrinter_PrintUserValue_ArrayType_Lambda_618 =
    AutodetectAggregatePrinter_PrintUserValue_Lambda_618<ArrayType, __Cr_tuple_39ed7<*const FieldType>>;

pub type AutodetectAggregatePrinter_PrintUserValue_pair_string_Value_Lambda_618 =
    AutodetectAggregatePrinter_PrintUserValue_Lambda_618<pair<string, Value>, tuple_string_ref_Value_ref>;

pub type AutodetectAggregatePrinter_PrintUserValue_array_i32_4_Lambda_618 =
    AutodetectAggregatePrinter_PrintUserValue_Lambda_618<
        __Cr_array_b7f31<i32, 4>,
        __Cr_tuple_i32_ref_i32_ref_i32_ref_i32_ref_6d381,
    >;

pub type AutodetectAggregatePrinter_PrintUserValue_array_Simd128_2_Lambda_618 =
    AutodetectAggregatePrinter_PrintUserValue_Lambda_618<__Cr_array_b7f31<Simd128, 2>, tuple_Simd128_ref_Simd128_ref>;

pub type AutodetectAggregatePrinter_PrintUserValue_tuple_string_Lambda_618 =
    AutodetectAggregatePrinter_PrintUserValue_Lambda_618<__Cr_tuple_39ed7<string>, __Cr_tuple_39ed7<*const string>>;

pub type AutodetectAggregatePrinter_PrintUserValue_StructType_Lambda_618 =
    AutodetectAggregatePrinter_PrintUserValue_Lambda_618<StructType, __Cr_tuple_39ed7<*const vector_FieldType>>;

impl AutodetectAggregatePrinter_PrintUserValue_array_i32_4_Lambda_618 {
    #[inline]
    pub unsafe fn call_7b56(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
        Is_4: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_array_i32_4_Lambda_610::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_bb09b((*this).print_one, Is);
        AutodetectAggregatePrinter_PrintUserValue_array_i32_4_Lambda_610::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_f9e79((*this).print_one, Is_2);
        AutodetectAggregatePrinter_PrintUserValue_array_i32_4_Lambda_610::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_5b2b1((*this).print_one, Is_3);
        AutodetectAggregatePrinter_PrintUserValue_array_i32_4_Lambda_610::internal_call_integral_constant_usize_3_integral_constant_usize_3_const_610_90862((*this).print_one, Is_4);
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_618 {
    #[inline]
    pub unsafe fn call_0d90(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
        Is_4: integral_constant<usize>,
        Is_5: integral_constant<usize>,
        Is_6: integral_constant<usize>,
        Is_7: integral_constant<usize>,
        Is_8: integral_constant<usize>,
        Is_9: integral_constant<usize>,
        Is_10: integral_constant<usize>,
        Is_11: integral_constant<usize>,
        Is_12: integral_constant<usize>,
        Is_13: integral_constant<usize>,
        Is_14: integral_constant<usize>,
        Is_15: integral_constant<usize>,
        Is_16: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_aa8d2((*this).print_one, Is);
        AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_71bbc((*this).print_one, Is_2);
        AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_f1bcc((*this).print_one, Is_3);
        AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610::internal_call_integral_constant_usize_3_integral_constant_usize_3_const_610_c8a51((*this).print_one, Is_4);
        AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610::internal_call_integral_constant_usize_4_integral_constant_usize_4_const_610_46763((*this).print_one, Is_5);
        AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610::internal_call_integral_constant_usize_5_integral_constant_usize_5_const_610_f33a4((*this).print_one, Is_6);
        AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610::internal_call_integral_constant_usize_6_integral_constant_usize_6_const_610_0ab5b((*this).print_one, Is_7);
        AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610::internal_call_integral_constant_usize_7_integral_constant_usize_7_const_610_3fcfa((*this).print_one, Is_8);
        AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610::internal_call_integral_constant_usize_8_integral_constant_usize_8_const_610_393b3((*this).print_one, Is_9);
        AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610::internal_call_integral_constant_usize_9_integral_constant_usize_9_const_610_76f0e((*this).print_one, Is_10);
        AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610::internal_call_integral_constant_usize_10_integral_constant_usize_10_const_610_13cd3((*this).print_one, Is_11);
        AutodetectAggregatePrinter_PrintUserValue_array_u8_16_Lambda_610::internal_call_integral_constant_usize_11_integral_constant_usize_11_const_610_5ec3e((*this).print_one, Is_12);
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
    pub unsafe fn call_7b58(this: *const Self, Is: integral_constant<usize>, Is_2: integral_constant<usize>) {
        AutodetectAggregatePrinter_PrintUserValue_array_Simd128_2_Lambda_610::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_98bb5((*this).print_one, Is);
        AutodetectAggregatePrinter_PrintUserValue_array_Simd128_2_Lambda_610::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_a1c6d((*this).print_one, Is_2);
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_array_Simd128_3_Lambda_618 {
    #[inline]
    pub unsafe fn call_e8f0(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_array_Simd128_3_Lambda_610::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_b0ba8((*this).print_one, Is);
        AutodetectAggregatePrinter_PrintUserValue_array_Simd128_3_Lambda_610::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_27026((*this).print_one, Is_2);
        AutodetectAggregatePrinter_PrintUserValue_array_Simd128_3_Lambda_610::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_7b652((*this).print_one, Is_3);
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_array_Simd128_4_Lambda_618 {
    #[inline]
    pub unsafe fn call_9bb9(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
        Is_4: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_array_Simd128_4_Lambda_610::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_ccc15((*this).print_one, Is);
        AutodetectAggregatePrinter_PrintUserValue_array_Simd128_4_Lambda_610::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_5edd6((*this).print_one, Is_2);
        AutodetectAggregatePrinter_PrintUserValue_array_Simd128_4_Lambda_610::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_c1661((*this).print_one, Is_3);
        AutodetectAggregatePrinter_PrintUserValue_array_Simd128_4_Lambda_610::internal_call_integral_constant_usize_3_integral_constant_usize_3_const_610_98262((*this).print_one, Is_4);
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_pair_string_Value_Lambda_618 {
    #[inline]
    pub unsafe fn call_7326(this: *const Self, Is: integral_constant<usize>, Is_2: integral_constant<usize>) {
        AutodetectAggregatePrinter_PrintUserValue_pair_string_Value_Lambda_610::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_edf07((*this).print_one, Is);
        AutodetectAggregatePrinter_PrintUserValue_pair_string_Value_Lambda_610::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_cf1de((*this).print_one, Is_2);
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_618<tuple_i32_i32_vector_u8_bool, tuple_i32_ref_i32_ref_a331> {
    #[inline]
    pub unsafe fn call_1c6a(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
        Is_4: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_i32_i32_vector_u8_bool, tuple_i32_ref_i32_ref_a331>::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_e51f2((*this).print_one, Is);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_i32_i32_vector_u8_bool, tuple_i32_ref_i32_ref_a331>::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_b2876((*this).print_one, Is_2);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_i32_i32_vector_u8_bool, tuple_i32_ref_i32_ref_a331>::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_e4a44((*this).print_one, Is_3);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_i32_i32_vector_u8_bool, tuple_i32_ref_i32_ref_a331>::internal_call_integral_constant_usize_3_integral_constant_usize_3_const_610_77331((*this).print_one, Is_4);
    }
}

impl
    AutodetectAggregatePrinter_PrintUserValue_Lambda_618<
        tuple_i32_i32_vector_u8,
        __Cr_tuple_i32_ref_i32_ref_vector_u8_ref_78261,
    >
{
    #[inline]
    pub unsafe fn call_b612(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<
            tuple_i32_i32_vector_u8,
            __Cr_tuple_i32_ref_i32_ref_vector_u8_ref_78261,
        >::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_7f54c(
            (*this).print_one, Is
        );
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<
            tuple_i32_i32_vector_u8,
            __Cr_tuple_i32_ref_i32_ref_vector_u8_ref_78261,
        >::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_f534c(
            (*this).print_one, Is_2
        );
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<
            tuple_i32_i32_vector_u8,
            __Cr_tuple_i32_ref_i32_ref_vector_u8_ref_78261,
        >::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_2faca(
            (*this).print_one, Is_3
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_i32_Lambda_618 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_618_0ad82(
        this: *const Self,
        Is: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_tuple_i32_Lambda_610::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_b0ad7((*this).print_one, Is);
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_618<tuple_array_Simd128_4_a123, tuple_cdce> {
    #[inline]
    pub unsafe fn call_9637(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
        Is_4: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_array_Simd128_4_a123, tuple_cdce>::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_fea30((*this).print_one, Is);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_array_Simd128_4_a123, tuple_cdce>::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_e6c3e((*this).print_one, Is_2);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_array_Simd128_4_a123, tuple_cdce>::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_6b0a3((*this).print_one, Is_3);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_array_Simd128_4_a123, tuple_cdce>::internal_call_integral_constant_usize_3_integral_constant_usize_3_const_610_f569b((*this).print_one, Is_4);
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_618<tuple_set_i32_set_i32, tuple_set_i32_ref_set_i32_ref> {
    #[inline]
    pub unsafe fn call_ccd5(this: *const Self, Is: integral_constant<usize>, Is_2: integral_constant<usize>) {
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_set_i32_set_i32, tuple_set_i32_ref_set_i32_ref>::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_cd861((*this).print_one, Is);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_set_i32_set_i32, tuple_set_i32_ref_set_i32_ref>::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_d06aa((*this).print_one, Is_2);
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_618<tuple_string_string, __Cr_tuple_string_ref_string_ref_63dea> {
    #[inline]
    pub unsafe fn call_5601(this: *const Self, Is: integral_constant<usize>, Is_2: integral_constant<usize>) {
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<
            tuple_string_string,
            __Cr_tuple_string_ref_string_ref_63dea,
        >::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_9dfc9(
            (*this).print_one, Is
        );
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<
            tuple_string_string,
            __Cr_tuple_string_ref_string_ref_63dea,
        >::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_ac195(
            (*this).print_one, Is_2
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_618<tuple_string_Flags_vector_u8, tuple_string_ref_85d2> {
    #[inline]
    pub unsafe fn call_585e(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_string_Flags_vector_u8, tuple_string_ref_85d2>::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_f8994((*this).print_one, Is);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_string_Flags_vector_u8, tuple_string_ref_85d2>::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_87ad9((*this).print_one, Is_2);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_string_Flags_vector_u8, tuple_string_ref_85d2>::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_25ef6((*this).print_one, Is_3);
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_618<tuple_string_Flags_vector_u16, tuple_string_ref_4e6b> {
    #[inline]
    pub unsafe fn call_4e38(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_string_Flags_vector_u16, tuple_string_ref_4e6b>::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_a47c0((*this).print_one, Is);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_string_Flags_vector_u16, tuple_string_ref_4e6b>::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_4a091((*this).print_one, Is_2);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_string_Flags_vector_u16, tuple_string_ref_4e6b>::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_1de9a((*this).print_one, Is_3);
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_string_Lambda_618 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_618_155b8(
        this: *const Self,
        Is: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_tuple_string_Lambda_610::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_3dc00((*this).print_one, Is);
    }
}

impl
    AutodetectAggregatePrinter_PrintUserValue_Lambda_618<tuple_vector_i32_i32, __Cr_tuple_vector_i32_ref_i32_ref_ba3ab>
{
    #[inline]
    pub unsafe fn call_886d(this: *const Self, Is: integral_constant<usize>, Is_2: integral_constant<usize>) {
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<
            tuple_vector_i32_i32,
            __Cr_tuple_vector_i32_ref_i32_ref_ba3ab,
        >::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_c4b36(
            (*this).print_one, Is
        );
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<
            tuple_vector_i32_i32,
            __Cr_tuple_vector_i32_ref_i32_ref_ba3ab,
        >::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_88e77(
            (*this).print_one, Is_2
        );
    }
}

impl<T: Copy, U: Copy>
    AutodetectAggregatePrinter_PrintUserValue_Lambda_618<T, __Cr_tuple_39ed7<*const __Cr_vector_a38e9<U, allocator<U>>>>
{
    #[inline]
    pub unsafe fn call(this: *const Self, Is: integral_constant<usize>) {
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<
            T,
            __Cr_tuple_39ed7<*const __Cr_vector_a38e9<U, allocator<U>>>,
        >::call((*this).print_one, Is);
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_tuple_ModuleGraphSpec_Lambda_618 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_618_fa798(
        this: *const Self,
        Is: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_tuple_ModuleGraphSpec_Lambda_610::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_a9096((*this).print_one, Is);
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_618<tuple_WasmOpcode_7741, tuple_WasmOpcode_ref_8bdb> {
    #[inline]
    pub unsafe fn call_e5ba(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
        Is_4: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_7741, tuple_WasmOpcode_ref_8bdb>::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_ac6e8((*this).print_one, Is);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_7741, tuple_WasmOpcode_ref_8bdb>::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_406d1((*this).print_one, Is_2);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_7741, tuple_WasmOpcode_ref_8bdb>::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_ac5ec((*this).print_one, Is_3);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_7741, tuple_WasmOpcode_ref_8bdb>::internal_call_integral_constant_usize_3_integral_constant_usize_3_const_610_1e9ec((*this).print_one, Is_4);
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_618<tuple_WasmOpcode_Float32_Float32, tuple_WasmOpcode_ref_b009> {
    #[inline]
    pub unsafe fn call_eb09(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<
            tuple_WasmOpcode_Float32_Float32,
            tuple_WasmOpcode_ref_b009,
        >::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_9e0c1(
            (*this).print_one, Is
        );
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<
            tuple_WasmOpcode_Float32_Float32,
            tuple_WasmOpcode_ref_b009,
        >::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_b49b7(
            (*this).print_one, Is_2
        );
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<
            tuple_WasmOpcode_Float32_Float32,
            tuple_WasmOpcode_ref_b009,
        >::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_a674a(
            (*this).print_one, Is_3
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_618<tuple_WasmOpcode_Float32, tuple_WasmOpcode_ref_Float32_ref> {
    #[inline]
    pub unsafe fn call_62ee(this: *const Self, Is: integral_constant<usize>, Is_2: integral_constant<usize>) {
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<
            tuple_WasmOpcode_Float32,
            tuple_WasmOpcode_ref_Float32_ref,
        >::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_48775(
            (*this).print_one, Is
        );
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<
            tuple_WasmOpcode_Float32,
            tuple_WasmOpcode_ref_Float32_ref,
        >::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_574e6(
            (*this).print_one, Is_2
        );
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_618<tuple_WasmOpcode_ca5a, tuple_WasmOpcode_ref_f45b> {
    #[inline]
    pub unsafe fn call_1d4b(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
        Is_4: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_ca5a, tuple_WasmOpcode_ref_f45b>::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_16456((*this).print_one, Is);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_ca5a, tuple_WasmOpcode_ref_f45b>::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_01b28((*this).print_one, Is_2);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_ca5a, tuple_WasmOpcode_ref_f45b>::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_b9a9a((*this).print_one, Is_3);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_ca5a, tuple_WasmOpcode_ref_f45b>::internal_call_integral_constant_usize_3_integral_constant_usize_3_const_610_51693((*this).print_one, Is_4);
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_618<tuple_WasmOpcode_913c, tuple_WasmOpcode_ref_eda1> {
    #[inline]
    pub unsafe fn call_78eb(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
        Is_4: integral_constant<usize>,
        Is_5: integral_constant<usize>,
        Is_6: integral_constant<usize>,
        Is_7: integral_constant<usize>,
        Is_8: integral_constant<usize>,
        Is_9: integral_constant<usize>,
        Is_10: integral_constant<usize>,
        Is_11: integral_constant<usize>,
        Is_12: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_913c, tuple_WasmOpcode_ref_eda1>::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_6cdb7((*this).print_one, Is);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_913c, tuple_WasmOpcode_ref_eda1>::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_aa93f((*this).print_one, Is_2);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_913c, tuple_WasmOpcode_ref_eda1>::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_3237a((*this).print_one, Is_3);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_913c, tuple_WasmOpcode_ref_eda1>::internal_call_integral_constant_usize_3_integral_constant_usize_3_const_610_88b16((*this).print_one, Is_4);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_913c, tuple_WasmOpcode_ref_eda1>::internal_call_integral_constant_usize_4_integral_constant_usize_4_const_610_ebdbb((*this).print_one, Is_5);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_913c, tuple_WasmOpcode_ref_eda1>::internal_call_integral_constant_usize_5_integral_constant_usize_5_const_610_17c5d((*this).print_one, Is_6);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_913c, tuple_WasmOpcode_ref_eda1>::internal_call_integral_constant_usize_6_integral_constant_usize_6_const_610_b2b4f((*this).print_one, Is_7);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_913c, tuple_WasmOpcode_ref_eda1>::internal_call_integral_constant_usize_7_integral_constant_usize_7_const_610_91284((*this).print_one, Is_8);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_913c, tuple_WasmOpcode_ref_eda1>::internal_call_integral_constant_usize_8_integral_constant_usize_8_const_610_4f5dd((*this).print_one, Is_9);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_913c, tuple_WasmOpcode_ref_eda1>::internal_call_integral_constant_usize_9_integral_constant_usize_9_const_610_c8ad7((*this).print_one, Is_10);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_913c, tuple_WasmOpcode_ref_eda1>::internal_call_integral_constant_usize_10_integral_constant_usize_10_const_610_876b9((*this).print_one, Is_11);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_913c, tuple_WasmOpcode_ref_eda1>::internal_call_integral_constant_usize_11_integral_constant_usize_11_const_610_7cf2e((*this).print_one, Is_12);
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_618<tuple_WasmOpcode_25df, tuple_WasmOpcode_ref_d830> {
    #[inline]
    pub unsafe fn call_6f4b(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
        Is_4: integral_constant<usize>,
        Is_5: integral_constant<usize>,
        Is_6: integral_constant<usize>,
        Is_7: integral_constant<usize>,
        Is_8: integral_constant<usize>,
        Is_9: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_25df, tuple_WasmOpcode_ref_d830>::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_9991b((*this).print_one, Is);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_25df, tuple_WasmOpcode_ref_d830>::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_49180((*this).print_one, Is_2);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_25df, tuple_WasmOpcode_ref_d830>::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_06123((*this).print_one, Is_3);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_25df, tuple_WasmOpcode_ref_d830>::internal_call_integral_constant_usize_3_integral_constant_usize_3_const_610_4124c((*this).print_one, Is_4);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_25df, tuple_WasmOpcode_ref_d830>::internal_call_integral_constant_usize_4_integral_constant_usize_4_const_610_c8eda((*this).print_one, Is_5);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_25df, tuple_WasmOpcode_ref_d830>::internal_call_integral_constant_usize_5_integral_constant_usize_5_const_610_0f71d((*this).print_one, Is_6);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_25df, tuple_WasmOpcode_ref_d830>::internal_call_integral_constant_usize_6_integral_constant_usize_6_const_610_75713((*this).print_one, Is_7);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_25df, tuple_WasmOpcode_ref_d830>::internal_call_integral_constant_usize_7_integral_constant_usize_7_const_610_1e5a9((*this).print_one, Is_8);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<tuple_WasmOpcode_25df, tuple_WasmOpcode_ref_d830>::internal_call_integral_constant_usize_8_integral_constant_usize_8_const_610_96a8d((*this).print_one, Is_9);
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_618<FuzzBinopOp, tuple_u8_ref_u8_ref_bool_ref> {
    #[inline]
    pub unsafe fn call_c335(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<FuzzBinopOp, tuple_u8_ref_u8_ref_bool_ref>::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_31b0f((*this).print_one, Is);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<FuzzBinopOp, tuple_u8_ref_u8_ref_bool_ref>::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_07d1e((*this).print_one, Is_2);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<FuzzBinopOp, tuple_u8_ref_u8_ref_bool_ref>::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_91922((*this).print_one, Is_3);
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_618<FuzzExtMulPairwiseOp, tuple_WasmOpcode_ref_2ed7> {
    #[inline]
    pub unsafe fn call_7e06(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
        Is_4: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<FuzzExtMulPairwiseOp, tuple_WasmOpcode_ref_2ed7>::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_d7ca1((*this).print_one, Is);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<FuzzExtMulPairwiseOp, tuple_WasmOpcode_ref_2ed7>::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_8ff82((*this).print_one, Is_2);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<FuzzExtMulPairwiseOp, tuple_WasmOpcode_ref_2ed7>::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_72787((*this).print_one, Is_3);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<FuzzExtMulPairwiseOp, tuple_WasmOpcode_ref_2ed7>::internal_call_integral_constant_usize_3_integral_constant_usize_3_const_610_ae693((*this).print_one, Is_4);
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_618<FuzzExtMulPairwiseTree, tuple_6b53> {
    #[inline]
    pub unsafe fn call_0a67(
        this: *const Self,
        Is: integral_constant<usize>,
        Is_2: integral_constant<usize>,
        Is_3: integral_constant<usize>,
        Is_4: integral_constant<usize>,
        Is_5: integral_constant<usize>,
        Is_6: integral_constant<usize>,
        Is_7: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<FuzzExtMulPairwiseTree, tuple_6b53>::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_3c9b5((*this).print_one, Is);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<FuzzExtMulPairwiseTree, tuple_6b53>::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_0f0ef((*this).print_one, Is_2);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<FuzzExtMulPairwiseTree, tuple_6b53>::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_610_d9cf6((*this).print_one, Is_3);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<FuzzExtMulPairwiseTree, tuple_6b53>::internal_call_integral_constant_usize_3_integral_constant_usize_3_const_610_eb19e((*this).print_one, Is_4);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<FuzzExtMulPairwiseTree, tuple_6b53>::internal_call_integral_constant_usize_4_integral_constant_usize_4_const_610_a406e((*this).print_one, Is_5);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<FuzzExtMulPairwiseTree, tuple_6b53>::internal_call_integral_constant_usize_5_integral_constant_usize_5_const_610_9666e((*this).print_one, Is_6);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<FuzzExtMulPairwiseTree, tuple_6b53>::internal_call_integral_constant_usize_6_integral_constant_usize_6_const_610_07d2a((*this).print_one, Is_7);
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_ArrayType_Lambda_618 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_618_97b56(
        this: *const Self,
        Is: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_ArrayType_Lambda_610::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_b4ed2((*this).print_one, Is);
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_618<FieldType, tuple_ValType_ref_bool_ref> {
    #[inline]
    pub unsafe fn call_3186(this: *const Self, Is: integral_constant<usize>, Is_2: integral_constant<usize>) {
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<FieldType, tuple_ValType_ref_bool_ref>::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_fef2a((*this).print_one, Is);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<FieldType, tuple_ValType_ref_bool_ref>::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_d0307((*this).print_one, Is_2);
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_618<FunctionType, tuple_7b50> {
    #[inline]
    pub unsafe fn call_a280(this: *const Self, Is: integral_constant<usize>, Is_2: integral_constant<usize>) {
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<FunctionType, tuple_7b50>::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_f59db((*this).print_one, Is);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<FunctionType, tuple_7b50>::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_0d330((*this).print_one, Is_2);
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_NumType_Lambda_618 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_618_abcec(
        this: *const Self,
        Is: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinter_PrintUserValue_NumType_Lambda_610::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_8c297((*this).print_one, Is);
    }
}

impl AutodetectAggregatePrinter_PrintUserValue_Lambda_618<RecursionGroup, tuple_vector_SubType_ref_bool_ref> {
    #[inline]
    pub unsafe fn call_32e2(this: *const Self, Is: integral_constant<usize>, Is_2: integral_constant<usize>) {
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<RecursionGroup, tuple_vector_SubType_ref_bool_ref>::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_610_57c09((*this).print_one, Is);
        AutodetectAggregatePrinter_PrintUserValue_Lambda_610::<RecursionGroup, tuple_vector_SubType_ref_bool_ref>::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_610_a100c((*this).print_one, Is_2);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnknownPrinter {
    pub _empty: u8,
}

impl UnknownPrinter {
    #[inline]
    pub unsafe fn PrintUserValue<T: Copy>(this: *mut Self, v: *const T, out: FormatRawSink, mode: PrintMode) {
        if mode == print_mode::kHumanReadable {
            // Some standard types have operator<<.
        }
        Format(out, &FormatSpecTemplate::new(c"<unprintable value>".as_ptr()));
    }
}

/// Return a best effort printer for type `T`.
/// This is useful for cases where the domain can't figure out how to print the
/// value.
/// It implements a good printer for common known types and fallbacks to an
/// "unknown" printer to prevent compile time errors.
pub unsafe fn internal_AutodetectTypePrinter_658_d6e31() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn internal_AutodetectTypePrinter_658_46841() -> IntegralPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    IntegralPrinter { _empty: 0 }
}

pub unsafe fn internal_AutodetectTypePrinter_658_c09b9() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn internal_AutodetectTypePrinter_658_ad147() -> StringPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    StringPrinter { _empty: 0 }
}

pub unsafe fn internal_AutodetectTypePrinter_658_23bff() -> CustomPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    CustomPrinter { _empty: 0 }
}

pub unsafe fn AutodetectTypePrinter_f64() -> FloatingPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    FloatingPrinter { _empty: 0 }
}

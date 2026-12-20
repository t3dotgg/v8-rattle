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
// From third_party/fuzztest/src/fuzztest/internal/domains/serialization_helpers.h

use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{optional_i32, optional_string, optional_usize};
use crate::src::copies::lib::__optional::optional::{
    optional_Flag, optional_array_u8_16, optional_bool, optional_f64, optional_u32, optional_u8,
};
use crate::src::copies::lib::__type_traits::integral_constant::{
    integral_constant_usize_0, integral_constant_usize_1, integral_constant_usize_2, integral_constant_usize_3,
    integral_constant_usize_4,
};
use crate::src::copies::lib::__utility::in_place::{in_place_index_0, in_place_index_1, in_place_index_2, in_place_index_3};
use crate::src::copies::lib::tuple::{get_0_bool_1094, get_0_i32_1094, get_0_u32_1094, tuple_bool, tuple_i32, tuple_u32};
use crate::test_::unittests::copies::lib::__optional::optional::{
    optional_084a, optional_13db, optional_1494, optional_18f4, optional_1b9b, optional_1c55, optional_1eb2,
    optional_226f, optional_233b, optional_2439, optional_2562, optional_2a9b, optional_2e7d, optional_33b6,
    optional_364b, optional_36eb, optional_3f1c, optional_41ab, optional_4c16, optional_5011, optional_501c,
    optional_581d, optional_59f0, optional_6695, optional_68f1, optional_6b4b, optional_6cb5, optional_7039,
    optional_720b, optional_726f, optional_7321, optional_73e7, optional_7ca1, optional_81f6, optional_837a,
    optional_91ca, optional_9680, optional_ASTNode, optional_CopyableAny, optional_ElementOfImplCorpusType,
    optional_Span_const_IRObject, optional_a48c, optional_a58a, optional_array_i32_4, optional_b333, optional_b3f1,
    optional_bd5e, optional_c6bf, optional_d8ef, optional_dc40, optional_de5d, optional_e6e0, optional_ed23,
    optional_f4fa, optional_i8, optional_list_CopyableAny, optional_list_ElementOfImplCorpusType, optional_list_i32,
    optional_list_tuple_i8, optional_list_tuple_string_CopyableAny, optional_tuple_CopyableAny,
    optional_tuple_CopyableAny_CopyableAny, optional_tuple_ElementOfImplCorpusType,
    optional_tuple_ElementOfImplCorpusType_u8, optional_tuple_array_i32_4, optional_tuple_bool, optional_tuple_f64,
    optional_tuple_i32, optional_tuple_i32_i32_tuple_i32, optional_tuple_i8, optional_tuple_list_CopyableAny,
    optional_tuple_list_i32_list_i32, optional_tuple_string, optional_tuple_string_CopyableAny,
    optional_tuple_tuple_CopyableAny, optional_tuple_u32, optional_tuple_u8_ElementOfImplCorpusType,
    optional_tuple_variant_Flag_Flag, optional_variant_Flag_Flag, optional_vector_u16, optional_vector_u8,
};
use crate::test_::unittests::copies::lib::__type_traits::integral_constant::{
    integral_constant_usize_10, integral_constant_usize_11, integral_constant_usize_12, integral_constant_usize_5,
    integral_constant_usize_6, integral_constant_usize_7, integral_constant_usize_8, integral_constant_usize_9,
};
use crate::test_::unittests::copies::lib::__vector::vector::vector_IRObject;
use crate::test_::unittests::copies::lib::tuple::{
    get_0_0147, get_0_02d5, get_0_02e6, get_0_05b2, get_0_0957, get_0_0af7, get_0_1319, get_0_25bd, get_0_3260,
    get_0_3660, get_0_3c26, get_0_3ec2, get_0_3f3c, get_0_4475, get_0_4746, get_0_4cb4, get_0_4e5b, get_0_50cd,
    get_0_5239, get_0_5251, get_0_5284, get_0_53bc, get_0_53f6, get_0_59d6, get_0_5aa3, get_0_5d6d, get_0_61f6,
    get_0_64e6, get_0_6907, get_0_6ab7, get_0_6b59, get_0_6cd7, get_0_6dc3, get_0_6e4e, get_0_7066, get_0_7140,
    get_0_7208, get_0_767f, get_0_77bb, get_0_7aeb, get_0_7dbe, get_0_8a2e, get_0_92a4, get_0_9799, get_0_9a9c,
    get_0_ASTNode_bb29, get_0_ArbitraryImpl_bool_1094, get_0_ArbitraryImpl_f64_1094, get_0_ArbitraryImpl_string_1094,
    get_0_ArbitraryImpl_u32_1094, get_0_CopyableAny_1094, get_0_CopyableAny_63fe, get_0_CopyableAny_9bd6,
    get_0_CopyableAny_CopyableAny_1094, get_0_Domain_Simd128_1487, get_0_Domain_Simd128_Domain_Simd128_1094,
    get_0_Domain_Simd128_d622, get_0_Domain_Value_1094, get_0_Domain_Value_5c01, get_0_Domain_Value_9943,
    get_0_ElementOfImplCorpusType_1094, get_0_ElementOfImplCorpusType_u8_1094, get_0_ElementOfImpl_ValueType_1094,
    get_0_InRangeImpl_i32_1094, get_0_InRangeImpl_i8_1094, get_0_InRangeImpl_i8_7e27,
    get_0_MapImpl_fn_Domain_Value_1094, get_0_a029, get_0_a250, get_0_abc4, get_0_ad42, get_0_array_i32_4_1094,
    get_0_b095, get_0_b09e, get_0_b11b, get_0_b206, get_0_b7ff, get_0_bea3, get_0_c0c3, get_0_c41f, get_0_c635,
    get_0_d404, get_0_d9c5, get_0_daad, get_0_df2e, get_0_e12d, get_0_e134, get_0_e185, get_0_ee87, get_0_ee93,
    get_0_f649, get_0_f64_1094, get_0_f8ac, get_0_f986, get_0_i32_i32_tuple_i32_1094, get_0_i8_1094,
    get_0_list_CopyableAny_1094, get_0_list_i32_list_i32_1094, get_0_list_tuple_string_CopyableAny_1094,
    get_0_string_1094, get_0_string_CopyableAny_1094, get_0_tuple_CopyableAny_1094,
    get_0_tuple_ElementOfImplCorpusType_1094, get_0_u8_ElementOfImplCorpusType_1094, get_0_variant_Flag_Flag_1094,
    get_10_8879, get_10_8c26, get_10_d1a0, get_10_d6cb, get_11_334e, get_11_4729, get_11_54af, get_11_9edb,
    get_12_0558, get_12_f33a, get_1_0723, get_1_0c85, get_1_1258, get_1_19e0, get_1_20a1, get_1_2199, get_1_3751,
    get_1_3ebc, get_1_3fad, get_1_449c, get_1_479c, get_1_4cda, get_1_56f3, get_1_5ac0, get_1_5fd1, get_1_61b6,
    get_1_61c8, get_1_6275, get_1_6458, get_1_6af0, get_1_6bed, get_1_7298, get_1_73ea, get_1_790e, get_1_827e,
    get_1_898d, get_1_899d, get_1_9afa, get_1_ASTNode_e8f0, get_1_CopyableAny_3d05, get_1_CopyableAny_CopyableAny_1094,
    get_1_CopyableAny_a65b, get_1_Domain_Simd128_03b1, get_1_Domain_Simd128_Domain_Simd128_1094,
    get_1_Domain_Simd128_a72e, get_1_Domain_Value_66cb, get_1_Domain_Value_d1a0, get_1_ElementOfImplCorpusType_u8_1094,
    get_1_InRangeImpl_i8_e73b, get_1_a27b, get_1_a758, get_1_ab47, get_1_ac2d, get_1_b1f6, get_1_b573, get_1_b668,
    get_1_b959, get_1_bdd0, get_1_c00a, get_1_c1e8, get_1_c3d3, get_1_cdbe, get_1_d0df, get_1_d4ce, get_1_e1f2,
    get_1_e4cc, get_1_e5be, get_1_e790, get_1_ee9c, get_1_f4eb, get_1_f527, get_1_fbf6, get_1_fd32,
    get_1_i32_i32_tuple_i32_1094, get_1_list_i32_list_i32_1094, get_1_string_CopyableAny_1094,
    get_1_u8_ElementOfImplCorpusType_1094, get_2_025d, get_2_0859, get_2_0a6d, get_2_0b3f, get_2_1312, get_2_13a2,
    get_2_21da, get_2_23cf, get_2_39d7, get_2_4561, get_2_5215, get_2_5441, get_2_59c0, get_2_7695, get_2_8a2d,
    get_2_9b30, get_2_9c2a, get_2_9dac, get_2_9ead, get_2_ASTNode_0935, get_2_CopyableAny_090c, get_2_CopyableAny_9e14,
    get_2_Domain_Simd128_1e1c, get_2_Domain_Simd128_d6ff, get_2_Domain_Value_4779, get_2_Domain_Value_eee4, get_2_a062,
    get_2_a49b, get_2_a6d9, get_2_a94e, get_2_ae75, get_2_b0b8, get_2_b233, get_2_bccc, get_2_c3a2, get_2_d332,
    get_2_e3c6, get_2_e4ae, get_2_e70c, get_2_fa6f, get_2_i32_i32_tuple_i32_1094, get_3_1b65, get_3_2d1d, get_3_2e56,
    get_3_3721, get_3_461a, get_3_5322, get_3_6ebc, get_3_7d1f, get_3_833b, get_3_91ac, get_3_9fae,
    get_3_CopyableAny_6bc6, get_3_Domain_Simd128_d13d, get_3_Domain_Value_3fed, get_3_a970, get_3_aaa3, get_3_ae0a,
    get_3_b580, get_3_b773, get_3_c155, get_3_c99d, get_4_10ca, get_4_285a, get_4_3452, get_4_4b1b, get_4_831a,
    get_4_b96d, get_4_c576, get_4_da6a, get_5_2d55, get_5_546b, get_5_81ba, get_5_82a9, get_5_c81b, get_5_cf17,
    get_6_9ded, get_6_da95, get_6_e58f, get_6_ebc7, get_6_fbc9, get_6_fc7d, get_7_24c7, get_7_2b99, get_7_7e39,
    get_7_b030, get_7_e085, get_7_fa9e, get_8_2551, get_8_62d7, get_8_9065, get_8_9a93, get_8_a351, get_8_be3d,
    get_9_2301, get_9_2ea2, get_9_81a5, get_9_b322, tuple_0142, tuple_03e4, tuple_043d, tuple_07ea, tuple_0e87,
    tuple_1705, tuple_1b51, tuple_2094, tuple_225c, tuple_243e, tuple_28e7, tuple_292b, tuple_3512, tuple_38d3,
    tuple_3ebf, tuple_4141, tuple_4461, tuple_44cc, tuple_471e, tuple_47a8, tuple_4b37, tuple_4e98, tuple_5087,
    tuple_59c5, tuple_59cb, tuple_59d1, tuple_5abf, tuple_5bd2, tuple_6925, tuple_6aaf, tuple_7018, tuple_71c3,
    tuple_774c, tuple_7caf, tuple_8356, tuple_8365, tuple_8723, tuple_8976, tuple_8e48, tuple_8f7e, tuple_96b6,
    tuple_993b, tuple_9af5, tuple_ASTNode_CopyableAny_CopyableAny, tuple_ArbitraryImpl_bool, tuple_ArbitraryImpl_f64,
    tuple_ArbitraryImpl_string, tuple_ArbitraryImpl_u32, tuple_ArbitraryImpl_u8_f46a, tuple_CopyableAny,
    tuple_CopyableAny_7dda, tuple_CopyableAny_CopyableAny, tuple_CopyableAny_aefe, tuple_Domain_Simd128_4860,
    tuple_Domain_Simd128_7bfc, tuple_Domain_Simd128_Domain_Simd128, tuple_Domain_Value, tuple_Domain_Value_6703,
    tuple_Domain_Value_85b8, tuple_ElementOfImplCorpusType, tuple_ElementOfImplCorpusType_u8,
    tuple_ElementOfImpl_ValueType, tuple_InRangeImpl_i32, tuple_InRangeImpl_i32_64c0, tuple_InRangeImpl_i8,
    tuple_InRangeImpl_i8_ElementOfImpl_i8, tuple_MapImpl_fn_Domain_Value, tuple_a178, tuple_a17c, tuple_a93c,
    tuple_aa9f, tuple_array_i32_4, tuple_b07b, tuple_b38f, tuple_c0c3, tuple_c189, tuple_c20e, tuple_cefd, tuple_cfb6,
    tuple_d730, tuple_d73d, tuple_dfb1, tuple_e0ae, tuple_e332, tuple_e635, tuple_e895, tuple_ea4e, tuple_ead1,
    tuple_f4d3, tuple_f5b0, tuple_f64, tuple_f893, tuple_fb12, tuple_fff1, tuple_i32_i32_tuple_i32, tuple_i8,
    tuple_list_CopyableAny, tuple_list_i32_list_i32, tuple_list_tuple_string_CopyableAny, tuple_string,
    tuple_string_CopyableAny, tuple_tuple_CopyableAny, tuple_tuple_ElementOfImplCorpusType,
    tuple_u8_ElementOfImplCorpusType, tuple_variant_Flag_Flag,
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
    variant_ElementOfImplCorpusType_u32, variant_Flag_Flag, variant_d3fa, variant_e1d0, variant_ede0,
    variant_i8_ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl_ArrayType_1_e6c3, AggregateOfImpl_FieldType_1_661c, AggregateOfImpl_FunctionType_1_8b68,
    AggregateOfImpl_ModuleGraphSpec_b23a, AggregateOfImpl_NumType_1_7ad2, AggregateOfImpl_RecursionGroup_1_5817,
    AggregateOfImpl_StructType_1_323a, AggregateOfImpl_ThenExportSpec_1_e32b, AggregateOfImpl_array_Simd128_2_fa4c,
    AggregateOfImpl_array_Simd128_3_fe02, AggregateOfImpl_array_Simd128_4_f915, AggregateOfImpl_array_i32_4_0_8b08,
    AggregateOfImpl_array_u8_16_0_89f1,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    ContainerOfImplBase_0466, ContainerOfImplBase_128c, ContainerOfImplBase_2a4c, ContainerOfImplBase_3040,
    ContainerOfImplBase_3ae1, ContainerOfImplBase_4c38, ContainerOfImplBase_4c63, ContainerOfImplBase_69ee,
    ContainerOfImplBase_72c1, ContainerOfImplBase_7eda, ContainerOfImplBase_7ef9, ContainerOfImplBase_806d,
    ContainerOfImplBase_80f1, ContainerOfImplBase_89a0, ContainerOfImplBase_911b, ContainerOfImplBase_9389,
    ContainerOfImplBase_c3e7, ContainerOfImplBase_d4a7, ContainerOfImplBase_db18, ContainerOfImplBase_eb73,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{
    Domain_Flags, Domain_Float32, Domain_FuzzExtMulPairwiseTree, Domain_Simd128, Domain_Value, Domain_vector_u16,
    Domain_vector_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase_1128, DomainBase_ArbitraryImpl_bool_bool, DomainBase_ArbitraryImpl_f64_f64,
    DomainBase_ArbitraryImpl_i32_i32, DomainBase_ArbitraryImpl_u32_u32, DomainBase_ArbitraryImpl_u8_u8,
    DomainBase_InRangeImpl_i32_i32, DomainBase_InRangeImpl_i8_i8, DomainBase_InRangeImpl_u32_u32,
    DomainBase_InRangeImpl_u8_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl_DefaultExportKind, ElementOfImpl_DriverActionKind, ElementOfImpl_EdgeKind,
    ElementOfImpl_FuzzExtMulPairwiseTree, ElementOfImpl_GenericKind, ElementOfImpl_Nullability, ElementOfImpl_OpKind,
    ElementOfImpl_SharedFlag, ElementOfImpl_ThenSettleKind, ElementOfImpl_ValueType, ElementOfImpl_WasmOpcode,
    ElementOfImpl_WrapperKind, ElementOfImpl_bool, ElementOfImpl_i32, ElementOfImpl_i8, ElementOfImpl_u32,
    ElementOfImpl_vector_u16, ElementOfImpl_vector_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl_vector_FuzzBinopOp;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::InGrammarImpl_PatternNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl_Lambda_3383, MapImpl_Lambda_5faa, MapImpl_Lambda_InRangeImpl_i32, MapImpl_Lambda_e246, MapImpl_Lambda_e38c,
    MapImpl_fn_9d1d, MapImpl_fn_Domain_Value, MapImpl_fn_fb3d,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImpl_2538, OneOfImpl_9ab7, OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8, OneOfImpl_a0e3, OneOfImpl_bebd,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImpl_53a7, VariantOfImpl_8c94, VariantOfImpl_fd79,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    internal_ApplyIndex_12_Lambda_Lambda_54_3eb8a, internal_ApplyIndex_12_Lambda_Lambda_54_e393a,
    internal_ApplyIndex_13_Lambda_Lambda_54_42d1f, internal_ApplyIndex_13_Lambda_Lambda_54_9f555,
    internal_ApplyIndex_1_Lambda_Lambda_54_0058b, internal_ApplyIndex_1_Lambda_Lambda_54_0a901,
    internal_ApplyIndex_1_Lambda_Lambda_54_0cd12, internal_ApplyIndex_1_Lambda_Lambda_54_12a82,
    internal_ApplyIndex_1_Lambda_Lambda_54_24414, internal_ApplyIndex_1_Lambda_Lambda_54_2570f,
    internal_ApplyIndex_1_Lambda_Lambda_54_26acd, internal_ApplyIndex_1_Lambda_Lambda_54_28a0b,
    internal_ApplyIndex_1_Lambda_Lambda_54_2ecb1, internal_ApplyIndex_1_Lambda_Lambda_54_3749c,
    internal_ApplyIndex_1_Lambda_Lambda_54_3a567, internal_ApplyIndex_1_Lambda_Lambda_54_3b12a,
    internal_ApplyIndex_1_Lambda_Lambda_54_3b745, internal_ApplyIndex_1_Lambda_Lambda_54_463c2,
    internal_ApplyIndex_1_Lambda_Lambda_54_4d85c, internal_ApplyIndex_1_Lambda_Lambda_54_50b76,
    internal_ApplyIndex_1_Lambda_Lambda_54_5708b, internal_ApplyIndex_1_Lambda_Lambda_54_5e016,
    internal_ApplyIndex_1_Lambda_Lambda_54_60bb4, internal_ApplyIndex_1_Lambda_Lambda_54_74a64,
    internal_ApplyIndex_1_Lambda_Lambda_54_74fcf, internal_ApplyIndex_1_Lambda_Lambda_54_7d2f4,
    internal_ApplyIndex_1_Lambda_Lambda_54_87c00, internal_ApplyIndex_1_Lambda_Lambda_54_895bb,
    internal_ApplyIndex_1_Lambda_Lambda_54_8b0ea, internal_ApplyIndex_1_Lambda_Lambda_54_8d840,
    internal_ApplyIndex_1_Lambda_Lambda_54_91c46, internal_ApplyIndex_1_Lambda_Lambda_54_9548b,
    internal_ApplyIndex_1_Lambda_Lambda_54_a7080, internal_ApplyIndex_1_Lambda_Lambda_54_ab234,
    internal_ApplyIndex_1_Lambda_Lambda_54_ab7aa, internal_ApplyIndex_1_Lambda_Lambda_54_ac49c,
    internal_ApplyIndex_1_Lambda_Lambda_54_b5ab7, internal_ApplyIndex_1_Lambda_Lambda_54_b7fe7,
    internal_ApplyIndex_1_Lambda_Lambda_54_b9d70, internal_ApplyIndex_1_Lambda_Lambda_54_c6c38,
    internal_ApplyIndex_1_Lambda_Lambda_54_c7fb7, internal_ApplyIndex_1_Lambda_Lambda_54_d278d,
    internal_ApplyIndex_1_Lambda_Lambda_54_d9985, internal_ApplyIndex_1_Lambda_Lambda_54_eaff2,
    internal_ApplyIndex_1_Lambda_Lambda_54_f0ff2, internal_ApplyIndex_1_Lambda_Lambda_54_fafcd,
    internal_ApplyIndex_2_Lambda_Lambda_54_1860a, internal_ApplyIndex_2_Lambda_Lambda_54_1c9cf,
    internal_ApplyIndex_2_Lambda_Lambda_54_2c676, internal_ApplyIndex_2_Lambda_Lambda_54_2c6b1,
    internal_ApplyIndex_2_Lambda_Lambda_54_371ef, internal_ApplyIndex_2_Lambda_Lambda_54_42fe4,
    internal_ApplyIndex_2_Lambda_Lambda_54_57e34, internal_ApplyIndex_2_Lambda_Lambda_54_584ea,
    internal_ApplyIndex_2_Lambda_Lambda_54_623e3, internal_ApplyIndex_2_Lambda_Lambda_54_779b0,
    internal_ApplyIndex_2_Lambda_Lambda_54_90329, internal_ApplyIndex_2_Lambda_Lambda_54_93d9b,
    internal_ApplyIndex_2_Lambda_Lambda_54_d232e, internal_ApplyIndex_2_Lambda_Lambda_54_d8c95,
    internal_ApplyIndex_2_Lambda_Lambda_54_dc855, internal_ApplyIndex_2_Lambda_Lambda_54_ea7c5,
    internal_ApplyIndex_2_Lambda_Lambda_54_f1986, internal_ApplyIndex_2_Lambda_Lambda_54_fd799,
    internal_ApplyIndex_3_Lambda_Lambda_54_0768c, internal_ApplyIndex_3_Lambda_Lambda_54_1546e,
    internal_ApplyIndex_3_Lambda_Lambda_54_248e4, internal_ApplyIndex_3_Lambda_Lambda_54_27c52,
    internal_ApplyIndex_3_Lambda_Lambda_54_35667, internal_ApplyIndex_3_Lambda_Lambda_54_3aa8f,
    internal_ApplyIndex_3_Lambda_Lambda_54_40b80, internal_ApplyIndex_3_Lambda_Lambda_54_48383,
    internal_ApplyIndex_3_Lambda_Lambda_54_4b678, internal_ApplyIndex_3_Lambda_Lambda_54_6c986,
    internal_ApplyIndex_3_Lambda_Lambda_54_b6215, internal_ApplyIndex_3_Lambda_Lambda_54_bb55f,
    internal_ApplyIndex_3_Lambda_Lambda_54_bb702, internal_ApplyIndex_3_Lambda_Lambda_54_d15f6,
    internal_ApplyIndex_3_Lambda_Lambda_54_e0891, internal_ApplyIndex_3_Lambda_Lambda_54_e141e,
    internal_ApplyIndex_3_Lambda_Lambda_54_e40d1, internal_ApplyIndex_3_Lambda_Lambda_54_e8532,
    internal_ApplyIndex_4_Lambda_Lambda_54_1cb67, internal_ApplyIndex_4_Lambda_Lambda_54_4ff0c,
    internal_ApplyIndex_4_Lambda_Lambda_54_55eda, internal_ApplyIndex_4_Lambda_Lambda_54_5b275,
    internal_ApplyIndex_4_Lambda_Lambda_54_6adf7, internal_ApplyIndex_4_Lambda_Lambda_54_a1373,
    internal_ApplyIndex_4_Lambda_Lambda_54_b04c8, internal_ApplyIndex_4_Lambda_Lambda_54_b3a08,
    internal_ApplyIndex_4_Lambda_Lambda_54_d6606, internal_ApplyIndex_4_Lambda_Lambda_54_e6192,
    internal_ApplyIndex_5_Lambda_Lambda_54_d2ee5, internal_ApplyIndex_5_Lambda_Lambda_54_d9c00,
    internal_ApplyIndex_9_Lambda_Lambda_54_0daf8, internal_ApplyIndex_9_Lambda_Lambda_54_e190d,
    internal_Switch_2_Lambda_usize_Lambda_63_1d85d, internal_Switch_2_Lambda_usize_Lambda_63_317fa,
    internal_Switch_2_Lambda_usize_Lambda_63_354ff, internal_Switch_2_Lambda_usize_Lambda_63_5891e,
    internal_Switch_2_Lambda_usize_Lambda_63_5da49, internal_Switch_2_Lambda_usize_Lambda_63_82509,
    internal_Switch_2_Lambda_usize_Lambda_63_b91d1, internal_Switch_2_Lambda_usize_Lambda_63_b9247,
    internal_Switch_2_Lambda_usize_Lambda_63_c37d4, internal_Switch_2_Lambda_usize_Lambda_63_d0126,
    internal_Switch_2_Lambda_usize_Lambda_63_d13ce, internal_Switch_2_Lambda_usize_Lambda_63_d5f05,
    internal_Switch_2_Lambda_usize_Lambda_63_d6f45, internal_Switch_2_Lambda_usize_Lambda_63_e028d,
    internal_Switch_2_Lambda_usize_Lambda_63_ef739, internal_Switch_2_Lambda_usize_Lambda_63_f030f,
    internal_Switch_3_Lambda_usize_Lambda_63_2aaaa, internal_Switch_3_Lambda_usize_Lambda_63_3a353,
    internal_Switch_3_Lambda_usize_Lambda_63_768df, internal_Switch_3_Lambda_usize_Lambda_63_7cb3b,
    internal_Switch_3_Lambda_usize_Lambda_63_92790, internal_Switch_3_Lambda_usize_Lambda_63_c80e2,
    internal_Switch_4_Lambda_usize_Lambda_63_1ce22, internal_Switch_4_Lambda_usize_Lambda_63_c4515,
    internal_Switch_4_Lambda_usize_Lambda_63_c841b, internal_Switch_4_Lambda_usize_Lambda_63_da3b7,
    internal_Switch_4_Lambda_usize_Lambda_63_f75a2, internal_Switch_4_Lambda_usize_Lambda_63_f9894,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;

pub unsafe fn SerializeWithDomainVariant_Domain_Value_3917(
    ret: *mut IRObject,
    domains: *const tuple_Domain_Value_85b8,
    v: *const variant_CopyableAny_dc04,
) {
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
    {
        rt::temp!(t_1, IRObject);
        IRObject::FromCorpus_usize(t_1.p(), variant_CopyableAny_dc04::index(v));
        vector_IRObject::push_back(subs, t_1.live());
    }
    internal_Switch_4_Lambda_usize_Lambda_63_f75a2(
        variant_CopyableAny_dc04::index(v),
        SerializeWithDomainVariant_Domain_Value_3917_Lambda { subs, domains, v },
    );
    _obj.forget();
}

pub unsafe fn SerializeWithDomainVariant_Domain_Value_8e85(
    ret: *mut IRObject,
    domains: *const tuple_Domain_Value_6703,
    v: *const variant_CopyableAny_f486,
) {
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
    {
        rt::temp!(t_1, IRObject);
        IRObject::FromCorpus_usize(t_1.p(), variant_CopyableAny_f486::index(v));
        vector_IRObject::push_back(subs, t_1.live());
    }
    internal_Switch_3_Lambda_usize_Lambda_63_92790(
        variant_CopyableAny_f486::index(v),
        SerializeWithDomainVariant_Domain_Value_8e85_Lambda { subs, domains, v },
    );
    _obj.forget();
}

pub unsafe fn SerializeWithDomainVariant_857d(ret: *mut IRObject, domains: *const tuple_5087, v: *const variant_00fe) {
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
    {
        rt::temp!(t_1, IRObject);
        IRObject::FromCorpus_usize(t_1.p(), variant_00fe::index(v));
        vector_IRObject::push_back(subs, t_1.live());
    }
    internal_Switch_3_Lambda_usize_Lambda_63_3a353(
        variant_00fe::index(v),
        SerializeWithDomainVariant_857d_Lambda { subs, domains, v },
    );
    _obj.forget();
}

pub unsafe fn SerializeWithDomainVariant_b2eb(ret: *mut IRObject, domains: *const tuple_4461, v: *const variant_09ab) {
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
    {
        rt::temp!(t_1, IRObject);
        IRObject::FromCorpus_usize(t_1.p(), variant_09ab::index(v));
        vector_IRObject::push_back(subs, t_1.live());
    }
    internal_Switch_2_Lambda_usize_Lambda_63_d6f45(
        variant_09ab::index(v),
        SerializeWithDomainVariant_b2eb_Lambda { subs, domains, v },
    );
    _obj.forget();
}

pub unsafe fn SerializeWithDomainVariant_903d(ret: *mut IRObject, domains: *const tuple_3512, v: *const variant_37e9) {
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
    {
        rt::temp!(t_1, IRObject);
        IRObject::FromCorpus_usize(t_1.p(), variant_37e9::index(v));
        vector_IRObject::push_back(subs, t_1.live());
    }
    internal_Switch_2_Lambda_usize_Lambda_63_1d85d(
        variant_37e9::index(v),
        SerializeWithDomainVariant_903d_Lambda { subs, domains, v },
    );
    _obj.forget();
}

pub unsafe fn SerializeWithDomainVariant_99d0(
    ret: *mut IRObject,
    domains: *const tuple_0142,
    v: *const variant_Flag_Flag,
) {
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
    {
        rt::temp!(t_1, IRObject);
        IRObject::FromCorpus_usize(t_1.p(), (*v).index());
        vector_IRObject::push_back(subs, t_1.live());
    }
    internal_Switch_2_Lambda_usize_Lambda_63_354ff(
        (*v).index(),
        SerializeWithDomainVariant_99d0_Lambda { subs, domains, v },
    );
    _obj.forget();
}

pub unsafe fn SerializeWithDomainVariant_3f0b(
    ret: *mut IRObject,
    domains: *const tuple_043d,
    v: *const variant_ElementOfImplCorpusType_i32,
) {
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
    {
        rt::temp!(t_1, IRObject);
        IRObject::FromCorpus_usize(t_1.p(), (*v).index());
        vector_IRObject::push_back(subs, t_1.live());
    }
    internal_Switch_2_Lambda_usize_Lambda_63_d5f05(
        (*v).index(),
        SerializeWithDomainVariant_3f0b_Lambda { subs, domains, v },
    );
    _obj.forget();
}

pub unsafe fn SerializeWithDomainVariant_e74e(ret: *mut IRObject, domains: *const tuple_28e7, v: *const variant_d3fa) {
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
    {
        rt::temp!(t_1, IRObject);
        IRObject::FromCorpus_usize(t_1.p(), variant_d3fa::index(v));
        vector_IRObject::push_back(subs, t_1.live());
    }
    internal_Switch_4_Lambda_usize_Lambda_63_f9894(
        variant_d3fa::index(v),
        SerializeWithDomainVariant_e74e_Lambda { subs, domains, v },
    );
    _obj.forget();
}

pub unsafe fn SerializeWithDomainVariant_9de9(ret: *mut IRObject, domains: *const tuple_e332, v: *const variant_e1d0) {
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
    {
        rt::temp!(t_1, IRObject);
        IRObject::FromCorpus_usize(t_1.p(), variant_e1d0::index(v));
        vector_IRObject::push_back(subs, t_1.live());
    }
    internal_Switch_4_Lambda_usize_Lambda_63_c841b(
        variant_e1d0::index(v),
        SerializeWithDomainVariant_9de9_Lambda { subs, domains, v },
    );
    _obj.forget();
}

pub unsafe fn SerializeWithDomainVariant_e9c3(
    ret: *mut IRObject,
    domains: *const tuple_03e4,
    v: *const variant_ElementOfImplCorpusType_u32,
) {
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
    {
        rt::temp!(t_1, IRObject);
        IRObject::FromCorpus_usize(t_1.p(), (*v).index());
        vector_IRObject::push_back(subs, t_1.live());
    }
    internal_Switch_2_Lambda_usize_Lambda_63_b9247(
        (*v).index(),
        SerializeWithDomainVariant_e9c3_Lambda { subs, domains, v },
    );
    _obj.forget();
}

pub unsafe fn SerializeWithDomainVariant_9db2(ret: *mut IRObject, domains: *const tuple_8f7e, v: *const variant_ede0) {
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
    {
        rt::temp!(t_1, IRObject);
        IRObject::FromCorpus_usize(t_1.p(), variant_ede0::index(v));
        vector_IRObject::push_back(subs, t_1.live());
    }
    internal_Switch_3_Lambda_usize_Lambda_63_7cb3b(
        variant_ede0::index(v),
        SerializeWithDomainVariant_9db2_Lambda { subs, domains, v },
    );
    _obj.forget();
}

pub unsafe fn SerializeWithDomainVariant_f266(
    ret: *mut IRObject,
    domains: *const tuple_fb12,
    v: *const variant_ElementOfImplCorpusType_u32,
) {
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
    {
        rt::temp!(t_1, IRObject);
        IRObject::FromCorpus_usize(t_1.p(), (*v).index());
        vector_IRObject::push_back(subs, t_1.live());
    }
    internal_Switch_2_Lambda_usize_Lambda_63_5da49(
        (*v).index(),
        SerializeWithDomainVariant_f266_Lambda { subs, domains, v },
    );
    _obj.forget();
}

pub unsafe fn SerializeWithDomainVariant_InRangeImpl_i8_ElementOfImpl_i8(
    ret: *mut IRObject,
    domains: *const tuple_InRangeImpl_i8_ElementOfImpl_i8,
    v: *const variant_i8_ElementOfImplCorpusType,
) {
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
    {
        rt::temp!(t_1, IRObject);
        IRObject::FromCorpus_usize(t_1.p(), (*v).index());
        vector_IRObject::push_back(subs, t_1.live());
    }
    internal_Switch_2_Lambda_usize_Lambda_63_82509(
        (*v).index(),
        SerializeWithDomainVariant_InRangeImpl_i8_ElementOfImpl_i8_Lambda { subs, domains, v },
    );
    _obj.forget();
}

pub unsafe fn SerializeWithDomainVariant_e524(ret: *mut IRObject, domains: *const tuple_ea4e, v: *const variant_1f78) {
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
    {
        rt::temp!(t_1, IRObject);
        IRObject::FromCorpus_usize(t_1.p(), variant_1f78::index(v));
        vector_IRObject::push_back(subs, t_1.live());
    }
    internal_Switch_2_Lambda_usize_Lambda_63_f030f(
        variant_1f78::index(v),
        SerializeWithDomainVariant_e524_Lambda { subs, domains, v },
    );
    _obj.forget();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainVariant_903d_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_3512,
    pub v: *const variant_37e9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainVariant_9de9_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_e332,
    pub v: *const variant_e1d0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainVariant_e524_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_ea4e,
    pub v: *const variant_1f78,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainVariant_e9c3_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_03e4,
    pub v: *const variant_ElementOfImplCorpusType_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainVariant_9db2_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_8f7e,
    pub v: *const variant_ede0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainVariant_f266_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_fb12,
    pub v: *const variant_ElementOfImplCorpusType_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainVariant_InRangeImpl_i8_ElementOfImpl_i8_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_InRangeImpl_i8_ElementOfImpl_i8,
    pub v: *const variant_i8_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainVariant_Domain_Value_8e85_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_Domain_Value_6703,
    pub v: *const variant_CopyableAny_f486,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainVariant_b2eb_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_4461,
    pub v: *const variant_09ab,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainVariant_Domain_Value_3917_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_Domain_Value_85b8,
    pub v: *const variant_CopyableAny_dc04,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainVariant_99d0_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_0142,
    pub v: *const variant_Flag_Flag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainVariant_e74e_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_28e7,
    pub v: *const variant_d3fa,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainVariant_857d_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_5087,
    pub v: *const variant_00fe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainVariant_3f0b_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_043d,
    pub v: *const variant_ElementOfImplCorpusType_i32,
}

impl SerializeWithDomainVariant_Domain_Value_3917_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                Domain_Value::SerializeCorpus(
                    t_1.p(),
                    get_0_Domain_Value_5c01((*this).domains),
                    get_0_CopyableAny_fa7a((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                Domain_Value::SerializeCorpus(
                    t_1.p(),
                    get_1_Domain_Value_d1a0((*this).domains),
                    get_1_CopyableAny_e6b4((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                Domain_Value::SerializeCorpus(
                    t_1.p(),
                    get_2_Domain_Value_eee4((*this).domains),
                    get_2_CopyableAny_04f2((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                Domain_Value::SerializeCorpus(
                    t_1.p(),
                    get_3_Domain_Value_3fed((*this).domains),
                    get_3_CopyableAny_505c((*this).v),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainVariant_Domain_Value_8e85_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                Domain_Value::SerializeCorpus(
                    t_1.p(),
                    get_0_Domain_Value_9943((*this).domains),
                    get_0_CopyableAny_7171((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                MapImpl_fn_fb3d::SerializeCorpus(
                    t_1.p(),
                    get_1_Domain_Value_66cb((*this).domains),
                    get_1_CopyableAny_26f6((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                MapImpl_fn_9d1d::SerializeCorpus(
                    t_1.p(),
                    get_2_Domain_Value_4779((*this).domains),
                    get_2_CopyableAny_60b2((*this).v),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainVariant_857d_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                AggregateOfImpl_FunctionType_1_8b68::SerializeCorpus(
                    t_1.p(),
                    get_0_77bb((*this).domains),
                    get_0_5dc2((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                AggregateOfImpl_StructType_1_323a::SerializeCorpus(
                    t_1.p(),
                    get_1_fbf6((*this).domains),
                    get_1_1c26((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                AggregateOfImpl_ArrayType_1_e6c3::SerializeCorpus(
                    t_1.p(),
                    get_2_0a6d((*this).domains),
                    get_2_5680((*this).v),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainVariant_b2eb_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                AggregateOfImpl_NumType_1_7ad2::SerializeCorpus(
                    t_1.p(),
                    get_0_9a9c((*this).domains),
                    get_0_96e7((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                MapImpl_Lambda_3383::SerializeCorpus(t_1.p(), get_1_f4eb((*this).domains), get_1_5b72((*this).v));
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainVariant_903d_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                AggregateOfImpl_RecursionGroup_1_5817::SerializeCorpus(
                    t_1.p(),
                    get_0_6ab7((*this).domains),
                    get_0_56a9((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                AggregateOfImpl_RecursionGroup_1_5817::SerializeCorpus(
                    t_1.p(),
                    get_1_e4cc((*this).domains),
                    get_1_3809((*this).v),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainVariant_99d0_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                DomainBase_1128::SerializeCorpus(
                    t_1.p(),
                    get_0_3f3c((*this).domains) as *const DomainBase_1128,
                    *get_0_Flag_Flag_1378((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                DomainBase_1128::SerializeCorpus(
                    t_1.p(),
                    get_1_b1f6((*this).domains) as *const DomainBase_1128,
                    *get_1_Flag_Flag_1378((*this).v),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainVariant_3f0b_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_i32::SerializeCorpus(
                    t_1.p(),
                    get_0_0147((*this).domains),
                    *get_0_ElementOfImplCorpusType_i32_1378((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                DomainBase_ArbitraryImpl_i32_i32::SerializeCorpus(
                    t_1.p(),
                    get_1_479c((*this).domains) as *const DomainBase_ArbitraryImpl_i32_i32,
                    *get_1_ElementOfImplCorpusType_i32_1378((*this).v),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainVariant_e74e_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_vector_u8::SerializeCorpus(t_1.p(), get_0_02d5((*this).domains), *get_0_6e70((*this).v));
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ContainerOfImplBase_128c::SerializeCorpus(
                    t_1.p(),
                    get_1_3ebc((*this).domains) as *const ContainerOfImplBase_128c,
                    get_1_090c((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ContainerOfImplBase_d4a7::SerializeCorpus(
                    t_1.p(),
                    get_2_b233((*this).domains) as *const ContainerOfImplBase_d4a7,
                    get_2_e205((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ContainerOfImplBase_911b::SerializeCorpus(
                    t_1.p(),
                    get_3_6ebc((*this).domains) as *const ContainerOfImplBase_911b,
                    get_3_4e45((*this).v),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainVariant_9de9_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_vector_u16::SerializeCorpus(t_1.p(), get_0_4746((*this).domains), *get_0_a0e4((*this).v));
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ContainerOfImplBase_0466::SerializeCorpus(
                    t_1.p(),
                    get_1_c3d3((*this).domains) as *const ContainerOfImplBase_0466,
                    get_1_1a8c((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ContainerOfImplBase_4c38::SerializeCorpus(
                    t_1.p(),
                    get_2_9dac((*this).domains) as *const ContainerOfImplBase_4c38,
                    get_2_b3b2((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ContainerOfImplBase_c3e7::SerializeCorpus(
                    t_1.p(),
                    get_3_461a((*this).domains) as *const ContainerOfImplBase_c3e7,
                    get_3_019c((*this).v),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainVariant_e9c3_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_u32::SerializeCorpus(
                    t_1.p(),
                    get_0_6dc3((*this).domains),
                    *get_0_ElementOfImplCorpusType_u32_1378((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                DomainBase_InRangeImpl_u32_u32::SerializeCorpus(
                    t_1.p(),
                    get_1_a27b((*this).domains) as *const DomainBase_InRangeImpl_u32_u32,
                    *get_1_ElementOfImplCorpusType_u32_1378((*this).v),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainVariant_9db2_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_FuzzExtMulPairwiseTree::SerializeCorpus(
                    t_1.p(),
                    get_0_6cd7((*this).domains),
                    *get_0_86fa((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_FuzzExtMulPairwiseTree::SerializeCorpus(
                    t_1.p(),
                    get_1_73ea((*this).domains),
                    *get_1_29e2((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                MapImpl_Lambda_e246::SerializeCorpus(t_1.p(), get_2_21da((*this).domains), get_2_9d0d((*this).v));
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainVariant_f266_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_GenericKind::SerializeCorpus(
                    t_1.p(),
                    get_0_3c26((*this).domains),
                    *get_0_ElementOfImplCorpusType_u32_1378((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                DomainBase_InRangeImpl_u32_u32::SerializeCorpus(
                    t_1.p(),
                    get_1_790e((*this).domains) as *const DomainBase_InRangeImpl_u32_u32,
                    *get_1_ElementOfImplCorpusType_u32_1378((*this).v),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainVariant_InRangeImpl_i8_ElementOfImpl_i8_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                DomainBase_InRangeImpl_i8_i8::SerializeCorpus(
                    t_1.p(),
                    get_0_InRangeImpl_i8_7e27((*this).domains) as *const DomainBase_InRangeImpl_i8_i8,
                    *get_0_i8_ElementOfImplCorpusType_1378((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_i8::SerializeCorpus(
                    t_1.p(),
                    get_1_InRangeImpl_i8_e73b((*this).domains),
                    *get_1_i8_ElementOfImplCorpusType_1378((*this).v),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainVariant_e524_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                MapImpl_Lambda_5faa::SerializeCorpus(t_1.p(), get_0_0957((*this).domains), get_0_e767((*this).v));
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                MapImpl_Lambda_e38c::SerializeCorpus(t_1.p(), get_1_e790((*this).domains), get_1_cbca((*this).v));
                t_1.live()
            });
        }
    }
}

pub unsafe fn ParseWithDomainVariant_Domain_Value_6730(
    ret: *mut optional_501c,
    domains: *const tuple_Domain_Value_85b8,
    obj: *const IRObject,
) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 2
    {
        *ret = optional_501c::new_nullopt_t(nullopt);
        return;
    }
    let mut alternative =
        IRObject::GetScalar_usize((*optional_Span_const_IRObject::op_deref(&raw mut subs)).op_index(0));
    if !alternative.__Cr_to_bool_const_8ddb6() || *optional_usize::__Cr_op_deref_ab5e7(&raw mut alternative) >= 4 {
        *ret = optional_501c::new_nullopt_t(nullopt);
        return;
    }
    internal_Switch_4_Lambda_usize_Lambda_63_da3b7(
        ret,
        *optional_usize::__Cr_op_deref_ab5e7(&raw mut alternative),
        ParseWithDomainVariant_Domain_Value_6730_Lambda { domains, subs: &raw mut subs },
    );
}

pub unsafe fn ParseWithDomainVariant_Domain_Value_eef8(
    ret: *mut optional_6cb5,
    domains: *const tuple_Domain_Value_6703,
    obj: *const IRObject,
) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 2
    {
        *ret = optional_6cb5::new_nullopt_t(nullopt);
        return;
    }
    let mut alternative =
        IRObject::GetScalar_usize((*optional_Span_const_IRObject::op_deref(&raw mut subs)).op_index(0));
    if !alternative.__Cr_to_bool_const_8ddb6() || *optional_usize::__Cr_op_deref_ab5e7(&raw mut alternative) >= 3 {
        *ret = optional_6cb5::new_nullopt_t(nullopt);
        return;
    }
    internal_Switch_3_Lambda_usize_Lambda_63_768df(
        ret,
        *optional_usize::__Cr_op_deref_ab5e7(&raw mut alternative),
        ParseWithDomainVariant_Domain_Value_eef8_Lambda { domains, subs: &raw mut subs },
    );
}

pub unsafe fn ParseWithDomainVariant_91c5(ret: *mut optional_364b, domains: *const tuple_5087, obj: *const IRObject) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 2
    {
        *ret = optional_364b::new(nullopt);
        return;
    }
    let mut alternative =
        IRObject::GetScalar_usize((*optional_Span_const_IRObject::op_deref(&raw mut subs)).op_index(0));
    if !alternative.__Cr_to_bool_const_8ddb6() || *optional_usize::__Cr_op_deref_ab5e7(&raw mut alternative) >= 3 {
        *ret = optional_364b::new(nullopt);
        return;
    }
    internal_Switch_3_Lambda_usize_Lambda_63_2aaaa(
        ret,
        *optional_usize::__Cr_op_deref_ab5e7(&raw mut alternative),
        ParseWithDomainVariant_91c5_Lambda { domains, subs: &raw mut subs },
    );
}

pub unsafe fn ParseWithDomainVariant_c892(domains: *const tuple_4461, obj: *const IRObject) -> optional_7321 {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 2
    {
        return optional_7321::new(nullopt);
    }
    let mut alternative =
        IRObject::GetScalar_usize((*optional_Span_const_IRObject::op_deref(&raw mut subs)).op_index(0));
    if !alternative.__Cr_to_bool_const_8ddb6() || *optional_usize::__Cr_op_deref_ab5e7(&raw mut alternative) >= 2 {
        return optional_7321::new(nullopt);
    }
    internal_Switch_2_Lambda_usize_Lambda_63_ef739(
        *optional_usize::__Cr_op_deref_ab5e7(&raw mut alternative),
        ParseWithDomainVariant_c892_Lambda { domains, subs: &raw mut subs },
    )
}

pub unsafe fn ParseWithDomainVariant_f6e0(ret: *mut optional_2e7d, domains: *const tuple_3512, obj: *const IRObject) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 2
    {
        *ret = optional_2e7d::new_nullopt_t(nullopt);
        return;
    }
    let mut alternative =
        IRObject::GetScalar_usize((*optional_Span_const_IRObject::op_deref(&raw mut subs)).op_index(0));
    if !alternative.__Cr_to_bool_const_8ddb6() || *optional_usize::__Cr_op_deref_ab5e7(&raw mut alternative) >= 2 {
        *ret = optional_2e7d::new_nullopt_t(nullopt);
        return;
    }
    internal_Switch_2_Lambda_usize_Lambda_63_317fa(
        ret,
        *optional_usize::__Cr_op_deref_ab5e7(&raw mut alternative),
        ParseWithDomainVariant_f6e0_Lambda { domains, subs: &raw mut subs },
    );
}

pub unsafe fn ParseWithDomainVariant_b970(
    domains: *const tuple_0142,
    obj: *const IRObject,
) -> optional_variant_Flag_Flag {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 2
    {
        return optional_variant_Flag_Flag::new_nullopt_t(nullopt);
    }
    let mut alternative =
        IRObject::GetScalar_usize((*optional_Span_const_IRObject::op_deref(&raw mut subs)).op_index(0));
    if !alternative.__Cr_to_bool_const_8ddb6() || *optional_usize::__Cr_op_deref_ab5e7(&raw mut alternative) >= 2 {
        return optional_variant_Flag_Flag::new_nullopt_t(nullopt);
    }
    internal_Switch_2_Lambda_usize_Lambda_63_d13ce(
        *optional_usize::__Cr_op_deref_ab5e7(&raw mut alternative),
        ParseWithDomainVariant_b970_Lambda { domains, subs: &raw mut subs },
    )
}

pub unsafe fn ParseWithDomainVariant_dffd(domains: *const tuple_043d, obj: *const IRObject) -> optional_a58a {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 2
    {
        return optional_a58a::new_nullopt_t(nullopt);
    }
    let mut alternative =
        IRObject::GetScalar_usize((*optional_Span_const_IRObject::op_deref(&raw mut subs)).op_index(0));
    if !alternative.__Cr_to_bool_const_8ddb6() || *optional_usize::__Cr_op_deref_ab5e7(&raw mut alternative) >= 2 {
        return optional_a58a::new_nullopt_t(nullopt);
    }
    internal_Switch_2_Lambda_usize_Lambda_63_d0126(
        *optional_usize::__Cr_op_deref_ab5e7(&raw mut alternative),
        ParseWithDomainVariant_dffd_Lambda { domains, subs: &raw mut subs },
    )
}

pub unsafe fn ParseWithDomainVariant_b285(ret: *mut optional_4c16, domains: *const tuple_28e7, obj: *const IRObject) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 2
    {
        *ret = optional_4c16::new_nullopt_t(nullopt);
        return;
    }
    let mut alternative =
        IRObject::GetScalar_usize((*optional_Span_const_IRObject::op_deref(&raw mut subs)).op_index(0));
    if !alternative.__Cr_to_bool_const_8ddb6() || *optional_usize::__Cr_op_deref_ab5e7(&raw mut alternative) >= 4 {
        *ret = optional_4c16::new_nullopt_t(nullopt);
        return;
    }
    internal_Switch_4_Lambda_usize_Lambda_63_c4515(
        ret,
        *optional_usize::__Cr_op_deref_ab5e7(&raw mut alternative),
        ParseWithDomainVariant_b285_Lambda { domains, subs: &raw mut subs },
    );
}

pub unsafe fn ParseWithDomainVariant_4665(ret: *mut optional_81f6, domains: *const tuple_e332, obj: *const IRObject) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 2
    {
        *ret = optional_81f6::new_nullopt_t(nullopt);
        return;
    }
    let mut alternative =
        IRObject::GetScalar_usize((*optional_Span_const_IRObject::op_deref(&raw mut subs)).op_index(0));
    if !alternative.__Cr_to_bool_const_8ddb6() || *optional_usize::__Cr_op_deref_ab5e7(&raw mut alternative) >= 4 {
        *ret = optional_81f6::new_nullopt_t(nullopt);
        return;
    }
    internal_Switch_4_Lambda_usize_Lambda_63_1ce22(
        ret,
        *optional_usize::__Cr_op_deref_ab5e7(&raw mut alternative),
        ParseWithDomainVariant_4665_Lambda { domains, subs: &raw mut subs },
    );
}

pub unsafe fn ParseWithDomainVariant_c614(domains: *const tuple_03e4, obj: *const IRObject) -> optional_b333 {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 2
    {
        return optional_b333::new_nullopt_t(nullopt);
    }
    let mut alternative =
        IRObject::GetScalar_usize((*optional_Span_const_IRObject::op_deref(&raw mut subs)).op_index(0));
    if !alternative.__Cr_to_bool_const_8ddb6() || *optional_usize::__Cr_op_deref_ab5e7(&raw mut alternative) >= 2 {
        return optional_b333::new_nullopt_t(nullopt);
    }
    internal_Switch_2_Lambda_usize_Lambda_63_e028d(
        *optional_usize::__Cr_op_deref_ab5e7(&raw mut alternative),
        ParseWithDomainVariant_c614_Lambda { domains, subs: &raw mut subs },
    )
}

pub unsafe fn ParseWithDomainVariant_a200(domains: *const tuple_8f7e, obj: *const IRObject) -> optional_41ab {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 2
    {
        return optional_41ab::new_nullopt_t(nullopt);
    }
    let mut alternative =
        IRObject::GetScalar_usize((*optional_Span_const_IRObject::op_deref(&raw mut subs)).op_index(0));
    if !alternative.__Cr_to_bool_const_8ddb6() || *optional_usize::__Cr_op_deref_ab5e7(&raw mut alternative) >= 3 {
        return optional_41ab::new_nullopt_t(nullopt);
    }
    internal_Switch_3_Lambda_usize_Lambda_63_c80e2(
        *optional_usize::__Cr_op_deref_ab5e7(&raw mut alternative),
        ParseWithDomainVariant_a200_Lambda { domains, subs: &raw mut subs },
    )
}

pub unsafe fn ParseWithDomainVariant_4330(domains: *const tuple_fb12, obj: *const IRObject) -> optional_b333 {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 2
    {
        return optional_b333::new_nullopt_t(nullopt);
    }
    let mut alternative =
        IRObject::GetScalar_usize((*optional_Span_const_IRObject::op_deref(&raw mut subs)).op_index(0));
    if !alternative.__Cr_to_bool_const_8ddb6() || *optional_usize::__Cr_op_deref_ab5e7(&raw mut alternative) >= 2 {
        return optional_b333::new_nullopt_t(nullopt);
    }
    internal_Switch_2_Lambda_usize_Lambda_63_c37d4(
        *optional_usize::__Cr_op_deref_ab5e7(&raw mut alternative),
        ParseWithDomainVariant_4330_Lambda { domains, subs: &raw mut subs },
    )
}

pub unsafe fn ParseWithDomainVariant_InRangeImpl_i8_b8e5(
    domains: *const tuple_InRangeImpl_i8_ElementOfImpl_i8,
    obj: *const IRObject,
) -> optional_1494 {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 2
    {
        return optional_1494::new_nullopt_t(nullopt);
    }
    let mut alternative =
        IRObject::GetScalar_usize((*optional_Span_const_IRObject::op_deref(&raw mut subs)).op_index(0));
    if !alternative.__Cr_to_bool_const_8ddb6() || *optional_usize::__Cr_op_deref_ab5e7(&raw mut alternative) >= 2 {
        return optional_1494::new_nullopt_t(nullopt);
    }
    internal_Switch_2_Lambda_usize_Lambda_63_5891e(
        *optional_usize::__Cr_op_deref_ab5e7(&raw mut alternative),
        ParseWithDomainVariant_InRangeImpl_i8_b8e5_Lambda { domains, subs: &raw mut subs },
    )
}

pub unsafe fn ParseWithDomainVariant_c32d(domains: *const tuple_ea4e, obj: *const IRObject) -> optional_2439 {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 2
    {
        return optional_2439::new_nullopt_t(nullopt);
    }
    let mut alternative =
        IRObject::GetScalar_usize((*optional_Span_const_IRObject::op_deref(&raw mut subs)).op_index(0));
    if !alternative.__Cr_to_bool_const_8ddb6() || *optional_usize::__Cr_op_deref_ab5e7(&raw mut alternative) >= 2 {
        return optional_2439::new_nullopt_t(nullopt);
    }
    internal_Switch_2_Lambda_usize_Lambda_63_b91d1(
        *optional_usize::__Cr_op_deref_ab5e7(&raw mut alternative),
        ParseWithDomainVariant_c32d_Lambda { domains, subs: &raw mut subs },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainVariant_f6e0_Lambda {
    pub domains: *const tuple_3512,
    pub subs: *mut optional_Span_const_IRObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainVariant_4665_Lambda {
    pub domains: *const tuple_e332,
    pub subs: *mut optional_Span_const_IRObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainVariant_c32d_Lambda {
    pub domains: *const tuple_ea4e,
    pub subs: *mut optional_Span_const_IRObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainVariant_c614_Lambda {
    pub domains: *const tuple_03e4,
    pub subs: *mut optional_Span_const_IRObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainVariant_a200_Lambda {
    pub domains: *const tuple_8f7e,
    pub subs: *mut optional_Span_const_IRObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainVariant_4330_Lambda {
    pub domains: *const tuple_fb12,
    pub subs: *mut optional_Span_const_IRObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainVariant_InRangeImpl_i8_b8e5_Lambda {
    pub domains: *const tuple_InRangeImpl_i8_ElementOfImpl_i8,
    pub subs: *mut optional_Span_const_IRObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainVariant_Domain_Value_eef8_Lambda {
    pub domains: *const tuple_Domain_Value_6703,
    pub subs: *mut optional_Span_const_IRObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainVariant_c892_Lambda {
    pub domains: *const tuple_4461,
    pub subs: *mut optional_Span_const_IRObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainVariant_Domain_Value_6730_Lambda {
    pub domains: *const tuple_Domain_Value_85b8,
    pub subs: *mut optional_Span_const_IRObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainVariant_b970_Lambda {
    pub domains: *const tuple_0142,
    pub subs: *mut optional_Span_const_IRObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainVariant_b285_Lambda {
    pub domains: *const tuple_28e7,
    pub subs: *mut optional_Span_const_IRObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainVariant_91c5_Lambda {
    pub domains: *const tuple_5087,
    pub subs: *mut optional_Span_const_IRObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainVariant_dffd_Lambda {
    pub domains: *const tuple_043d,
    pub subs: *mut optional_Span_const_IRObject,
}

impl ParseWithDomainVariant_Domain_Value_6730_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut optional_501c,
        this: *const Self,
        I: integral_constant_usize_0,
    ) {
        let mut inner_corpus = rt::room!(optional_CopyableAny);
        Domain_Value::ParseCorpus(
            &raw mut inner_corpus,
            get_0_Domain_Value_5c01((*this).domains),
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !optional_CopyableAny::to_bool(&raw const inner_corpus) {
            *ret = optional_501c::new_nullopt_t(nullopt);
            return;
        }
        optional_501c::ctor_fd41(
            ret,
            &mut rt::scoped(variant_CopyableAny_dc04::new_0_CopyableAny_i32_CopyableAny_0(
                in_place_index_0,
                optional_CopyableAny::__Cr_op_deref_0538f(&raw mut inner_corpus),
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(
        ret: *mut optional_501c,
        this: *const Self,
        I: integral_constant_usize_1,
    ) {
        let mut inner_corpus = rt::room!(optional_CopyableAny);
        Domain_Value::ParseCorpus(
            &raw mut inner_corpus,
            get_1_Domain_Value_d1a0((*this).domains),
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !optional_CopyableAny::to_bool(&raw const inner_corpus) {
            *ret = optional_501c::new_nullopt_t(nullopt);
            return;
        }
        optional_501c::ctor_fd41(
            ret,
            &mut rt::scoped(variant_CopyableAny_dc04::new_1_CopyableAny_i32_CopyableAny_0(
                in_place_index_1,
                optional_CopyableAny::__Cr_op_deref_0538f(&raw mut inner_corpus),
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(
        ret: *mut optional_501c,
        this: *const Self,
        I: integral_constant_usize_2,
    ) {
        let mut inner_corpus = rt::room!(optional_CopyableAny);
        Domain_Value::ParseCorpus(
            &raw mut inner_corpus,
            get_2_Domain_Value_eee4((*this).domains),
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !optional_CopyableAny::to_bool(&raw const inner_corpus) {
            *ret = optional_501c::new_nullopt_t(nullopt);
            return;
        }
        optional_501c::ctor_fd41(
            ret,
            &mut rt::scoped(variant_CopyableAny_dc04::new_2_CopyableAny_i32_CopyableAny_0(
                in_place_index_2,
                optional_CopyableAny::__Cr_op_deref_0538f(&raw mut inner_corpus),
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(
        ret: *mut optional_501c,
        this: *const Self,
        I: integral_constant_usize_3,
    ) {
        let mut inner_corpus = rt::room!(optional_CopyableAny);
        Domain_Value::ParseCorpus(
            &raw mut inner_corpus,
            get_3_Domain_Value_3fed((*this).domains),
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !optional_CopyableAny::to_bool(&raw const inner_corpus) {
            *ret = optional_501c::new_nullopt_t(nullopt);
            return;
        }
        optional_501c::ctor_fd41(
            ret,
            &mut rt::scoped(variant_CopyableAny_dc04::new_3_CopyableAny_i32_CopyableAny_0(
                in_place_index_3,
                optional_CopyableAny::__Cr_op_deref_0538f(&raw mut inner_corpus),
            ))
            .0,
        );
    }
}

impl ParseWithDomainVariant_Domain_Value_eef8_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut optional_6cb5,
        this: *const Self,
        I: integral_constant_usize_0,
    ) {
        let mut inner_corpus = rt::room!(optional_CopyableAny);
        Domain_Value::ParseCorpus(
            &raw mut inner_corpus,
            get_0_Domain_Value_9943((*this).domains),
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !optional_CopyableAny::to_bool(&raw const inner_corpus) {
            *ret = optional_6cb5::new_nullopt_t(nullopt);
            return;
        }
        optional_6cb5::ctor_a678(
            ret,
            &mut rt::scoped(variant_CopyableAny_f486::new_0_CopyableAny_i32_CopyableAny_0(
                in_place_index_0,
                optional_CopyableAny::__Cr_op_deref_0538f(&raw mut inner_corpus),
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(
        ret: *mut optional_6cb5,
        this: *const Self,
        I: integral_constant_usize_1,
    ) {
        let mut inner_corpus = rt::room!(optional_tuple_list_CopyableAny);
        MapImpl_fn_fb3d::ParseCorpus(
            &raw mut inner_corpus,
            get_1_Domain_Value_66cb((*this).domains),
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !optional_tuple_list_CopyableAny::to_bool(&raw const inner_corpus) {
            *ret = optional_6cb5::new_nullopt_t(nullopt);
            return;
        }
        {
            rt::temp!(t_1, variant_CopyableAny_f486);
            variant_CopyableAny_f486::ctor_1_a546(
                t_1.p(),
                in_place_index_1,
                optional_tuple_list_CopyableAny::__Cr_op_deref_d1f96(&raw mut inner_corpus),
            );
            optional_6cb5::ctor_a678(ret, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(
        ret: *mut optional_6cb5,
        this: *const Self,
        I: integral_constant_usize_2,
    ) {
        let mut inner_corpus = rt::room!(optional_720b);
        MapImpl_fn_9d1d::ParseCorpus(
            &raw mut inner_corpus,
            get_2_Domain_Value_4779((*this).domains),
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !optional_720b::to_bool(&raw const inner_corpus) {
            *ret = optional_6cb5::new_nullopt_t(nullopt);
            return;
        }
        {
            rt::temp!(t_1, variant_CopyableAny_f486);
            variant_CopyableAny_f486::ctor_2_88f0(
                t_1.p(),
                in_place_index_2,
                optional_720b::__Cr_op_deref_6c93f(&raw mut inner_corpus),
            );
            optional_6cb5::ctor_a678(ret, t_1.live());
        }
    }
}

impl ParseWithDomainVariant_91c5_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut optional_364b,
        this: *const Self,
        I: integral_constant_usize_0,
    ) {
        let mut inner_corpus = rt::room!(optional_837a);
        AggregateOfImpl_FunctionType_1_8b68::ParseCorpus(
            &raw mut inner_corpus,
            get_0_77bb((*this).domains),
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !optional_837a::to_bool(&raw const inner_corpus) {
            *ret = optional_364b::new(nullopt);
            return;
        }
        {
            rt::large_temp!(t_1, variant_00fe);
            variant_00fe::ctor_0_942a(
                t_1.p(),
                in_place_index_0,
                optional_837a::__Cr_op_deref_6a514(&raw mut inner_corpus),
            );
            optional_364b::ctor_a633(ret, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(
        ret: *mut optional_364b,
        this: *const Self,
        I: integral_constant_usize_1,
    ) {
        let mut inner_corpus = rt::room!(optional_2a9b);
        AggregateOfImpl_StructType_1_323a::ParseCorpus(
            &raw mut inner_corpus,
            get_1_fbf6((*this).domains),
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !optional_2a9b::to_bool(&raw const inner_corpus) {
            *ret = optional_364b::new(nullopt);
            return;
        }
        {
            rt::large_temp!(t_1, variant_00fe);
            variant_00fe::ctor_1_28e5(
                t_1.p(),
                in_place_index_1,
                optional_2a9b::__Cr_op_deref_5f913(&raw mut inner_corpus),
            );
            optional_364b::ctor_a633(ret, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(
        ret: *mut optional_364b,
        this: *const Self,
        I: integral_constant_usize_2,
    ) {
        let mut inner_corpus = AggregateOfImpl_ArrayType_1_e6c3::ParseCorpus(
            get_2_0a6d((*this).domains),
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        if !optional_de5d::to_bool(&raw const inner_corpus) {
            *ret = optional_364b::new(nullopt);
            return;
        }
        optional_364b::ctor_a633(
            ret,
            &mut rt::scoped(variant_00fe::new_2_c8ba(
                in_place_index_2,
                optional_de5d::__Cr_op_deref_27dfd(&raw mut inner_corpus),
            ))
            .0,
        );
    }
}

impl ParseWithDomainVariant_c892_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> optional_7321 {
        let mut inner_corpus = AggregateOfImpl_NumType_1_7ad2::ParseCorpus(
            get_0_9a9c((*this).domains),
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        if !inner_corpus.to_bool() {
            return optional_7321::new(nullopt);
        }
        optional_7321::new_58f7(&mut variant_09ab::new_0_5270(
            in_place_index_0,
            *optional_tuple_ElementOfImplCorpusType::__Cr_op_deref_4d003(&raw mut inner_corpus),
        ))
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) -> optional_7321 {
        let mut inner_corpus = MapImpl_Lambda_3383::ParseCorpus(
            get_1_f4eb((*this).domains),
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        if !optional_5011::to_bool(&raw const inner_corpus) {
            return optional_7321::new(nullopt);
        }
        optional_7321::new_58f7(&mut variant_09ab::new_1_9f6c(
            in_place_index_1,
            optional_5011::__Cr_op_deref_387a6(&raw mut inner_corpus),
        ))
    }
}

impl ParseWithDomainVariant_f6e0_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut optional_2e7d,
        this: *const Self,
        I: integral_constant_usize_0,
    ) {
        let mut inner_corpus = rt::room!(optional_13db);
        AggregateOfImpl_RecursionGroup_1_5817::ParseCorpus(
            &raw mut inner_corpus,
            get_0_6ab7((*this).domains),
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !optional_13db::to_bool(&raw const inner_corpus) {
            *ret = optional_2e7d::new_nullopt_t(nullopt);
            return;
        }
        {
            rt::temp!(t_1, variant_37e9);
            variant_37e9::ctor_0_a8bc(
                t_1.p(),
                in_place_index_0,
                optional_13db::__Cr_op_deref_06ce7(&raw mut inner_corpus),
            );
            optional_2e7d::ctor_c0a4(ret, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(
        ret: *mut optional_2e7d,
        this: *const Self,
        I: integral_constant_usize_1,
    ) {
        let mut inner_corpus = rt::room!(optional_13db);
        AggregateOfImpl_RecursionGroup_1_5817::ParseCorpus(
            &raw mut inner_corpus,
            get_1_e4cc((*this).domains),
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !optional_13db::to_bool(&raw const inner_corpus) {
            *ret = optional_2e7d::new_nullopt_t(nullopt);
            return;
        }
        {
            rt::temp!(t_1, variant_37e9);
            variant_37e9::ctor_1_74df(
                t_1.p(),
                in_place_index_1,
                optional_13db::__Cr_op_deref_06ce7(&raw mut inner_corpus),
            );
            optional_2e7d::ctor_c0a4(ret, t_1.live());
        }
    }
}

impl ParseWithDomainVariant_b970_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        this: *const Self,
        I: integral_constant_usize_0,
    ) -> optional_variant_Flag_Flag {
        let mut inner_corpus = DomainBase_1128::ParseCorpus(
            get_0_3f3c((*this).domains) as *const DomainBase_1128,
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        if !inner_corpus.to_bool() {
            return optional_variant_Flag_Flag::new_nullopt_t(nullopt);
        }
        optional_variant_Flag_Flag::new_variant_Flag_Flag_0(variant_Flag_Flag::new_0_Flag_i32_Flag_0(
            in_place_index_0,
            *optional_Flag::__Cr_op_deref_d7587(&raw mut inner_corpus),
        ))
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(
        this: *const Self,
        I: integral_constant_usize_1,
    ) -> optional_variant_Flag_Flag {
        let mut inner_corpus = DomainBase_1128::ParseCorpus(
            get_1_b1f6((*this).domains) as *const DomainBase_1128,
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        if !inner_corpus.to_bool() {
            return optional_variant_Flag_Flag::new_nullopt_t(nullopt);
        }
        optional_variant_Flag_Flag::new_variant_Flag_Flag_0(variant_Flag_Flag::new_1_Flag_i32_Flag_0(
            in_place_index_1,
            *optional_Flag::__Cr_op_deref_d7587(&raw mut inner_corpus),
        ))
    }
}

impl ParseWithDomainVariant_dffd_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> optional_a58a {
        let mut inner_corpus = ElementOfImpl_i32::ParseCorpus(
            get_0_0147((*this).domains),
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        if !inner_corpus.to_bool() {
            return optional_a58a::new_nullopt_t(nullopt);
        }
        optional_a58a::new_c877(variant_ElementOfImplCorpusType_i32::new_0_2c05(
            in_place_index_0,
            *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut inner_corpus),
        ))
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) -> optional_a58a {
        let mut inner_corpus = DomainBase_ArbitraryImpl_i32_i32::ParseCorpus(
            get_1_479c((*this).domains) as *const DomainBase_ArbitraryImpl_i32_i32,
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        if !inner_corpus.__Cr_to_bool_const_7d003() {
            return optional_a58a::new_nullopt_t(nullopt);
        }
        optional_a58a::new_c877(variant_ElementOfImplCorpusType_i32::new_1_i32_i32_i32_0(
            in_place_index_1,
            *optional_i32::__Cr_op_deref_dcf9f(&raw mut inner_corpus),
        ))
    }
}

impl ParseWithDomainVariant_b285_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut optional_4c16,
        this: *const Self,
        I: integral_constant_usize_0,
    ) {
        let mut inner_corpus = ElementOfImpl_vector_u8::ParseCorpus(
            get_0_02d5((*this).domains),
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        if !inner_corpus.to_bool() {
            *ret = optional_4c16::new_nullopt_t(nullopt);
            return;
        }
        optional_4c16::ctor_db0b(
            ret,
            &mut rt::scoped(variant_d3fa::new_0_e1ed(
                in_place_index_0,
                *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut inner_corpus),
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(
        ret: *mut optional_4c16,
        this: *const Self,
        I: integral_constant_usize_1,
    ) {
        let mut inner_corpus = rt::room!(optional_33b6);
        ContainerOfImplBase_128c::ParseCorpus(
            &raw mut inner_corpus,
            get_1_3ebc((*this).domains) as *const ContainerOfImplBase_128c,
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !optional_33b6::to_bool(&raw const inner_corpus) {
            *ret = optional_4c16::new_nullopt_t(nullopt);
            return;
        }
        {
            rt::temp!(t_1, variant_d3fa);
            variant_d3fa::ctor_1_5ce8(
                t_1.p(),
                in_place_index_1,
                optional_33b6::__Cr_op_deref_f2c4a(&raw mut inner_corpus),
            );
            optional_4c16::ctor_db0b(ret, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(
        ret: *mut optional_4c16,
        this: *const Self,
        I: integral_constant_usize_2,
    ) {
        let mut inner_corpus = rt::room!(optional_list_tuple_i8);
        ContainerOfImplBase_d4a7::ParseCorpus(
            &raw mut inner_corpus,
            get_2_b233((*this).domains) as *const ContainerOfImplBase_d4a7,
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !optional_list_tuple_i8::to_bool(&raw const inner_corpus) {
            *ret = optional_4c16::new_nullopt_t(nullopt);
            return;
        }
        {
            rt::temp!(t_1, variant_d3fa);
            variant_d3fa::ctor_2_list_tuple_i8_98f7(
                t_1.p(),
                in_place_index_2,
                optional_list_tuple_i8::__Cr_op_deref_af5d2(&raw mut inner_corpus),
            );
            optional_4c16::ctor_db0b(ret, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(
        ret: *mut optional_4c16,
        this: *const Self,
        I: integral_constant_usize_3,
    ) {
        let mut inner_corpus = rt::room!(optional_vector_u8);
        ContainerOfImplBase_911b::ParseCorpus(
            &raw mut inner_corpus,
            get_3_6ebc((*this).domains) as *const ContainerOfImplBase_911b,
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !optional_vector_u8::to_bool(&raw const inner_corpus) {
            *ret = optional_4c16::new_nullopt_t(nullopt);
            return;
        }
        optional_4c16::ctor_db0b(
            ret,
            &mut rt::scoped(variant_d3fa::new_3_vector_u8_i32_vector_u8_0(
                in_place_index_3,
                optional_vector_u8::__Cr_op_deref_f9840(&raw mut inner_corpus),
            ))
            .0,
        );
    }
}

impl ParseWithDomainVariant_4665_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut optional_81f6,
        this: *const Self,
        I: integral_constant_usize_0,
    ) {
        let mut inner_corpus = ElementOfImpl_vector_u16::ParseCorpus(
            get_0_4746((*this).domains),
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        if !inner_corpus.to_bool() {
            *ret = optional_81f6::new_nullopt_t(nullopt);
            return;
        }
        optional_81f6::ctor_7eac(
            ret,
            &mut rt::scoped(variant_e1d0::new_0_c4e1(
                in_place_index_0,
                *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut inner_corpus),
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(
        ret: *mut optional_81f6,
        this: *const Self,
        I: integral_constant_usize_1,
    ) {
        let mut inner_corpus = rt::room!(optional_33b6);
        ContainerOfImplBase_0466::ParseCorpus(
            &raw mut inner_corpus,
            get_1_c3d3((*this).domains) as *const ContainerOfImplBase_0466,
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !optional_33b6::to_bool(&raw const inner_corpus) {
            *ret = optional_81f6::new_nullopt_t(nullopt);
            return;
        }
        {
            rt::temp!(t_1, variant_e1d0);
            variant_e1d0::ctor_1_798f(
                t_1.p(),
                in_place_index_1,
                optional_33b6::__Cr_op_deref_f2c4a(&raw mut inner_corpus),
            );
            optional_81f6::ctor_7eac(ret, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(
        ret: *mut optional_81f6,
        this: *const Self,
        I: integral_constant_usize_2,
    ) {
        let mut inner_corpus = rt::room!(optional_list_tuple_i8);
        ContainerOfImplBase_4c38::ParseCorpus(
            &raw mut inner_corpus,
            get_2_9dac((*this).domains) as *const ContainerOfImplBase_4c38,
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !optional_list_tuple_i8::to_bool(&raw const inner_corpus) {
            *ret = optional_81f6::new_nullopt_t(nullopt);
            return;
        }
        {
            rt::temp!(t_1, variant_e1d0);
            variant_e1d0::ctor_2_list_tuple_i8_51ac(
                t_1.p(),
                in_place_index_2,
                optional_list_tuple_i8::__Cr_op_deref_af5d2(&raw mut inner_corpus),
            );
            optional_81f6::ctor_7eac(ret, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(
        ret: *mut optional_81f6,
        this: *const Self,
        I: integral_constant_usize_3,
    ) {
        let mut inner_corpus = rt::room!(optional_vector_u16);
        ContainerOfImplBase_c3e7::ParseCorpus(
            &raw mut inner_corpus,
            get_3_461a((*this).domains) as *const ContainerOfImplBase_c3e7,
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !optional_vector_u16::to_bool(&raw const inner_corpus) {
            *ret = optional_81f6::new_nullopt_t(nullopt);
            return;
        }
        optional_81f6::ctor_7eac(
            ret,
            &mut rt::scoped(variant_e1d0::new_3_vector_u16_i32_vector_u16_0(
                in_place_index_3,
                optional_vector_u16::__Cr_op_deref_eb11f(&raw mut inner_corpus),
            ))
            .0,
        );
    }
}

impl ParseWithDomainVariant_c614_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> optional_b333 {
        let mut inner_corpus = ElementOfImpl_u32::ParseCorpus(
            get_0_6dc3((*this).domains),
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        if !inner_corpus.to_bool() {
            return optional_b333::new_nullopt_t(nullopt);
        }
        optional_b333::new_f38e(variant_ElementOfImplCorpusType_u32::new_0_22aa(
            in_place_index_0,
            *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut inner_corpus),
        ))
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) -> optional_b333 {
        let mut inner_corpus = DomainBase_InRangeImpl_u32_u32::ParseCorpus(
            get_1_a27b((*this).domains) as *const DomainBase_InRangeImpl_u32_u32,
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        if !inner_corpus.to_bool() {
            return optional_b333::new_nullopt_t(nullopt);
        }
        optional_b333::new_f38e(variant_ElementOfImplCorpusType_u32::new_1_u32_i32_u32_0(
            in_place_index_1,
            *optional_u32::__Cr_op_deref_d5339(&raw mut inner_corpus),
        ))
    }
}

impl ParseWithDomainVariant_a200_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> optional_41ab {
        let mut inner_corpus = ElementOfImpl_FuzzExtMulPairwiseTree::ParseCorpus(
            get_0_6cd7((*this).domains),
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        if !inner_corpus.to_bool() {
            return optional_41ab::new_nullopt_t(nullopt);
        }
        optional_41ab::new_a78c(&mut variant_ede0::new_0_6369(
            in_place_index_0,
            *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut inner_corpus),
        ))
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) -> optional_41ab {
        let mut inner_corpus = ElementOfImpl_FuzzExtMulPairwiseTree::ParseCorpus(
            get_1_73ea((*this).domains),
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        if !inner_corpus.to_bool() {
            return optional_41ab::new_nullopt_t(nullopt);
        }
        optional_41ab::new_a78c(&mut variant_ede0::new_1_7d6d(
            in_place_index_1,
            *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut inner_corpus),
        ))
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) -> optional_41ab {
        let mut inner_corpus = MapImpl_Lambda_e246::ParseCorpus(
            get_2_21da((*this).domains),
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        if !optional_dc40::to_bool(&raw const inner_corpus) {
            return optional_41ab::new_nullopt_t(nullopt);
        }
        optional_41ab::new_a78c(&mut variant_ede0::new_2_c53b(
            in_place_index_2,
            optional_dc40::__Cr_op_deref_23162(&raw mut inner_corpus),
        ))
    }
}

impl ParseWithDomainVariant_4330_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> optional_b333 {
        let mut inner_corpus = ElementOfImpl_GenericKind::ParseCorpus(
            get_0_3c26((*this).domains),
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        if !inner_corpus.to_bool() {
            return optional_b333::new_nullopt_t(nullopt);
        }
        optional_b333::new_f38e(variant_ElementOfImplCorpusType_u32::new_0_22aa(
            in_place_index_0,
            *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut inner_corpus),
        ))
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) -> optional_b333 {
        let mut inner_corpus = DomainBase_InRangeImpl_u32_u32::ParseCorpus(
            get_1_790e((*this).domains) as *const DomainBase_InRangeImpl_u32_u32,
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        if !inner_corpus.to_bool() {
            return optional_b333::new_nullopt_t(nullopt);
        }
        optional_b333::new_f38e(variant_ElementOfImplCorpusType_u32::new_1_u32_i32_u32_0(
            in_place_index_1,
            *optional_u32::__Cr_op_deref_d5339(&raw mut inner_corpus),
        ))
    }
}

impl ParseWithDomainVariant_InRangeImpl_i8_b8e5_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> optional_1494 {
        let mut inner_corpus = DomainBase_InRangeImpl_i8_i8::ParseCorpus(
            get_0_InRangeImpl_i8_7e27((*this).domains) as *const DomainBase_InRangeImpl_i8_i8,
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        if !inner_corpus.to_bool() {
            return optional_1494::new_nullopt_t(nullopt);
        }
        optional_1494::new_e1a8(variant_i8_ElementOfImplCorpusType::new_0_i8_i32_i8_0(
            in_place_index_0,
            *optional_i8::__Cr_op_deref_4a445(&raw mut inner_corpus),
        ))
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) -> optional_1494 {
        let mut inner_corpus = ElementOfImpl_i8::ParseCorpus(
            get_1_InRangeImpl_i8_e73b((*this).domains),
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        if !inner_corpus.to_bool() {
            return optional_1494::new_nullopt_t(nullopt);
        }
        optional_1494::new_e1a8(variant_i8_ElementOfImplCorpusType::new_1_3622(
            in_place_index_1,
            *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut inner_corpus),
        ))
    }
}

impl ParseWithDomainVariant_c32d_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> optional_2439 {
        let mut inner_corpus = MapImpl_Lambda_5faa::ParseCorpus(
            get_0_0957((*this).domains),
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        if !optional_a48c::to_bool(&raw const inner_corpus) {
            return optional_2439::new_nullopt_t(nullopt);
        }
        optional_2439::new_bf9a(&mut variant_1f78::new_0_fdf6(
            in_place_index_0,
            optional_a48c::__Cr_op_deref_e07d4(&raw mut inner_corpus),
        ))
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) -> optional_2439 {
        let mut inner_corpus = MapImpl_Lambda_e38c::ParseCorpus(
            get_1_e790((*this).domains),
            (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(1),
        );
        if !inner_corpus.to_bool() {
            return optional_2439::new_nullopt_t(nullopt);
        }
        optional_2439::new_bf9a(&mut variant_1f78::new_1_cd70(
            in_place_index_1,
            *optional_581d::__Cr_op_deref_dfc20(&raw mut inner_corpus),
        ))
    }
}

pub unsafe fn SerializeWithDomainTuple_Domain_Value(
    ret: *mut IRObject,
    domains: *const tuple_Domain_Value,
    corpus: *const tuple_CopyableAny,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_3a567(SerializeWithDomainTuple_Domain_Value_Lambda {
        subs,
        domains,
        corpus,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_Domain_Simd128_2911(
    ret: *mut IRObject,
    domains: *const tuple_Domain_Simd128_4860,
    corpus: *const tuple_CopyableAny_7dda,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_4_Lambda_Lambda_54_1cb67(SerializeWithDomainTuple_Domain_Simd128_2911_Lambda {
        subs,
        domains,
        corpus,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_Domain_Simd128_92cc(
    ret: *mut IRObject,
    domains: *const tuple_Domain_Simd128_7bfc,
    corpus: *const tuple_CopyableAny_aefe,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_3_Lambda_Lambda_54_27c52(SerializeWithDomainTuple_Domain_Simd128_92cc_Lambda {
        subs,
        domains,
        corpus,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_Domain_Simd128_Domain_Simd128(
    ret: *mut IRObject,
    domains: *const tuple_Domain_Simd128_Domain_Simd128,
    corpus: *const tuple_CopyableAny_CopyableAny,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_2_Lambda_Lambda_54_93d9b(SerializeWithDomainTuple_Domain_Simd128_Domain_Simd128_Lambda {
        subs,
        domains,
        corpus,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_bce0(
    ret: *mut IRObject,
    domains: *const tuple_471e,
    corpus: *const tuple_array_i32_4,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_12a82(SerializeWithDomainTuple_bce0_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_5381(ret: *mut IRObject, domains: *const tuple_b07b, corpus: *const tuple_8356) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_4_Lambda_Lambda_54_4ff0c(SerializeWithDomainTuple_5381_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_0dba(ret: *mut IRObject, domains: *const tuple_c189, corpus: *const tuple_59d1) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_2ecb1(SerializeWithDomainTuple_0dba_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_defb(ret: *mut IRObject, domains: *const tuple_cfb6, corpus: *const tuple_07ea) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_3749c(SerializeWithDomainTuple_defb_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_7e3b(
    ret: *mut IRObject,
    domains: *const tuple_774c,
    corpus: *const tuple_tuple_ElementOfImplCorpusType,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_0058b(SerializeWithDomainTuple_7e3b_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_ArbitraryImpl_bool(
    ret: *mut IRObject,
    domains: *const tuple_ArbitraryImpl_bool,
    corpus: *const tuple_bool,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_24414(SerializeWithDomainTuple_ArbitraryImpl_bool_Lambda {
        subs,
        domains,
        corpus,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_ArbitraryImpl_f64(
    ret: *mut IRObject,
    domains: *const tuple_ArbitraryImpl_f64,
    corpus: *const tuple_f64,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_463c2(SerializeWithDomainTuple_ArbitraryImpl_f64_Lambda {
        subs,
        domains,
        corpus,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_7907(
    ret: *mut IRObject,
    domains: *const tuple_8e48,
    corpus: *const tuple_string_CopyableAny,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_2_Lambda_Lambda_54_42fe4(SerializeWithDomainTuple_7907_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_ArbitraryImpl_string(
    ret: *mut IRObject,
    domains: *const tuple_ArbitraryImpl_string,
    corpus: *const tuple_string,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_3b745(SerializeWithDomainTuple_ArbitraryImpl_string_Lambda {
        subs,
        domains,
        corpus,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_ArbitraryImpl_u8_3d09(
    ret: *mut IRObject,
    domains: *const tuple_ArbitraryImpl_u8_f46a,
    corpus: *const tuple_u8_ElementOfImplCorpusType,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_2_Lambda_Lambda_54_dc855(SerializeWithDomainTuple_ArbitraryImpl_u8_3d09_Lambda {
        subs,
        domains,
        corpus,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_ArbitraryImpl_u32(
    ret: *mut IRObject,
    domains: *const tuple_ArbitraryImpl_u32,
    corpus: *const tuple_u32,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_c6c38(SerializeWithDomainTuple_ArbitraryImpl_u32_Lambda {
        subs,
        domains,
        corpus,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_02fc(
    ret: *mut IRObject,
    domains: *const tuple_6925,
    corpus: *const tuple_list_tuple_string_CopyableAny,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_74fcf(SerializeWithDomainTuple_02fc_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_a8a9(
    ret: *mut IRObject,
    domains: *const tuple_4141,
    corpus: *const tuple_list_i32_list_i32,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_2_Lambda_Lambda_54_2c6b1(SerializeWithDomainTuple_a8a9_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_ebed(
    ret: *mut IRObject,
    domains: *const tuple_3ebf,
    corpus: *const tuple_ElementOfImplCorpusType_u8,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_2_Lambda_Lambda_54_f1986(SerializeWithDomainTuple_ebed_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_de09(ret: *mut IRObject, domains: *const tuple_59cb, corpus: *const tuple_225c) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_3_Lambda_Lambda_54_e40d1(SerializeWithDomainTuple_de09_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_e203(ret: *mut IRObject, domains: *const tuple_e635, corpus: *const tuple_59c5) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_4_Lambda_Lambda_54_a1373(SerializeWithDomainTuple_e203_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_ElementOfImpl_ValueType(
    ret: *mut IRObject,
    domains: *const tuple_ElementOfImpl_ValueType,
    corpus: *const tuple_ElementOfImplCorpusType,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_ac49c(SerializeWithDomainTuple_ElementOfImpl_ValueType_Lambda {
        subs,
        domains,
        corpus,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_7789(ret: *mut IRObject, domains: *const tuple_d730, corpus: *const tuple_b38f) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_3_Lambda_Lambda_54_e0891(SerializeWithDomainTuple_7789_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_509d(ret: *mut IRObject, domains: *const tuple_38d3, corpus: *const tuple_1705) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_2_Lambda_Lambda_54_fd799(SerializeWithDomainTuple_509d_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_869f(ret: *mut IRObject, domains: *const tuple_47a8, corpus: *const tuple_292b) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_4_Lambda_Lambda_54_b3a08(SerializeWithDomainTuple_869f_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_b27d(ret: *mut IRObject, domains: *const tuple_e0ae, corpus: *const tuple_c20e) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_4_Lambda_Lambda_54_e6192(SerializeWithDomainTuple_b27d_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_3890(ret: *mut IRObject, domains: *const tuple_243e, corpus: *const tuple_8723) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_12_Lambda_Lambda_54_e393a(SerializeWithDomainTuple_3890_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_01ed(ret: *mut IRObject, domains: *const tuple_f4d3, corpus: *const tuple_5abf) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_9_Lambda_Lambda_54_e190d(SerializeWithDomainTuple_01ed_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_2e2e(ret: *mut IRObject, domains: *const tuple_1b51, corpus: *const tuple_cefd) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_13_Lambda_Lambda_54_42d1f(SerializeWithDomainTuple_2e2e_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_InRangeImpl_i8(
    ret: *mut IRObject,
    domains: *const tuple_InRangeImpl_i8,
    corpus: *const tuple_i8,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_5708b(SerializeWithDomainTuple_InRangeImpl_i8_Lambda {
        subs,
        domains,
        corpus,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_InRangeImpl_i32_70ab(
    ret: *mut IRObject,
    domains: *const tuple_InRangeImpl_i32_64c0,
    corpus: *const tuple_i32_i32_tuple_i32,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_3_Lambda_Lambda_54_40b80(SerializeWithDomainTuple_InRangeImpl_i32_70ab_Lambda {
        subs,
        domains,
        corpus,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_InRangeImpl_i32(
    ret: *mut IRObject,
    domains: *const tuple_InRangeImpl_i32,
    corpus: *const tuple_i32,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_d278d(SerializeWithDomainTuple_InRangeImpl_i32_Lambda {
        subs,
        domains,
        corpus,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_MapImpl_fn_Domain_Value(
    ret: *mut IRObject,
    domains: *const tuple_MapImpl_fn_Domain_Value,
    corpus: *const tuple_tuple_CopyableAny,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_74a64(SerializeWithDomainTuple_MapImpl_fn_Domain_Value_Lambda {
        subs,
        domains,
        corpus,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_b2cb(
    ret: *mut IRObject,
    domains: *const tuple_993b,
    corpus: *const tuple_variant_Flag_Flag,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_60bb4(SerializeWithDomainTuple_b2cb_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_684a(ret: *mut IRObject, domains: *const tuple_dfb1, corpus: *const tuple_e895) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_0a901(SerializeWithDomainTuple_684a_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_82b3(ret: *mut IRObject, domains: *const tuple_71c3, corpus: *const tuple_f893) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_2_Lambda_Lambda_54_1860a(SerializeWithDomainTuple_82b3_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_8427(
    ret: *mut IRObject,
    domains: *const tuple_aa9f,
    corpus: *const tuple_list_CopyableAny,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_f0ff2(SerializeWithDomainTuple_8427_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_89cd(ret: *mut IRObject, domains: *const tuple_ead1, corpus: *const tuple_5bd2) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_5_Lambda_Lambda_54_d9c00(SerializeWithDomainTuple_89cd_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_2073(ret: *mut IRObject, domains: *const tuple_2094, corpus: *const tuple_fff1) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_3_Lambda_Lambda_54_d15f6(SerializeWithDomainTuple_2073_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_5673(ret: *mut IRObject, domains: *const tuple_c0c3, corpus: *const tuple_a178) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_9548b(SerializeWithDomainTuple_5673_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_b70a(
    ret: *mut IRObject,
    domains: *const tuple_96b6,
    corpus: *const tuple_list_CopyableAny,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_b7fe7(SerializeWithDomainTuple_b70a_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_cea9(ret: *mut IRObject, domains: *const tuple_a17c, corpus: *const tuple_44cc) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_fafcd(SerializeWithDomainTuple_cea9_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_1a67(ret: *mut IRObject, domains: *const tuple_4e98, corpus: *const tuple_7018) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_2_Lambda_Lambda_54_1c9cf(SerializeWithDomainTuple_1a67_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_d0e9(ret: *mut IRObject, domains: *const tuple_6aaf, corpus: *const tuple_4b37) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_2_Lambda_Lambda_54_623e3(SerializeWithDomainTuple_d0e9_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_7e8f(ret: *mut IRObject, domains: *const tuple_f5b0, corpus: *const tuple_7caf) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_3_Lambda_Lambda_54_bb55f(SerializeWithDomainTuple_7e8f_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_5d71(ret: *mut IRObject, domains: *const tuple_0e87, corpus: *const tuple_d73d) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_3_Lambda_Lambda_54_248e4(SerializeWithDomainTuple_5d71_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_e702(ret: *mut IRObject, domains: *const tuple_9af5, corpus: *const tuple_8365) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_50b76(SerializeWithDomainTuple_e702_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_59b7(
    ret: *mut IRObject,
    domains: *const tuple_a93c,
    corpus: *const tuple_ASTNode_CopyableAny_CopyableAny,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_3_Lambda_Lambda_54_b6215(SerializeWithDomainTuple_59b7_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_2f7d(
    ret: *mut IRObject,
    domains: *const tuple_8976,
    corpus: *const tuple_ASTNode_CopyableAny_CopyableAny,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs: *mut vector_IRObject = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_3_Lambda_Lambda_54_4b678(SerializeWithDomainTuple_2f7d_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_Domain_Value_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_Domain_Value,
    pub corpus: *const tuple_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_8427_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_aa9f,
    pub corpus: *const tuple_list_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_de09_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_59cb,
    pub corpus: *const tuple_225c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_5d71_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_0e87,
    pub corpus: *const tuple_d73d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_ArbitraryImpl_f64_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_ArbitraryImpl_f64,
    pub corpus: *const tuple_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_59b7_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_a93c,
    pub corpus: *const tuple_ASTNode_CopyableAny_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_7e3b_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_774c,
    pub corpus: *const tuple_tuple_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_Domain_Simd128_2911_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_Domain_Simd128_4860,
    pub corpus: *const tuple_CopyableAny_7dda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_a8a9_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_4141,
    pub corpus: *const tuple_list_i32_list_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_684a_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_dfb1,
    pub corpus: *const tuple_e895,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_InRangeImpl_i8_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_InRangeImpl_i8,
    pub corpus: *const tuple_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_ebed_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_3ebf,
    pub corpus: *const tuple_ElementOfImplCorpusType_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_0dba_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_c189,
    pub corpus: *const tuple_59d1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_5381_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_b07b,
    pub corpus: *const tuple_8356,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_7907_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_8e48,
    pub corpus: *const tuple_string_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_82b3_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_71c3,
    pub corpus: *const tuple_f893,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_ArbitraryImpl_u8_3d09_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_ArbitraryImpl_u8_f46a,
    pub corpus: *const tuple_u8_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_1a67_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_4e98,
    pub corpus: *const tuple_7018,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_ArbitraryImpl_bool_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_ArbitraryImpl_bool,
    pub corpus: *const tuple_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_b27d_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_e0ae,
    pub corpus: *const tuple_c20e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_3890_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_243e,
    pub corpus: *const tuple_8723,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_5673_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_c0c3,
    pub corpus: *const tuple_a178,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_7e8f_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_f5b0,
    pub corpus: *const tuple_7caf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_01ed_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_f4d3,
    pub corpus: *const tuple_5abf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_e702_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_9af5,
    pub corpus: *const tuple_8365,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_e203_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_e635,
    pub corpus: *const tuple_59c5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_InRangeImpl_i32_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_InRangeImpl_i32,
    pub corpus: *const tuple_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_2f7d_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_8976,
    pub corpus: *const tuple_ASTNode_CopyableAny_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_ElementOfImpl_ValueType_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_ElementOfImpl_ValueType,
    pub corpus: *const tuple_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_869f_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_47a8,
    pub corpus: *const tuple_292b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_d0e9_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_6aaf,
    pub corpus: *const tuple_4b37,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_InRangeImpl_i32_70ab_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_InRangeImpl_i32_64c0,
    pub corpus: *const tuple_i32_i32_tuple_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_2e2e_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_1b51,
    pub corpus: *const tuple_cefd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_b2cb_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_993b,
    pub corpus: *const tuple_variant_Flag_Flag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_cea9_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_a17c,
    pub corpus: *const tuple_44cc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_02fc_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_6925,
    pub corpus: *const tuple_list_tuple_string_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_b70a_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_96b6,
    pub corpus: *const tuple_list_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_ArbitraryImpl_string_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_ArbitraryImpl_string,
    pub corpus: *const tuple_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_defb_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_cfb6,
    pub corpus: *const tuple_07ea,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_509d_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_38d3,
    pub corpus: *const tuple_1705,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_Domain_Simd128_Domain_Simd128_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_Domain_Simd128_Domain_Simd128,
    pub corpus: *const tuple_CopyableAny_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_Domain_Simd128_92cc_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_Domain_Simd128_7bfc,
    pub corpus: *const tuple_CopyableAny_aefe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_ArbitraryImpl_u32_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_ArbitraryImpl_u32,
    pub corpus: *const tuple_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_89cd_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_ead1,
    pub corpus: *const tuple_5bd2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_MapImpl_fn_Domain_Value_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_MapImpl_fn_Domain_Value,
    pub corpus: *const tuple_tuple_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_7789_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_d730,
    pub corpus: *const tuple_b38f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_2073_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_2094,
    pub corpus: *const tuple_fff1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_bce0_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_471e,
    pub corpus: *const tuple_array_i32_4,
}

impl SerializeWithDomainTuple_Domain_Value_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                Domain_Value::SerializeCorpus(
                    t_1.p(),
                    get_0_Domain_Value_1094((*this).domains),
                    get_0_CopyableAny_1094((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_Domain_Simd128_2911_Lambda {
    #[inline]
    pub unsafe fn call_7cea(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
        I_4: integral_constant_usize_3,
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_4, IRObject);
            vector_IRObject::push_back((*this).subs, {
                Domain_Simd128::SerializeCorpus(
                    t_1.p(),
                    get_0_Domain_Simd128_d622((*this).domains),
                    get_0_CopyableAny_9bd6((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back((*this).subs, {
                Domain_Simd128::SerializeCorpus(
                    t_2.p(),
                    get_1_Domain_Simd128_03b1((*this).domains),
                    get_1_CopyableAny_a65b((*this).corpus),
                );
                t_2.live()
            });
            vector_IRObject::push_back((*this).subs, {
                Domain_Simd128::SerializeCorpus(
                    t_3.p(),
                    get_2_Domain_Simd128_1e1c((*this).domains),
                    get_2_CopyableAny_9e14((*this).corpus),
                );
                t_3.live()
            });
            vector_IRObject::push_back((*this).subs, {
                Domain_Simd128::SerializeCorpus(
                    t_4.p(),
                    get_3_Domain_Simd128_d13d((*this).domains),
                    get_3_CopyableAny_6bc6((*this).corpus),
                );
                t_4.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_Domain_Simd128_92cc_Lambda {
    #[inline]
    pub unsafe fn call_2df9(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            vector_IRObject::push_back((*this).subs, {
                Domain_Simd128::SerializeCorpus(
                    t_1.p(),
                    get_0_Domain_Simd128_1487((*this).domains),
                    get_0_CopyableAny_63fe((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back((*this).subs, {
                Domain_Simd128::SerializeCorpus(
                    t_2.p(),
                    get_1_Domain_Simd128_a72e((*this).domains),
                    get_1_CopyableAny_3d05((*this).corpus),
                );
                t_2.live()
            });
            vector_IRObject::push_back((*this).subs, {
                Domain_Simd128::SerializeCorpus(
                    t_3.p(),
                    get_2_Domain_Simd128_d6ff((*this).domains),
                    get_2_CopyableAny_090c((*this).corpus),
                );
                t_3.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_Domain_Simd128_Domain_Simd128_Lambda {
    #[inline]
    pub unsafe fn call_3877(this: *const Self, I: integral_constant_usize_0, I_2: integral_constant_usize_1) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            vector_IRObject::push_back((*this).subs, {
                Domain_Simd128::SerializeCorpus(
                    t_1.p(),
                    get_0_Domain_Simd128_Domain_Simd128_1094((*this).domains),
                    get_0_CopyableAny_CopyableAny_1094((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back((*this).subs, {
                Domain_Simd128::SerializeCorpus(
                    t_2.p(),
                    get_1_Domain_Simd128_Domain_Simd128_1094((*this).domains),
                    get_1_CopyableAny_CopyableAny_1094((*this).corpus),
                );
                t_2.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_bce0_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                AggregateOfImpl_array_i32_4_0_8b08::SerializeCorpus(
                    t_1.p(),
                    get_0_7208((*this).domains),
                    get_0_array_i32_4_1094((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_5381_Lambda {
    #[inline]
    pub unsafe fn call_cee4(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
        I_4: integral_constant_usize_3,
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_5, IRObject);
            vector_IRObject::push_back((*this).subs, {
                AggregateOfImpl_array_Simd128_4_f915::SerializeCorpus(
                    t_1.p(),
                    get_0_5d6d((*this).domains),
                    get_0_5239((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back((*this).subs, {
                Domain_FuzzExtMulPairwiseTree::SerializeCorpus(
                    t_2.p(),
                    get_1_6af0((*this).domains),
                    get_1_1258((*this).corpus),
                );
                t_2.live()
            });
            vector_IRObject::push_back((*this).subs, {
                DomainBase_InRangeImpl_i32_i32::SerializeCorpus(
                    t_3.p(),
                    get_2_a94e((*this).domains) as *const DomainBase_InRangeImpl_i32_i32,
                    *get_2_e4ae((*this).corpus),
                );
                t_3.live()
            });
            vector_IRObject::push_back((*this).subs, {
                DomainBase_ArbitraryImpl_bool_bool::SerializeCorpus(
                    t_5.p(),
                    get_3_2d1d((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool,
                    *get_3_9fae((*this).corpus),
                );
                t_5.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_0dba_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                AggregateOfImpl_ModuleGraphSpec_b23a::SerializeCorpus(
                    t_1.p(),
                    get_0_5251((*this).domains),
                    get_0_6b59((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_defb_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                AggregateOfImpl_FieldType_1_661c::SerializeCorpus(
                    t_1.p(),
                    get_0_b7ff((*this).domains),
                    get_0_d404((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_7e3b_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                AggregateOfImpl_NumType_1_7ad2::SerializeCorpus(
                    t_1.p(),
                    get_0_02e6((*this).domains),
                    get_0_tuple_ElementOfImplCorpusType_1094((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_ArbitraryImpl_bool_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                DomainBase_ArbitraryImpl_bool_bool::SerializeCorpus(
                    t_1.p(),
                    get_0_ArbitraryImpl_bool_1094((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool,
                    *get_0_bool_1094((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_ArbitraryImpl_f64_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                DomainBase_ArbitraryImpl_f64_f64::SerializeCorpus(
                    t_1.p(),
                    get_0_ArbitraryImpl_f64_1094((*this).domains) as *const DomainBase_ArbitraryImpl_f64_f64,
                    *get_0_f64_1094((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_7907_Lambda {
    #[inline]
    pub unsafe fn call_0d33(this: *const Self, I: integral_constant_usize_0, I_2: integral_constant_usize_1) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ContainerOfImplBase_80f1::SerializeCorpus(
                    t_1.p(),
                    get_0_8a2e((*this).domains) as *const ContainerOfImplBase_80f1,
                    get_0_string_CopyableAny_1094((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back((*this).subs, {
                Domain_Value::SerializeCorpus(
                    t_2.p(),
                    get_1_898d((*this).domains),
                    get_1_string_CopyableAny_1094((*this).corpus),
                );
                t_2.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_ArbitraryImpl_string_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ContainerOfImplBase_80f1::SerializeCorpus(
                    t_1.p(),
                    get_0_ArbitraryImpl_string_1094((*this).domains) as *const ContainerOfImplBase_80f1,
                    get_0_string_1094((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_ArbitraryImpl_u8_3d09_Lambda {
    #[inline]
    pub unsafe fn call_798a(this: *const Self, I: integral_constant_usize_0, I_2: integral_constant_usize_1) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_3, IRObject);
            vector_IRObject::push_back((*this).subs, {
                DomainBase_ArbitraryImpl_u8_u8::SerializeCorpus(
                    t_1.p(),
                    get_0_50cd((*this).domains) as *const DomainBase_ArbitraryImpl_u8_u8,
                    *get_0_u8_ElementOfImplCorpusType_1094((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_EdgeKind::SerializeCorpus(
                    t_3.p(),
                    get_1_c00a((*this).domains),
                    *get_1_u8_ElementOfImplCorpusType_1094((*this).corpus),
                );
                t_3.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_ArbitraryImpl_u32_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                DomainBase_ArbitraryImpl_u32_u32::SerializeCorpus(
                    t_1.p(),
                    get_0_ArbitraryImpl_u32_1094((*this).domains) as *const DomainBase_ArbitraryImpl_u32_u32,
                    *get_0_u32_1094((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_02fc_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ContainerOfImplBase_7ef9::SerializeCorpus(
                    t_1.p(),
                    get_0_4475((*this).domains) as *const ContainerOfImplBase_7ef9,
                    get_0_list_tuple_string_CopyableAny_1094((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_a8a9_Lambda {
    #[inline]
    pub unsafe fn call_b3ae(this: *const Self, I: integral_constant_usize_0, I_2: integral_constant_usize_1) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ContainerOfImplBase_9389::SerializeCorpus(
                    t_1.p(),
                    get_0_5284((*this).domains) as *const ContainerOfImplBase_9389,
                    get_0_list_i32_list_i32_1094((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back((*this).subs, {
                ContainerOfImplBase_9389::SerializeCorpus(
                    t_2.p(),
                    get_1_c1e8((*this).domains) as *const ContainerOfImplBase_9389,
                    get_1_list_i32_list_i32_1094((*this).corpus),
                );
                t_2.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_ebed_Lambda {
    #[inline]
    pub unsafe fn call_9065(this: *const Self, I: integral_constant_usize_0, I_2: integral_constant_usize_1) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_3, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_DriverActionKind::SerializeCorpus(
                    t_1.p(),
                    get_0_b095((*this).domains),
                    *get_0_ElementOfImplCorpusType_u8_1094((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back((*this).subs, {
                DomainBase_ArbitraryImpl_u8_u8::SerializeCorpus(
                    t_3.p(),
                    get_1_0723((*this).domains) as *const DomainBase_ArbitraryImpl_u8_u8,
                    *get_1_ElementOfImplCorpusType_u8_1094((*this).corpus),
                );
                t_3.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_de09_Lambda {
    #[inline]
    pub unsafe fn call_f048(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_5, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_ThenSettleKind::SerializeCorpus(
                    t_1.p(),
                    get_0_53f6((*this).domains),
                    *get_0_3660((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_OpKind::SerializeCorpus(
                    t_3.p(),
                    get_1_6bed((*this).domains),
                    *get_1_a758((*this).corpus),
                );
                t_3.live()
            });
            vector_IRObject::push_back((*this).subs, {
                DomainBase_ArbitraryImpl_u8_u8::SerializeCorpus(
                    t_5.p(),
                    get_2_7695((*this).domains) as *const DomainBase_ArbitraryImpl_u8_u8,
                    *get_2_bccc((*this).corpus),
                );
                t_5.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_e203_Lambda {
    #[inline]
    pub unsafe fn call_c67e(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
        I_4: integral_constant_usize_3,
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_5, IRObject);
            rt::temp!(t_7, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_WrapperKind::SerializeCorpus(
                    t_1.p(),
                    get_0_f8ac((*this).domains),
                    *get_0_05b2((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_OpKind::SerializeCorpus(
                    t_3.p(),
                    get_1_3fad((*this).domains),
                    *get_1_6458((*this).corpus),
                );
                t_3.live()
            });
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_OpKind::SerializeCorpus(
                    t_5.p(),
                    get_2_c3a2((*this).domains),
                    *get_2_59c0((*this).corpus),
                );
                t_5.live()
            });
            vector_IRObject::push_back((*this).subs, {
                DomainBase_ArbitraryImpl_u8_u8::SerializeCorpus(
                    t_7.p(),
                    get_3_c155((*this).domains) as *const DomainBase_ArbitraryImpl_u8_u8,
                    *get_3_833b((*this).corpus),
                );
                t_7.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_ElementOfImpl_ValueType_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_ValueType::SerializeCorpus(
                    t_1.p(),
                    get_0_ElementOfImpl_ValueType_1094((*this).domains),
                    *get_0_ElementOfImplCorpusType_1094((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_7789_Lambda {
    #[inline]
    pub unsafe fn call_ecb3(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_4, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_1.p(),
                    get_0_b09e((*this).domains),
                    *get_0_7140((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back((*this).subs, {
                Domain_Float32::SerializeCorpus(t_3.p(), get_1_61c8((*this).domains), get_1_5ac0((*this).corpus));
                t_3.live()
            });
            vector_IRObject::push_back((*this).subs, {
                Domain_Float32::SerializeCorpus(t_4.p(), get_2_d332((*this).domains), get_2_a062((*this).corpus));
                t_4.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_509d_Lambda {
    #[inline]
    pub unsafe fn call_b371(this: *const Self, I: integral_constant_usize_0, I_2: integral_constant_usize_1) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_3, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_1.p(),
                    get_0_61f6((*this).domains),
                    *get_0_767f((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back((*this).subs, {
                Domain_Float32::SerializeCorpus(t_3.p(), get_1_2199((*this).domains), get_1_3751((*this).corpus));
                t_3.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_869f_Lambda {
    #[inline]
    pub unsafe fn call_2814(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
        I_4: integral_constant_usize_3,
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_4, IRObject);
            rt::temp!(t_6, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_1.p(),
                    get_0_4cb4((*this).domains),
                    *get_0_ee93((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back((*this).subs, {
                AggregateOfImpl_array_Simd128_3_fe02::SerializeCorpus(
                    t_3.p(),
                    get_1_20a1((*this).domains),
                    get_1_cdbe((*this).corpus),
                );
                t_3.live()
            });
            vector_IRObject::push_back((*this).subs, {
                DomainBase_InRangeImpl_i32_i32::SerializeCorpus(
                    t_4.p(),
                    get_2_4561((*this).domains) as *const DomainBase_InRangeImpl_i32_i32,
                    *get_2_5215((*this).corpus),
                );
                t_4.live()
            });
            vector_IRObject::push_back((*this).subs, {
                DomainBase_ArbitraryImpl_bool_bool::SerializeCorpus(
                    t_6.p(),
                    get_3_ae0a((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool,
                    *get_3_5322((*this).corpus),
                );
                t_6.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_b27d_Lambda {
    #[inline]
    pub unsafe fn call_631f(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
        I_4: integral_constant_usize_3,
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_5, IRObject);
            rt::temp!(t_6, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_1.p(),
                    get_0_df2e((*this).domains),
                    *get_0_f649((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_3.p(),
                    get_1_e1f2((*this).domains),
                    *get_1_ac2d((*this).corpus),
                );
                t_3.live()
            });
            vector_IRObject::push_back((*this).subs, {
                Domain_Simd128::SerializeCorpus(t_5.p(), get_2_0b3f((*this).domains), get_2_13a2((*this).corpus));
                t_5.live()
            });
            vector_IRObject::push_back((*this).subs, {
                FilterImpl_vector_FuzzBinopOp::SerializeCorpus(
                    t_6.p(),
                    get_3_c99d((*this).domains),
                    get_3_b580((*this).corpus),
                );
                t_6.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_3890_Lambda {
    #[inline]
    pub unsafe fn call_a91f(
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
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_5, IRObject);
            rt::temp!(t_7, IRObject);
            rt::temp!(t_8, IRObject);
            rt::temp!(t_9, IRObject);
            rt::temp!(t_10, IRObject);
            rt::temp!(t_11, IRObject);
            rt::temp!(t_12, IRObject);
            rt::temp!(t_13, IRObject);
            rt::temp!(t_14, IRObject);
            rt::temp!(t_16, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_1.p(),
                    get_0_0af7((*this).domains),
                    *get_0_4e5b((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_3.p(),
                    get_1_9afa((*this).domains),
                    *get_1_b959((*this).corpus),
                );
                t_3.live()
            });
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_5.p(),
                    get_2_1312((*this).domains),
                    *get_2_23cf((*this).corpus),
                );
                t_5.live()
            });
            vector_IRObject::push_back((*this).subs, {
                AggregateOfImpl_array_Simd128_4_f915::SerializeCorpus(
                    t_7.p(),
                    get_3_aaa3((*this).domains),
                    get_3_7d1f((*this).corpus),
                );
                t_7.live()
            });
            vector_IRObject::push_back((*this).subs, {
                AggregateOfImpl_array_u8_16_0_89f1::SerializeCorpus(
                    t_8.p(),
                    get_4_831a((*this).domains),
                    get_4_b96d((*this).corpus),
                );
                t_8.live()
            });
            vector_IRObject::push_back((*this).subs, {
                AggregateOfImpl_array_u8_16_0_89f1::SerializeCorpus(
                    t_9.p(),
                    get_5_82a9((*this).domains),
                    get_5_2d55((*this).corpus),
                );
                t_9.live()
            });
            vector_IRObject::push_back((*this).subs, {
                AggregateOfImpl_array_u8_16_0_89f1::SerializeCorpus(
                    t_10.p(),
                    get_6_9ded((*this).domains),
                    get_6_ebc7((*this).corpus),
                );
                t_10.live()
            });
            vector_IRObject::push_back((*this).subs, {
                AggregateOfImpl_array_u8_16_0_89f1::SerializeCorpus(
                    t_11.p(),
                    get_7_7e39((*this).domains),
                    get_7_2b99((*this).corpus),
                );
                t_11.live()
            });
            vector_IRObject::push_back((*this).subs, {
                AggregateOfImpl_array_u8_16_0_89f1::SerializeCorpus(
                    t_12.p(),
                    get_8_9065((*this).domains),
                    get_8_be3d((*this).corpus),
                );
                t_12.live()
            });
            vector_IRObject::push_back((*this).subs, {
                AggregateOfImpl_array_u8_16_0_89f1::SerializeCorpus(
                    t_13.p(),
                    get_9_81a5((*this).domains),
                    get_9_b322((*this).corpus),
                );
                t_13.live()
            });
            vector_IRObject::push_back((*this).subs, {
                DomainBase_InRangeImpl_i32_i32::SerializeCorpus(
                    t_14.p(),
                    get_10_d6cb((*this).domains) as *const DomainBase_InRangeImpl_i32_i32,
                    *get_10_8c26((*this).corpus),
                );
                t_14.live()
            });
            vector_IRObject::push_back((*this).subs, {
                DomainBase_ArbitraryImpl_bool_bool::SerializeCorpus(
                    t_16.p(),
                    get_11_334e((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool,
                    *get_11_54af((*this).corpus),
                );
                t_16.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_01ed_Lambda {
    #[inline]
    pub unsafe fn call_111b(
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
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_5, IRObject);
            rt::temp!(t_7, IRObject);
            rt::temp!(t_9, IRObject);
            rt::temp!(t_10, IRObject);
            rt::temp!(t_11, IRObject);
            rt::temp!(t_13, IRObject);
            rt::temp!(t_15, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_1.p(),
                    get_0_9799((*this).domains),
                    *get_0_b206((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_3.p(),
                    get_1_b573((*this).domains),
                    *get_1_d0df((*this).corpus),
                );
                t_3.live()
            });
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_5.p(),
                    get_2_e3c6((*this).domains),
                    *get_2_5441((*this).corpus),
                );
                t_5.live()
            });
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_7.p(),
                    get_3_3721((*this).domains),
                    *get_3_91ac((*this).corpus),
                );
                t_7.live()
            });
            vector_IRObject::push_back((*this).subs, {
                AggregateOfImpl_array_Simd128_2_fa4c::SerializeCorpus(
                    t_9.p(),
                    get_4_4b1b((*this).domains),
                    get_4_10ca((*this).corpus),
                );
                t_9.live()
            });
            vector_IRObject::push_back((*this).subs, {
                OneOfImpl_2538::SerializeCorpus(t_10.p(), get_5_81ba((*this).domains), get_5_546b((*this).corpus));
                t_10.live()
            });
            vector_IRObject::push_back((*this).subs, {
                DomainBase_InRangeImpl_u8_u8::SerializeCorpus(
                    t_11.p(),
                    get_6_fc7d((*this).domains) as *const DomainBase_InRangeImpl_u8_u8,
                    *get_6_e58f((*this).corpus),
                );
                t_11.live()
            });
            vector_IRObject::push_back((*this).subs, {
                DomainBase_InRangeImpl_i32_i32::SerializeCorpus(
                    t_13.p(),
                    get_7_fa9e((*this).domains) as *const DomainBase_InRangeImpl_i32_i32,
                    *get_7_24c7((*this).corpus),
                );
                t_13.live()
            });
            vector_IRObject::push_back((*this).subs, {
                DomainBase_ArbitraryImpl_bool_bool::SerializeCorpus(
                    t_15.p(),
                    get_8_a351((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool,
                    *get_8_9a93((*this).corpus),
                );
                t_15.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_2e2e_Lambda {
    #[inline]
    pub unsafe fn call_08c1(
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
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_5, IRObject);
            rt::temp!(t_7, IRObject);
            rt::temp!(t_9, IRObject);
            rt::temp!(t_11, IRObject);
            rt::temp!(t_13, IRObject);
            rt::temp!(t_15, IRObject);
            rt::temp!(t_17, IRObject);
            rt::temp!(t_19, IRObject);
            rt::temp!(t_21, IRObject);
            rt::temp!(t_23, IRObject);
            rt::temp!(t_25, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_1.p(),
                    get_0_3260((*this).domains),
                    *get_0_59d6((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_3.p(),
                    get_1_ab47((*this).domains),
                    *get_1_7298((*this).corpus),
                );
                t_3.live()
            });
            vector_IRObject::push_back((*this).subs, {
                DomainBase_InRangeImpl_u8_u8::SerializeCorpus(
                    t_5.p(),
                    get_2_ae75((*this).domains) as *const DomainBase_InRangeImpl_u8_u8,
                    *get_2_025d((*this).corpus),
                );
                t_5.live()
            });
            vector_IRObject::push_back((*this).subs, {
                DomainBase_InRangeImpl_u8_u8::SerializeCorpus(
                    t_7.p(),
                    get_3_b773((*this).domains) as *const DomainBase_InRangeImpl_u8_u8,
                    *get_3_1b65((*this).corpus),
                );
                t_7.live()
            });
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_9.p(),
                    get_4_3452((*this).domains),
                    *get_4_c576((*this).corpus),
                );
                t_9.live()
            });
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_11.p(),
                    get_5_cf17((*this).domains),
                    *get_5_c81b((*this).corpus),
                );
                t_11.live()
            });
            vector_IRObject::push_back((*this).subs, {
                DomainBase_InRangeImpl_u8_u8::SerializeCorpus(
                    t_13.p(),
                    get_6_da95((*this).domains) as *const DomainBase_InRangeImpl_u8_u8,
                    *get_6_fbc9((*this).corpus),
                );
                t_13.live()
            });
            vector_IRObject::push_back((*this).subs, {
                DomainBase_InRangeImpl_u8_u8::SerializeCorpus(
                    t_15.p(),
                    get_7_b030((*this).domains) as *const DomainBase_InRangeImpl_u8_u8,
                    *get_7_e085((*this).corpus),
                );
                t_15.live()
            });
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_17.p(),
                    get_8_2551((*this).domains),
                    *get_8_62d7((*this).corpus),
                );
                t_17.live()
            });
            vector_IRObject::push_back((*this).subs, {
                DomainBase_InRangeImpl_u8_u8::SerializeCorpus(
                    t_19.p(),
                    get_9_2ea2((*this).domains) as *const DomainBase_InRangeImpl_u8_u8,
                    *get_9_2301((*this).corpus),
                );
                t_19.live()
            });
            vector_IRObject::push_back((*this).subs, {
                DomainBase_ArbitraryImpl_bool_bool::SerializeCorpus(
                    t_21.p(),
                    get_10_8879((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool,
                    *get_10_d1a0((*this).corpus),
                );
                t_21.live()
            });
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_23.p(),
                    get_11_4729((*this).domains),
                    *get_11_9edb((*this).corpus),
                );
                t_23.live()
            });
            vector_IRObject::push_back((*this).subs, {
                DomainBase_ArbitraryImpl_bool_bool::SerializeCorpus(
                    t_25.p(),
                    get_12_f33a((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool,
                    *get_12_0558((*this).corpus),
                );
                t_25.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_InRangeImpl_i8_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                DomainBase_InRangeImpl_i8_i8::SerializeCorpus(
                    t_1.p(),
                    get_0_InRangeImpl_i8_1094((*this).domains) as *const DomainBase_InRangeImpl_i8_i8,
                    *get_0_i8_1094((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_InRangeImpl_i32_70ab_Lambda {
    #[inline]
    pub unsafe fn call_4b84(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_5, IRObject);
            vector_IRObject::push_back((*this).subs, {
                DomainBase_InRangeImpl_i32_i32::SerializeCorpus(
                    t_1.p(),
                    get_0_e134((*this).domains) as *const DomainBase_InRangeImpl_i32_i32,
                    *get_0_i32_i32_tuple_i32_1094((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back((*this).subs, {
                DomainBase_InRangeImpl_i32_i32::SerializeCorpus(
                    t_3.p(),
                    get_1_fd32((*this).domains) as *const DomainBase_InRangeImpl_i32_i32,
                    *get_1_i32_i32_tuple_i32_1094((*this).corpus),
                );
                t_3.live()
            });
            vector_IRObject::push_back((*this).subs, {
                MapImpl_Lambda_InRangeImpl_i32::SerializeCorpus(
                    t_5.p(),
                    get_2_a49b((*this).domains),
                    get_2_i32_i32_tuple_i32_1094((*this).corpus),
                );
                t_5.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_InRangeImpl_i32_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                DomainBase_InRangeImpl_i32_i32::SerializeCorpus(
                    t_1.p(),
                    get_0_InRangeImpl_i32_1094((*this).domains) as *const DomainBase_InRangeImpl_i32_i32,
                    *get_0_i32_1094((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_MapImpl_fn_Domain_Value_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                MapImpl_fn_Domain_Value::SerializeCorpus(
                    t_1.p(),
                    get_0_MapImpl_fn_Domain_Value_1094((*this).domains),
                    get_0_tuple_CopyableAny_1094((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_b2cb_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                OneOfImpl_9ab7::SerializeCorpus(
                    t_1.p(),
                    get_0_daad((*this).domains),
                    get_0_variant_Flag_Flag_1094((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_684a_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8::SerializeCorpus(
                    t_1.p(),
                    get_0_c635((*this).domains),
                    get_0_7dbe((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_82b3_Lambda {
    #[inline]
    pub unsafe fn call_711b(this: *const Self, I: integral_constant_usize_0, I_2: integral_constant_usize_1) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            vector_IRObject::push_back((*this).subs, {
                OneOfImpl_a0e3::SerializeCorpus(t_1.p(), get_0_b11b((*this).domains), get_0_3ec2((*this).corpus));
                t_1.live()
            });
            vector_IRObject::push_back((*this).subs, {
                DomainBase_ArbitraryImpl_bool_bool::SerializeCorpus(
                    t_2.p(),
                    get_1_ee9c((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool,
                    *get_1_e5be((*this).corpus),
                );
                t_2.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_8427_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ContainerOfImplBase_69ee::SerializeCorpus(
                    t_1.p(),
                    get_0_a250((*this).domains) as *const ContainerOfImplBase_69ee,
                    get_0_list_CopyableAny_1094((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_89cd_Lambda {
    #[inline]
    pub unsafe fn call_cf0a(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
        I_4: integral_constant_usize_3,
        I_5: integral_constant_usize_4,
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_4, IRObject);
            rt::temp!(t_6, IRObject);
            rt::temp!(t_7, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ContainerOfImplBase_89a0::SerializeCorpus(
                    t_1.p(),
                    get_0_25bd((*this).domains) as *const ContainerOfImplBase_89a0,
                    get_0_92a4((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_DefaultExportKind::SerializeCorpus(
                    t_2.p(),
                    get_1_19e0((*this).domains),
                    *get_1_d4ce((*this).corpus),
                );
                t_2.live()
            });
            vector_IRObject::push_back((*this).subs, {
                DomainBase_InRangeImpl_u8_u8::SerializeCorpus(
                    t_4.p(),
                    get_2_39d7((*this).domains) as *const DomainBase_InRangeImpl_u8_u8,
                    *get_2_e70c((*this).corpus),
                );
                t_4.live()
            });
            vector_IRObject::push_back((*this).subs, {
                AggregateOfImpl_ThenExportSpec_1_e32b::SerializeCorpus(
                    t_6.p(),
                    get_3_a970((*this).domains),
                    get_3_2e56((*this).corpus),
                );
                t_6.live()
            });
            vector_IRObject::push_back((*this).subs, {
                ContainerOfImplBase_72c1::SerializeCorpus(
                    t_7.p(),
                    get_4_285a((*this).domains) as *const ContainerOfImplBase_72c1,
                    get_4_da6a((*this).corpus),
                );
                t_7.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_2073_Lambda {
    #[inline]
    pub unsafe fn call_4424(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ContainerOfImplBase_db18::SerializeCorpus(
                    t_1.p(),
                    get_0_ee87((*this).domains) as *const ContainerOfImplBase_db18,
                    get_0_64e6((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back((*this).subs, {
                ContainerOfImplBase_eb73::SerializeCorpus(
                    t_2.p(),
                    get_1_b668((*this).domains) as *const ContainerOfImplBase_eb73,
                    get_1_0c85((*this).corpus),
                );
                t_2.live()
            });
            vector_IRObject::push_back((*this).subs, {
                ContainerOfImplBase_2a4c::SerializeCorpus(
                    t_3.p(),
                    get_2_a6d9((*this).domains) as *const ContainerOfImplBase_2a4c,
                    get_2_9b30((*this).corpus),
                );
                t_3.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_5673_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ContainerOfImplBase_806d::SerializeCorpus(
                    t_1.p(),
                    get_0_e185((*this).domains) as *const ContainerOfImplBase_806d,
                    get_0_abc4((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_b70a_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ContainerOfImplBase_4c63::SerializeCorpus(
                    t_1.p(),
                    get_0_53bc((*this).domains) as *const ContainerOfImplBase_4c63,
                    get_0_list_CopyableAny_1094((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_cea9_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ContainerOfImplBase_7eda::SerializeCorpus(
                    t_1.p(),
                    get_0_ad42((*this).domains) as *const ContainerOfImplBase_7eda,
                    get_0_5aa3((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_1a67_Lambda {
    #[inline]
    pub unsafe fn call_ec3b(this: *const Self, I: integral_constant_usize_0, I_2: integral_constant_usize_1) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ContainerOfImplBase_3ae1::SerializeCorpus(
                    t_1.p(),
                    get_0_f986((*this).domains) as *const ContainerOfImplBase_3ae1,
                    get_0_6907((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_bool::SerializeCorpus(t_2.p(), get_1_899d((*this).domains), *get_1_4cda((*this).corpus));
                t_2.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_d0e9_Lambda {
    #[inline]
    pub unsafe fn call_0c2e(this: *const Self, I: integral_constant_usize_0, I_2: integral_constant_usize_1) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            vector_IRObject::push_back((*this).subs, {
                ContainerOfImplBase_3040::SerializeCorpus(
                    t_1.p(),
                    get_0_6e4e((*this).domains) as *const ContainerOfImplBase_3040,
                    get_0_c41f((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back((*this).subs, {
                ContainerOfImplBase_3040::SerializeCorpus(
                    t_2.p(),
                    get_1_449c((*this).domains) as *const ContainerOfImplBase_3040,
                    get_1_56f3((*this).corpus),
                );
                t_2.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_7e8f_Lambda {
    #[inline]
    pub unsafe fn call_dce2(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_4, IRObject);
            vector_IRObject::push_back((*this).subs, {
                VariantOfImpl_53a7::SerializeCorpus(t_1.p(), get_0_1319((*this).domains), get_0_e12d((*this).corpus));
                t_1.live()
            });
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_SharedFlag::SerializeCorpus(
                    t_2.p(),
                    get_1_6275((*this).domains),
                    *get_1_f527((*this).corpus),
                );
                t_2.live()
            });
            vector_IRObject::push_back((*this).subs, {
                ElementOfImpl_Nullability::SerializeCorpus(
                    t_4.p(),
                    get_2_8a2d((*this).domains),
                    *get_2_b0b8((*this).corpus),
                );
                t_4.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_5d71_Lambda {
    #[inline]
    pub unsafe fn call_b1d9(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_4, IRObject);
            vector_IRObject::push_back((*this).subs, {
                VariantOfImpl_fd79::SerializeCorpus(t_1.p(), get_0_7aeb((*this).domains), get_0_a029((*this).corpus));
                t_1.live()
            });
            vector_IRObject::push_back((*this).subs, {
                DomainBase_ArbitraryImpl_bool_bool::SerializeCorpus(
                    t_2.p(),
                    get_1_5fd1((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool,
                    *get_1_827e((*this).corpus),
                );
                t_2.live()
            });
            vector_IRObject::push_back((*this).subs, {
                OneOfImpl_bebd::SerializeCorpus(t_4.p(), get_2_fa6f((*this).domains), get_2_9c2a((*this).corpus));
                t_4.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_e702_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back((*this).subs, {
                VariantOfImpl_8c94::SerializeCorpus(t_1.p(), get_0_c0c3((*this).domains), get_0_d9c5((*this).corpus));
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_59b7_Lambda {
    #[inline]
    pub unsafe fn call_c6a6(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            vector_IRObject::push_back((*this).subs, {
                InGrammarImpl_PatternNode::SerializeCorpus(
                    t_1.p(),
                    get_0_7066((*this).domains),
                    get_0_ASTNode_bb29((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back((*this).subs, {
                Domain_Flags::SerializeCorpus(t_2.p(), get_1_bdd0((*this).domains), get_1_ASTNode_e8f0((*this).corpus));
                t_2.live()
            });
            vector_IRObject::push_back((*this).subs, {
                Domain_vector_u8::SerializeCorpus(
                    t_3.p(),
                    get_2_0859((*this).domains),
                    get_2_ASTNode_0935((*this).corpus),
                );
                t_3.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_2f7d_Lambda {
    #[inline]
    pub unsafe fn call_3790(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            vector_IRObject::push_back((*this).subs, {
                InGrammarImpl_PatternNode::SerializeCorpus(
                    t_1.p(),
                    get_0_bea3((*this).domains),
                    get_0_ASTNode_bb29((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back((*this).subs, {
                Domain_Flags::SerializeCorpus(t_2.p(), get_1_61b6((*this).domains), get_1_ASTNode_e8f0((*this).corpus));
                t_2.live()
            });
            vector_IRObject::push_back((*this).subs, {
                Domain_vector_u16::SerializeCorpus(
                    t_3.p(),
                    get_2_9ead((*this).domains),
                    get_2_ASTNode_0935((*this).corpus),
                );
                t_3.live()
            });
        }
    }
}

// Parse a corpus given a tuple of domains, skipping the first `skip` subs.
pub unsafe fn ParseWithDomainTuple_Domain_Value(
    ret: *mut optional_tuple_CopyableAny,
    domains: *const tuple_Domain_Value,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        *ret = optional_tuple_CopyableAny::new_nullopt_t(nullopt);
        return;
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_a7080(
        ret,
        ParseWithDomainTuple_Domain_Value_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn ParseWithDomainTuple_Domain_Simd128_27d4(
    ret: *mut optional_3f1c,
    domains: *const tuple_Domain_Simd128_4860,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 4usize.wrapping_add(skip as usize)
    {
        *ret = optional_3f1c::new_nullopt_t(nullopt);
        return;
    }
    internal_ApplyIndex_4_Lambda_Lambda_54_d6606(
        ret,
        ParseWithDomainTuple_Domain_Simd128_27d4_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn ParseWithDomainTuple_Domain_Simd128_4fab(
    ret: *mut optional_084a,
    domains: *const tuple_Domain_Simd128_7bfc,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 3usize.wrapping_add(skip as usize)
    {
        *ret = optional_084a::new_nullopt_t(nullopt);
        return;
    }
    internal_ApplyIndex_3_Lambda_Lambda_54_3aa8f(
        ret,
        ParseWithDomainTuple_Domain_Simd128_4fab_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn ParseWithDomainTuple_Domain_Simd128_Domain_Simd128(
    ret: *mut optional_tuple_CopyableAny_CopyableAny,
    domains: *const tuple_Domain_Simd128_Domain_Simd128,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 2usize.wrapping_add(skip as usize)
    {
        *ret = optional_tuple_CopyableAny_CopyableAny::new_nullopt_t(nullopt);
        return;
    }
    internal_ApplyIndex_2_Lambda_Lambda_54_d232e(
        ret,
        ParseWithDomainTuple_Domain_Simd128_Domain_Simd128_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn ParseWithDomainTuple_4208(
    domains: *const tuple_471e,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_tuple_array_i32_4 {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        return optional_tuple_array_i32_4::new(nullopt);
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_26acd(ParseWithDomainTuple_4208_Lambda {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_8c7d(
    ret: *mut optional_6695,
    domains: *const tuple_b07b,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 4usize.wrapping_add(skip as usize)
    {
        *ret = optional_6695::new(nullopt);
        return;
    }
    internal_ApplyIndex_4_Lambda_Lambda_54_6adf7(
        ret,
        ParseWithDomainTuple_8c7d_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn ParseWithDomainTuple_e5d7(
    ret: *mut optional_59f0,
    domains: *const tuple_c189,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        *ret = optional_59f0::new(nullopt);
        return;
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_0cd12(
        ret,
        ParseWithDomainTuple_e5d7_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn ParseWithDomainTuple_78e3(
    domains: *const tuple_cfb6,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_de5d {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        return optional_de5d::new(nullopt);
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_3b12a(ParseWithDomainTuple_78e3_Lambda {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_2b79(
    domains: *const tuple_774c,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_581d {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        return optional_581d::new(nullopt);
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_8b0ea(ParseWithDomainTuple_2b79_Lambda {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_ArbitraryImpl_bool(
    domains: *const tuple_ArbitraryImpl_bool,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_tuple_bool {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        return optional_tuple_bool::new(nullopt);
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_28a0b(ParseWithDomainTuple_ArbitraryImpl_bool_Lambda {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_ArbitraryImpl_f64(
    domains: *const tuple_ArbitraryImpl_f64,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_tuple_f64 {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        return optional_tuple_f64::new(nullopt);
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_895bb(ParseWithDomainTuple_ArbitraryImpl_f64_Lambda {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_beac(
    ret: *mut optional_tuple_string_CopyableAny,
    domains: *const tuple_8e48,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 2usize.wrapping_add(skip as usize)
    {
        *ret = optional_tuple_string_CopyableAny::new(nullopt);
        return;
    }
    internal_ApplyIndex_2_Lambda_Lambda_54_57e34(
        ret,
        ParseWithDomainTuple_beac_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn ParseWithDomainTuple_ArbitraryImpl_string(
    ret: *mut optional_tuple_string,
    domains: *const tuple_ArbitraryImpl_string,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        *ret = optional_tuple_string::new(nullopt);
        return;
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_2570f(
        ret,
        ParseWithDomainTuple_ArbitraryImpl_string_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn ParseWithDomainTuple_ArbitraryImpl_u8_2e74(
    domains: *const tuple_ArbitraryImpl_u8_f46a,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_tuple_u8_ElementOfImplCorpusType {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 2usize.wrapping_add(skip as usize)
    {
        return optional_tuple_u8_ElementOfImplCorpusType::new(nullopt);
    }
    internal_ApplyIndex_2_Lambda_Lambda_54_584ea(ParseWithDomainTuple_ArbitraryImpl_u8_2e74_Lambda {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_ArbitraryImpl_u32(
    domains: *const tuple_ArbitraryImpl_u32,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_tuple_u32 {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        return optional_tuple_u32::new(nullopt);
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_b9d70(ParseWithDomainTuple_ArbitraryImpl_u32_Lambda {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_41d1(
    ret: *mut optional_720b,
    domains: *const tuple_6925,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        *ret = optional_720b::new(nullopt);
        return;
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_d9985(
        ret,
        ParseWithDomainTuple_41d1_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn ParseWithDomainTuple_a4b2(
    ret: *mut optional_tuple_list_i32_list_i32,
    domains: *const tuple_4141,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 2usize.wrapping_add(skip as usize)
    {
        *ret = optional_tuple_list_i32_list_i32::new(nullopt);
        return;
    }
    internal_ApplyIndex_2_Lambda_Lambda_54_90329(
        ret,
        ParseWithDomainTuple_a4b2_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn ParseWithDomainTuple_ff14(
    domains: *const tuple_3ebf,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_tuple_ElementOfImplCorpusType_u8 {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 2usize.wrapping_add(skip as usize)
    {
        return optional_tuple_ElementOfImplCorpusType_u8::new(nullopt);
    }
    internal_ApplyIndex_2_Lambda_Lambda_54_371ef(ParseWithDomainTuple_ff14_Lambda {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_db09(
    domains: *const tuple_59cb,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_ed23 {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 3usize.wrapping_add(skip as usize)
    {
        return optional_ed23::new_nullopt_t(nullopt);
    }
    internal_ApplyIndex_3_Lambda_Lambda_54_e141e(ParseWithDomainTuple_db09_Lambda {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_89a2(
    domains: *const tuple_e635,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_68f1 {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 4usize.wrapping_add(skip as usize)
    {
        return optional_68f1::new(nullopt);
    }
    internal_ApplyIndex_4_Lambda_Lambda_54_5b275(ParseWithDomainTuple_89a2_Lambda {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_ElementOfImpl_ValueType(
    domains: *const tuple_ElementOfImpl_ValueType,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_tuple_ElementOfImplCorpusType {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        return optional_tuple_ElementOfImplCorpusType::new(nullopt);
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_b5ab7(ParseWithDomainTuple_ElementOfImpl_ValueType_Lambda {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_4a73(
    ret: *mut optional_bd5e,
    domains: *const tuple_d730,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 3usize.wrapping_add(skip as usize)
    {
        *ret = optional_bd5e::new(nullopt);
        return;
    }
    internal_ApplyIndex_3_Lambda_Lambda_54_6c986(
        ret,
        ParseWithDomainTuple_4a73_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn ParseWithDomainTuple_fac8(
    ret: *mut optional_1b9b,
    domains: *const tuple_38d3,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 2usize.wrapping_add(skip as usize)
    {
        *ret = optional_1b9b::new(nullopt);
        return;
    }
    internal_ApplyIndex_2_Lambda_Lambda_54_779b0(
        ret,
        ParseWithDomainTuple_fac8_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn ParseWithDomainTuple_dc82(
    ret: *mut optional_226f,
    domains: *const tuple_47a8,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 4usize.wrapping_add(skip as usize)
    {
        *ret = optional_226f::new(nullopt);
        return;
    }
    internal_ApplyIndex_4_Lambda_Lambda_54_b04c8(
        ret,
        ParseWithDomainTuple_dc82_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn ParseWithDomainTuple_812e(
    ret: *mut optional_7039,
    domains: *const tuple_e0ae,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 4usize.wrapping_add(skip as usize)
    {
        *ret = optional_7039::new(nullopt);
        return;
    }
    internal_ApplyIndex_4_Lambda_Lambda_54_55eda(
        ret,
        ParseWithDomainTuple_812e_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn ParseWithDomainTuple_c5f8(
    ret: *mut optional_36eb,
    domains: *const tuple_243e,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 12usize.wrapping_add(skip as usize)
    {
        optional_36eb::ctor(ret, nullopt);
        return;
    }
    internal_ApplyIndex_12_Lambda_Lambda_54_3eb8a(
        ret,
        ParseWithDomainTuple_c5f8_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn ParseWithDomainTuple_f58d(
    ret: *mut optional_73e7,
    domains: *const tuple_f4d3,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 9usize.wrapping_add(skip as usize)
    {
        *ret = optional_73e7::new(nullopt);
        return;
    }
    internal_ApplyIndex_9_Lambda_Lambda_54_0daf8(
        ret,
        ParseWithDomainTuple_f58d_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn ParseWithDomainTuple_9a57(
    domains: *const tuple_1b51,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_dc40 {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 13usize.wrapping_add(skip as usize)
    {
        return optional_dc40::new(nullopt);
    }
    internal_ApplyIndex_13_Lambda_Lambda_54_9f555(ParseWithDomainTuple_9a57_Lambda {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_InRangeImpl_i8(
    domains: *const tuple_InRangeImpl_i8,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_tuple_i8 {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        return optional_tuple_i8::new(nullopt);
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_8d840(ParseWithDomainTuple_InRangeImpl_i8_Lambda {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_InRangeImpl_i32_8f61(
    domains: *const tuple_InRangeImpl_i32_64c0,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_tuple_i32_i32_tuple_i32 {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 3usize.wrapping_add(skip as usize)
    {
        return optional_tuple_i32_i32_tuple_i32::new(nullopt);
    }
    internal_ApplyIndex_3_Lambda_Lambda_54_35667(ParseWithDomainTuple_InRangeImpl_i32_8f61_Lambda {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_InRangeImpl_i32(
    domains: *const tuple_InRangeImpl_i32,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_tuple_i32 {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        return optional_tuple_i32::new(nullopt);
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_eaff2(ParseWithDomainTuple_InRangeImpl_i32_Lambda {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_MapImpl_fn_Domain_Value(
    ret: *mut optional_tuple_tuple_CopyableAny,
    domains: *const tuple_MapImpl_fn_Domain_Value,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        *ret = optional_tuple_tuple_CopyableAny::new(nullopt);
        return;
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_7d2f4(
        ret,
        ParseWithDomainTuple_MapImpl_fn_Domain_Value_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn ParseWithDomainTuple_d299(
    domains: *const tuple_993b,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_tuple_variant_Flag_Flag {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        return optional_tuple_variant_Flag_Flag::new(nullopt);
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_ab7aa(ParseWithDomainTuple_d299_Lambda {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_55a2(
    domains: *const tuple_dfb1,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_f4fa {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        return optional_f4fa::new(nullopt);
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_87c00(ParseWithDomainTuple_55a2_Lambda {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_309b(
    domains: *const tuple_71c3,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_726f {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 2usize.wrapping_add(skip as usize)
    {
        return optional_726f::new_nullopt_t(nullopt);
    }
    internal_ApplyIndex_2_Lambda_Lambda_54_2c676(ParseWithDomainTuple_309b_Lambda {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_fdf6(
    ret: *mut optional_tuple_list_CopyableAny,
    domains: *const tuple_aa9f,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        *ret = optional_tuple_list_CopyableAny::new(nullopt);
        return;
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_ab234(
        ret,
        ParseWithDomainTuple_fdf6_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn ParseWithDomainTuple_40b7(
    ret: *mut optional_e6e0,
    domains: *const tuple_ead1,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 5usize.wrapping_add(skip as usize)
    {
        *ret = optional_e6e0::new(nullopt);
        return;
    }
    internal_ApplyIndex_5_Lambda_Lambda_54_d2ee5(
        ret,
        ParseWithDomainTuple_40b7_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn ParseWithDomainTuple_9d5f(
    ret: *mut optional_1eb2,
    domains: *const tuple_2094,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 3usize.wrapping_add(skip as usize)
    {
        *ret = optional_1eb2::new_nullopt_t(nullopt);
        return;
    }
    internal_ApplyIndex_3_Lambda_Lambda_54_1546e(
        ret,
        ParseWithDomainTuple_9d5f_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn ParseWithDomainTuple_c862(
    ret: *mut optional_2a9b,
    domains: *const tuple_c0c3,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        *ret = optional_2a9b::new(nullopt);
        return;
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_4d85c(
        ret,
        ParseWithDomainTuple_c862_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn ParseWithDomainTuple_9b85(
    ret: *mut optional_tuple_list_CopyableAny,
    domains: *const tuple_96b6,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        *ret = optional_tuple_list_CopyableAny::new(nullopt);
        return;
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_91c46(
        ret,
        ParseWithDomainTuple_9b85_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn ParseWithDomainTuple_1c77(
    ret: *mut optional_c6bf,
    domains: *const tuple_a17c,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        *ret = optional_c6bf::new(nullopt);
        return;
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_5e016(
        ret,
        ParseWithDomainTuple_1c77_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn ParseWithDomainTuple_080f(
    ret: *mut optional_13db,
    domains: *const tuple_4e98,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 2usize.wrapping_add(skip as usize)
    {
        *ret = optional_13db::new(nullopt);
        return;
    }
    internal_ApplyIndex_2_Lambda_Lambda_54_ea7c5(
        ret,
        ParseWithDomainTuple_080f_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn ParseWithDomainTuple_4219(
    ret: *mut optional_837a,
    domains: *const tuple_6aaf,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 2usize.wrapping_add(skip as usize)
    {
        *ret = optional_837a::new(nullopt);
        return;
    }
    internal_ApplyIndex_2_Lambda_Lambda_54_d8c95(
        ret,
        ParseWithDomainTuple_4219_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn ParseWithDomainTuple_78c5(
    domains: *const tuple_f5b0,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_5011 {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 3usize.wrapping_add(skip as usize)
    {
        return optional_5011::new(nullopt);
    }
    internal_ApplyIndex_3_Lambda_Lambda_54_48383(ParseWithDomainTuple_78c5_Lambda {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_73e0(
    ret: *mut optional_2562,
    domains: *const tuple_0e87,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 3usize.wrapping_add(skip as usize)
    {
        *ret = optional_2562::new(nullopt);
        return;
    }
    internal_ApplyIndex_3_Lambda_Lambda_54_e8532(
        ret,
        ParseWithDomainTuple_73e0_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn ParseWithDomainTuple_ed81(
    domains: *const tuple_9af5,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_a48c {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 1usize.wrapping_add(skip as usize)
    {
        return optional_a48c::new(nullopt);
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_c7fb7(ParseWithDomainTuple_ed81_Lambda {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_36ae(
    ret: *mut optional_d8ef,
    domains: *const tuple_a93c,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 3usize.wrapping_add(skip as usize)
    {
        *ret = optional_d8ef::new(nullopt);
        return;
    }
    internal_ApplyIndex_3_Lambda_Lambda_54_bb702(
        ret,
        ParseWithDomainTuple_36ae_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn ParseWithDomainTuple_6d3d(
    ret: *mut optional_d8ef,
    domains: *const tuple_8976,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !optional_Span_const_IRObject::to_bool(&raw const subs)
        || (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() != 3usize.wrapping_add(skip as usize)
    {
        *ret = optional_d8ef::new(nullopt);
        return;
    }
    internal_ApplyIndex_3_Lambda_Lambda_54_0768c(
        ret,
        ParseWithDomainTuple_6d3d_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_Domain_Value_Lambda {
    pub domains: *const tuple_Domain_Value,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_fdf6_Lambda {
    pub domains: *const tuple_aa9f,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_db09_Lambda {
    pub domains: *const tuple_59cb,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_73e0_Lambda {
    pub domains: *const tuple_0e87,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_ArbitraryImpl_f64_Lambda {
    pub domains: *const tuple_ArbitraryImpl_f64,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_36ae_Lambda {
    pub domains: *const tuple_a93c,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_2b79_Lambda {
    pub domains: *const tuple_774c,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_Domain_Simd128_27d4_Lambda {
    pub domains: *const tuple_Domain_Simd128_4860,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_a4b2_Lambda {
    pub domains: *const tuple_4141,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_55a2_Lambda {
    pub domains: *const tuple_dfb1,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_InRangeImpl_i8_Lambda {
    pub domains: *const tuple_InRangeImpl_i8,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_ff14_Lambda {
    pub domains: *const tuple_3ebf,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_e5d7_Lambda {
    pub domains: *const tuple_c189,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_8c7d_Lambda {
    pub domains: *const tuple_b07b,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_beac_Lambda {
    pub domains: *const tuple_8e48,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_309b_Lambda {
    pub domains: *const tuple_71c3,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_ArbitraryImpl_u8_2e74_Lambda {
    pub domains: *const tuple_ArbitraryImpl_u8_f46a,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_080f_Lambda {
    pub domains: *const tuple_4e98,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_ArbitraryImpl_bool_Lambda {
    pub domains: *const tuple_ArbitraryImpl_bool,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_812e_Lambda {
    pub domains: *const tuple_e0ae,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_c5f8_Lambda {
    pub domains: *const tuple_243e,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_c862_Lambda {
    pub domains: *const tuple_c0c3,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_78c5_Lambda {
    pub domains: *const tuple_f5b0,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_f58d_Lambda {
    pub domains: *const tuple_f4d3,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_ed81_Lambda {
    pub domains: *const tuple_9af5,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_89a2_Lambda {
    pub domains: *const tuple_e635,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_InRangeImpl_i32_Lambda {
    pub domains: *const tuple_InRangeImpl_i32,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_6d3d_Lambda {
    pub domains: *const tuple_8976,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_ElementOfImpl_ValueType_Lambda {
    pub domains: *const tuple_ElementOfImpl_ValueType,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_dc82_Lambda {
    pub domains: *const tuple_47a8,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_4219_Lambda {
    pub domains: *const tuple_6aaf,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_InRangeImpl_i32_8f61_Lambda {
    pub domains: *const tuple_InRangeImpl_i32_64c0,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_9a57_Lambda {
    pub domains: *const tuple_1b51,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_d299_Lambda {
    pub domains: *const tuple_993b,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_1c77_Lambda {
    pub domains: *const tuple_a17c,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_41d1_Lambda {
    pub domains: *const tuple_6925,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_9b85_Lambda {
    pub domains: *const tuple_96b6,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_ArbitraryImpl_string_Lambda {
    pub domains: *const tuple_ArbitraryImpl_string,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_78e3_Lambda {
    pub domains: *const tuple_cfb6,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_fac8_Lambda {
    pub domains: *const tuple_38d3,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_Domain_Simd128_Domain_Simd128_Lambda {
    pub domains: *const tuple_Domain_Simd128_Domain_Simd128,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_Domain_Simd128_4fab_Lambda {
    pub domains: *const tuple_Domain_Simd128_7bfc,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_ArbitraryImpl_u32_Lambda {
    pub domains: *const tuple_ArbitraryImpl_u32,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_40b7_Lambda {
    pub domains: *const tuple_ead1,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_MapImpl_fn_Domain_Value_Lambda {
    pub domains: *const tuple_MapImpl_fn_Domain_Value,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_4a73_Lambda {
    pub domains: *const tuple_d730,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_9d5f_Lambda {
    pub domains: *const tuple_2094,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_4208_Lambda {
    pub domains: *const tuple_471e,
    pub subs: *mut optional_Span_const_IRObject,
    pub skip: *mut i32,
}

impl ParseWithDomainTuple_Domain_Value_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut optional_tuple_CopyableAny,
        this: *const Self,
        I: integral_constant_usize_0,
    ) {
        {
            rt::temp!(t_1, optional_CopyableAny);
            ParseWithDomainTuple_Domain_Value_Lambda_call_integral_constant_usize_0_Lambda::call_optional_CopyableAny(
                ret,
                &ParseWithDomainTuple_Domain_Value_Lambda_call_integral_constant_usize_0_Lambda { _empty: 0 },
                {
                    Domain_Value::ParseCorpus(
                        t_1.p(),
                        get_0_Domain_Value_1094((*this).domains),
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
            );
        }
    }
}

impl ParseWithDomainTuple_Domain_Simd128_27d4_Lambda {
    #[inline]
    pub unsafe fn call_c2df(
        ret: *mut optional_3f1c,
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
        I_4: integral_constant_usize_3,
    ) {
        {
            rt::temp!(t_1, optional_CopyableAny);
            rt::temp!(t_2, optional_CopyableAny);
            rt::temp!(t_3, optional_CopyableAny);
            rt::temp!(t_4, optional_CopyableAny);
            ParseWithDomainTuple_Domain_Simd128_27d4_Lambda_call_c2df_Lambda::call_fc25(
                ret,
                &ParseWithDomainTuple_Domain_Simd128_27d4_Lambda_call_c2df_Lambda { _empty: 0 },
                {
                    Domain_Simd128::ParseCorpus(
                        t_1.p(),
                        get_0_Domain_Simd128_d622((*this).domains),
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                {
                    Domain_Simd128::ParseCorpus(
                        t_2.p(),
                        get_1_Domain_Simd128_03b1((*this).domains),
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I_2.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
                {
                    Domain_Simd128::ParseCorpus(
                        t_3.p(),
                        get_2_Domain_Simd128_1e1c((*this).domains),
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I_3.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_3.live()
                },
                {
                    Domain_Simd128::ParseCorpus(
                        t_4.p(),
                        get_3_Domain_Simd128_d13d((*this).domains),
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I_4.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_4.live()
                },
            );
        }
    }
}

impl ParseWithDomainTuple_Domain_Simd128_4fab_Lambda {
    #[inline]
    pub unsafe fn call_8a6b(
        ret: *mut optional_084a,
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) {
        {
            rt::temp!(t_1, optional_CopyableAny);
            rt::temp!(t_2, optional_CopyableAny);
            rt::temp!(t_3, optional_CopyableAny);
            ParseWithDomainTuple_Domain_Simd128_4fab_Lambda_call_8a6b_Lambda::call_ea77(
                ret,
                &ParseWithDomainTuple_Domain_Simd128_4fab_Lambda_call_8a6b_Lambda { _empty: 0 },
                {
                    Domain_Simd128::ParseCorpus(
                        t_1.p(),
                        get_0_Domain_Simd128_1487((*this).domains),
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                {
                    Domain_Simd128::ParseCorpus(
                        t_2.p(),
                        get_1_Domain_Simd128_a72e((*this).domains),
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I_2.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
                {
                    Domain_Simd128::ParseCorpus(
                        t_3.p(),
                        get_2_Domain_Simd128_d6ff((*this).domains),
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I_3.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_3.live()
                },
            );
        }
    }
}

impl ParseWithDomainTuple_Domain_Simd128_Domain_Simd128_Lambda {
    #[inline]
    pub unsafe fn call_09c4(
        ret: *mut optional_tuple_CopyableAny_CopyableAny,
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
    ) {
        {
            rt::temp!(t_1, optional_CopyableAny);
            rt::temp!(t_2, optional_CopyableAny);
            ParseWithDomainTuple_Domain_Simd128_Domain_Simd128_Lambda_call_09c4_Lambda::call_e024(
                ret,
                &ParseWithDomainTuple_Domain_Simd128_Domain_Simd128_Lambda_call_09c4_Lambda { _empty: 0 },
                {
                    Domain_Simd128::ParseCorpus(
                        t_1.p(),
                        get_0_Domain_Simd128_Domain_Simd128_1094((*this).domains),
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                {
                    Domain_Simd128::ParseCorpus(
                        t_2.p(),
                        get_1_Domain_Simd128_Domain_Simd128_1094((*this).domains),
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I_2.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
            );
        }
    }
}

impl ParseWithDomainTuple_4208_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        this: *const Self,
        I: integral_constant_usize_0,
    ) -> optional_tuple_array_i32_4 {
        ParseWithDomainTuple_4208_Lambda_call_integral_constant_usize_0_Lambda::call_optional_array_i32_4(
            &ParseWithDomainTuple_4208_Lambda_call_integral_constant_usize_0_Lambda { _empty: 0 },
            AggregateOfImpl_array_i32_4_0_8b08::ParseCorpus(
                get_0_7208((*this).domains),
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTuple_8c7d_Lambda {
    #[inline]
    pub unsafe fn call_e103(
        ret: *mut optional_6695,
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
        I_4: integral_constant_usize_3,
    ) {
        {
            rt::temp!(t_1, optional_3f1c);
            rt::temp!(t_2, optional_CopyableAny);
            ParseWithDomainTuple_8c7d_Lambda_call_e103_Lambda::call_0f60(
                ret,
                &ParseWithDomainTuple_8c7d_Lambda_call_e103_Lambda { _empty: 0 },
                {
                    AggregateOfImpl_array_Simd128_4_f915::ParseCorpus(
                        t_1.p(),
                        get_0_5d6d((*this).domains),
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                {
                    Domain_FuzzExtMulPairwiseTree::ParseCorpus(
                        t_2.p(),
                        get_1_6af0((*this).domains),
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I_2.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
                DomainBase_InRangeImpl_i32_i32::ParseCorpus(
                    get_2_a94e((*this).domains) as *const DomainBase_InRangeImpl_i32_i32,
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I_3.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBase_ArbitraryImpl_bool_bool::ParseCorpus(
                    get_3_2d1d((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool,
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I_4.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
            );
        }
    }
}

impl ParseWithDomainTuple_e5d7_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut optional_59f0,
        this: *const Self,
        I: integral_constant_usize_0,
    ) {
        {
            rt::temp!(t_1, optional_1eb2);
            ParseWithDomainTuple_e5d7_Lambda_call_integral_constant_usize_0_Lambda::call_12cd(
                ret,
                &ParseWithDomainTuple_e5d7_Lambda_call_integral_constant_usize_0_Lambda { _empty: 0 },
                {
                    AggregateOfImpl_ModuleGraphSpec_b23a::ParseCorpus(
                        t_1.p(),
                        get_0_5251((*this).domains),
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
            );
        }
    }
}

impl ParseWithDomainTuple_78e3_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> optional_de5d {
        ParseWithDomainTuple_78e3_Lambda_call_integral_constant_usize_0_Lambda::call_04e6(
            &ParseWithDomainTuple_78e3_Lambda_call_integral_constant_usize_0_Lambda { _empty: 0 },
            AggregateOfImpl_FieldType_1_661c::ParseCorpus(
                get_0_b7ff((*this).domains),
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTuple_2b79_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> optional_581d {
        ParseWithDomainTuple_2b79_Lambda_call_integral_constant_usize_0_Lambda::call_d39b(
            &ParseWithDomainTuple_2b79_Lambda_call_integral_constant_usize_0_Lambda { _empty: 0 },
            AggregateOfImpl_NumType_1_7ad2::ParseCorpus(
                get_0_02e6((*this).domains),
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTuple_ArbitraryImpl_bool_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        this: *const Self,
        I: integral_constant_usize_0,
    ) -> optional_tuple_bool {
        ParseWithDomainTuple_ArbitraryImpl_bool_Lambda_call_integral_constant_usize_0_Lambda::call_optional_bool(
            &ParseWithDomainTuple_ArbitraryImpl_bool_Lambda_call_integral_constant_usize_0_Lambda { _empty: 0 },
            DomainBase_ArbitraryImpl_bool_bool::ParseCorpus(
                get_0_ArbitraryImpl_bool_1094((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool,
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTuple_ArbitraryImpl_f64_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        this: *const Self,
        I: integral_constant_usize_0,
    ) -> optional_tuple_f64 {
        ParseWithDomainTuple_ArbitraryImpl_f64_Lambda_call_integral_constant_usize_0_Lambda::call_optional_f64(
            &ParseWithDomainTuple_ArbitraryImpl_f64_Lambda_call_integral_constant_usize_0_Lambda { _empty: 0 },
            DomainBase_ArbitraryImpl_f64_f64::ParseCorpus(
                get_0_ArbitraryImpl_f64_1094((*this).domains) as *const DomainBase_ArbitraryImpl_f64_f64,
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTuple_beac_Lambda {
    #[inline]
    pub unsafe fn call_f9e5(
        ret: *mut optional_tuple_string_CopyableAny,
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
    ) {
        {
            rt::temp!(t_1, optional_string);
            rt::temp!(t_2, optional_CopyableAny);
            ParseWithDomainTuple_beac_Lambda_call_f9e5_Lambda::call_optional_string_ed7a(
                ret,
                &ParseWithDomainTuple_beac_Lambda_call_f9e5_Lambda { _empty: 0 },
                {
                    ContainerOfImplBase_80f1::ParseCorpus(
                        t_1.p(),
                        get_0_8a2e((*this).domains) as *const ContainerOfImplBase_80f1,
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                {
                    Domain_Value::ParseCorpus(
                        t_2.p(),
                        get_1_898d((*this).domains),
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I_2.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
            );
        }
    }
}

impl ParseWithDomainTuple_ArbitraryImpl_string_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut optional_tuple_string,
        this: *const Self,
        I: integral_constant_usize_0,
    ) {
        {
            rt::temp!(t_1, optional_string);
            ParseWithDomainTuple_ArbitraryImpl_string_Lambda_call_integral_constant_usize_0_Lambda::call_optional_string(ret, &ParseWithDomainTuple_ArbitraryImpl_string_Lambda_call_integral_constant_usize_0_Lambda { _empty: 0 }, {
                ContainerOfImplBase_80f1::ParseCorpus(t_1.p(), get_0_ArbitraryImpl_string_1094((*this).domains) as *const ContainerOfImplBase_80f1, (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(I.to_usize().wrapping_add(*(*this).skip as usize)));
                t_1.live()
            });
        }
    }
}

impl ParseWithDomainTuple_ArbitraryImpl_u8_2e74_Lambda {
    #[inline]
    pub unsafe fn call_4321(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
    ) -> optional_tuple_u8_ElementOfImplCorpusType {
        ParseWithDomainTuple_ArbitraryImpl_u8_2e74_Lambda_call_4321_Lambda::call_optional_u8_ca81(
            &ParseWithDomainTuple_ArbitraryImpl_u8_2e74_Lambda_call_4321_Lambda { _empty: 0 },
            DomainBase_ArbitraryImpl_u8_u8::ParseCorpus(
                get_0_50cd((*this).domains) as *const DomainBase_ArbitraryImpl_u8_u8,
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImpl_EdgeKind::ParseCorpus(
                get_1_c00a((*this).domains),
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I_2.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTuple_ArbitraryImpl_u32_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        this: *const Self,
        I: integral_constant_usize_0,
    ) -> optional_tuple_u32 {
        ParseWithDomainTuple_ArbitraryImpl_u32_Lambda_call_integral_constant_usize_0_Lambda::call_optional_u32(
            &ParseWithDomainTuple_ArbitraryImpl_u32_Lambda_call_integral_constant_usize_0_Lambda { _empty: 0 },
            DomainBase_ArbitraryImpl_u32_u32::ParseCorpus(
                get_0_ArbitraryImpl_u32_1094((*this).domains) as *const DomainBase_ArbitraryImpl_u32_u32,
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTuple_41d1_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut optional_720b,
        this: *const Self,
        I: integral_constant_usize_0,
    ) {
        {
            rt::temp!(t_1, optional_list_tuple_string_CopyableAny);
            ParseWithDomainTuple_41d1_Lambda_call_integral_constant_usize_0_Lambda::call_6451(
                ret,
                &ParseWithDomainTuple_41d1_Lambda_call_integral_constant_usize_0_Lambda { _empty: 0 },
                {
                    ContainerOfImplBase_7ef9::ParseCorpus(
                        t_1.p(),
                        get_0_4475((*this).domains) as *const ContainerOfImplBase_7ef9,
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
            );
        }
    }
}

impl ParseWithDomainTuple_a4b2_Lambda {
    #[inline]
    pub unsafe fn call_052f(
        ret: *mut optional_tuple_list_i32_list_i32,
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
    ) {
        {
            rt::temp!(t_1, optional_list_i32);
            rt::temp!(t_2, optional_list_i32);
            ParseWithDomainTuple_a4b2_Lambda_call_052f_Lambda::call_aa21(
                ret,
                &ParseWithDomainTuple_a4b2_Lambda_call_052f_Lambda { _empty: 0 },
                {
                    ContainerOfImplBase_9389::ParseCorpus(
                        t_1.p(),
                        get_0_5284((*this).domains) as *const ContainerOfImplBase_9389,
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                {
                    ContainerOfImplBase_9389::ParseCorpus(
                        t_2.p(),
                        get_1_c1e8((*this).domains) as *const ContainerOfImplBase_9389,
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I_2.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
            );
        }
    }
}

impl ParseWithDomainTuple_ff14_Lambda {
    #[inline]
    pub unsafe fn call_a905(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
    ) -> optional_tuple_ElementOfImplCorpusType_u8 {
        ParseWithDomainTuple_ff14_Lambda_call_a905_Lambda::call_229d(
            &ParseWithDomainTuple_ff14_Lambda_call_a905_Lambda { _empty: 0 },
            ElementOfImpl_DriverActionKind::ParseCorpus(
                get_0_b095((*this).domains),
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBase_ArbitraryImpl_u8_u8::ParseCorpus(
                get_1_0723((*this).domains) as *const DomainBase_ArbitraryImpl_u8_u8,
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I_2.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTuple_db09_Lambda {
    #[inline]
    pub unsafe fn call_a04d(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) -> optional_ed23 {
        ParseWithDomainTuple_db09_Lambda_call_a04d_Lambda::call_c676(
            &ParseWithDomainTuple_db09_Lambda_call_a04d_Lambda { _empty: 0 },
            ElementOfImpl_ThenSettleKind::ParseCorpus(
                get_0_53f6((*this).domains),
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImpl_OpKind::ParseCorpus(
                get_1_6bed((*this).domains),
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I_2.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBase_ArbitraryImpl_u8_u8::ParseCorpus(
                get_2_7695((*this).domains) as *const DomainBase_ArbitraryImpl_u8_u8,
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I_3.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTuple_89a2_Lambda {
    #[inline]
    pub unsafe fn call_8071(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
        I_4: integral_constant_usize_3,
    ) -> optional_68f1 {
        ParseWithDomainTuple_89a2_Lambda_call_8071_Lambda::call_13d2(
            &ParseWithDomainTuple_89a2_Lambda_call_8071_Lambda { _empty: 0 },
            ElementOfImpl_WrapperKind::ParseCorpus(
                get_0_f8ac((*this).domains),
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImpl_OpKind::ParseCorpus(
                get_1_3fad((*this).domains),
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I_2.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImpl_OpKind::ParseCorpus(
                get_2_c3a2((*this).domains),
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I_3.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBase_ArbitraryImpl_u8_u8::ParseCorpus(
                get_3_c155((*this).domains) as *const DomainBase_ArbitraryImpl_u8_u8,
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I_4.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTuple_ElementOfImpl_ValueType_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        this: *const Self,
        I: integral_constant_usize_0,
    ) -> optional_tuple_ElementOfImplCorpusType {
        ParseWithDomainTuple_ElementOfImpl_ValueType_Lambda_call_integral_constant_usize_0_Lambda::call_optional_ElementOfImplCorpusType(&ParseWithDomainTuple_ElementOfImpl_ValueType_Lambda_call_integral_constant_usize_0_Lambda { _empty: 0 }, ElementOfImpl_ValueType::ParseCorpus(get_0_ElementOfImpl_ValueType_1094((*this).domains), (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(I.to_usize().wrapping_add(*(*this).skip as usize))))
    }
}

impl ParseWithDomainTuple_4a73_Lambda {
    #[inline]
    pub unsafe fn call_b0a3(
        ret: *mut optional_bd5e,
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) {
        {
            rt::temp!(t_1, optional_CopyableAny);
            rt::temp!(t_2, optional_CopyableAny);
            ParseWithDomainTuple_4a73_Lambda_call_b0a3_Lambda::call_67a0(
                ret,
                &ParseWithDomainTuple_4a73_Lambda_call_b0a3_Lambda { _empty: 0 },
                ElementOfImpl_WasmOpcode::ParseCorpus(
                    get_0_b09e((*this).domains),
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
                {
                    Domain_Float32::ParseCorpus(
                        t_1.p(),
                        get_1_61c8((*this).domains),
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I_2.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                {
                    Domain_Float32::ParseCorpus(
                        t_2.p(),
                        get_2_d332((*this).domains),
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I_3.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
            );
        }
    }
}

impl ParseWithDomainTuple_fac8_Lambda {
    #[inline]
    pub unsafe fn call_4ebb(
        ret: *mut optional_1b9b,
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
    ) {
        {
            rt::temp!(t_1, optional_CopyableAny);
            ParseWithDomainTuple_fac8_Lambda_call_4ebb_Lambda::call_9943(
                ret,
                &ParseWithDomainTuple_fac8_Lambda_call_4ebb_Lambda { _empty: 0 },
                ElementOfImpl_WasmOpcode::ParseCorpus(
                    get_0_61f6((*this).domains),
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
                {
                    Domain_Float32::ParseCorpus(
                        t_1.p(),
                        get_1_2199((*this).domains),
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I_2.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
            );
        }
    }
}

impl ParseWithDomainTuple_dc82_Lambda {
    #[inline]
    pub unsafe fn call_fb32(
        ret: *mut optional_226f,
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
        I_4: integral_constant_usize_3,
    ) {
        {
            rt::temp!(t_1, optional_084a);
            ParseWithDomainTuple_dc82_Lambda_call_fb32_Lambda::call_2819(
                ret,
                &ParseWithDomainTuple_dc82_Lambda_call_fb32_Lambda { _empty: 0 },
                ElementOfImpl_WasmOpcode::ParseCorpus(
                    get_0_4cb4((*this).domains),
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
                {
                    AggregateOfImpl_array_Simd128_3_fe02::ParseCorpus(
                        t_1.p(),
                        get_1_20a1((*this).domains),
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I_2.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                DomainBase_InRangeImpl_i32_i32::ParseCorpus(
                    get_2_4561((*this).domains) as *const DomainBase_InRangeImpl_i32_i32,
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I_3.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBase_ArbitraryImpl_bool_bool::ParseCorpus(
                    get_3_ae0a((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool,
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I_4.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
            );
        }
    }
}

impl ParseWithDomainTuple_812e_Lambda {
    #[inline]
    pub unsafe fn call_0b94(
        ret: *mut optional_7039,
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
        I_4: integral_constant_usize_3,
    ) {
        {
            rt::temp!(t_1, optional_CopyableAny);
            rt::temp!(t_2, optional_CopyableAny);
            ParseWithDomainTuple_812e_Lambda_call_0b94_Lambda::call_6825(
                ret,
                &ParseWithDomainTuple_812e_Lambda_call_0b94_Lambda { _empty: 0 },
                ElementOfImpl_WasmOpcode::ParseCorpus(
                    get_0_df2e((*this).domains),
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
                ElementOfImpl_WasmOpcode::ParseCorpus(
                    get_1_e1f2((*this).domains),
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I_2.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
                {
                    Domain_Simd128::ParseCorpus(
                        t_1.p(),
                        get_2_0b3f((*this).domains),
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I_3.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                {
                    FilterImpl_vector_FuzzBinopOp::ParseCorpus(
                        t_2.p(),
                        get_3_c99d((*this).domains),
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I_4.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
            );
        }
    }
}

impl ParseWithDomainTuple_c5f8_Lambda {
    #[inline]
    pub unsafe fn call_b112(
        ret: *mut optional_36eb,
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
    ) {
        {
            rt::temp!(t_1, optional_3f1c);
            ParseWithDomainTuple_c5f8_Lambda_call_b112_Lambda::call_f75b(
                ret,
                &ParseWithDomainTuple_c5f8_Lambda_call_b112_Lambda { _empty: 0 },
                ElementOfImpl_WasmOpcode::ParseCorpus(
                    get_0_0af7((*this).domains),
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
                ElementOfImpl_WasmOpcode::ParseCorpus(
                    get_1_9afa((*this).domains),
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I_2.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
                ElementOfImpl_WasmOpcode::ParseCorpus(
                    get_2_1312((*this).domains),
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I_3.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
                {
                    AggregateOfImpl_array_Simd128_4_f915::ParseCorpus(
                        t_1.p(),
                        get_3_aaa3((*this).domains),
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I_4.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                AggregateOfImpl_array_u8_16_0_89f1::ParseCorpus(
                    get_4_831a((*this).domains),
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I_5.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
                AggregateOfImpl_array_u8_16_0_89f1::ParseCorpus(
                    get_5_82a9((*this).domains),
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I_6.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
                AggregateOfImpl_array_u8_16_0_89f1::ParseCorpus(
                    get_6_9ded((*this).domains),
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I_7.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
                AggregateOfImpl_array_u8_16_0_89f1::ParseCorpus(
                    get_7_7e39((*this).domains),
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I_8.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
                AggregateOfImpl_array_u8_16_0_89f1::ParseCorpus(
                    get_8_9065((*this).domains),
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I_9.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
                AggregateOfImpl_array_u8_16_0_89f1::ParseCorpus(
                    get_9_81a5((*this).domains),
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I_10.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBase_InRangeImpl_i32_i32::ParseCorpus(
                    get_10_d6cb((*this).domains) as *const DomainBase_InRangeImpl_i32_i32,
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I_11.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBase_ArbitraryImpl_bool_bool::ParseCorpus(
                    get_11_334e((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool,
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I_12.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
            );
        }
    }
}

impl ParseWithDomainTuple_f58d_Lambda {
    #[inline]
    pub unsafe fn call_64af(
        ret: *mut optional_73e7,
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
    ) {
        {
            rt::temp!(t_1, optional_tuple_CopyableAny_CopyableAny);
            ParseWithDomainTuple_f58d_Lambda_call_64af_Lambda::call_dc34(
                ret,
                &ParseWithDomainTuple_f58d_Lambda_call_64af_Lambda { _empty: 0 },
                ElementOfImpl_WasmOpcode::ParseCorpus(
                    get_0_9799((*this).domains),
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
                ElementOfImpl_WasmOpcode::ParseCorpus(
                    get_1_b573((*this).domains),
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I_2.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
                ElementOfImpl_WasmOpcode::ParseCorpus(
                    get_2_e3c6((*this).domains),
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I_3.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
                ElementOfImpl_WasmOpcode::ParseCorpus(
                    get_3_3721((*this).domains),
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I_4.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
                {
                    AggregateOfImpl_array_Simd128_2_fa4c::ParseCorpus(
                        t_1.p(),
                        get_4_4b1b((*this).domains),
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I_5.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                OneOfImpl_2538::ParseCorpus(
                    get_5_81ba((*this).domains),
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I_6.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBase_InRangeImpl_u8_u8::ParseCorpus(
                    get_6_fc7d((*this).domains) as *const DomainBase_InRangeImpl_u8_u8,
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I_7.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBase_InRangeImpl_i32_i32::ParseCorpus(
                    get_7_fa9e((*this).domains) as *const DomainBase_InRangeImpl_i32_i32,
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I_8.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBase_ArbitraryImpl_bool_bool::ParseCorpus(
                    get_8_a351((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool,
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I_9.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
            );
        }
    }
}

impl ParseWithDomainTuple_9a57_Lambda {
    #[inline]
    pub unsafe fn call_67cc(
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
    ) -> optional_dc40 {
        ParseWithDomainTuple_9a57_Lambda_call_67cc_Lambda::call_ddfc(
            &ParseWithDomainTuple_9a57_Lambda_call_67cc_Lambda { _empty: 0 },
            ElementOfImpl_WasmOpcode::ParseCorpus(
                get_0_3260((*this).domains),
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImpl_WasmOpcode::ParseCorpus(
                get_1_ab47((*this).domains),
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I_2.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBase_InRangeImpl_u8_u8::ParseCorpus(
                get_2_ae75((*this).domains) as *const DomainBase_InRangeImpl_u8_u8,
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I_3.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBase_InRangeImpl_u8_u8::ParseCorpus(
                get_3_b773((*this).domains) as *const DomainBase_InRangeImpl_u8_u8,
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I_4.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImpl_WasmOpcode::ParseCorpus(
                get_4_3452((*this).domains),
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I_5.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImpl_WasmOpcode::ParseCorpus(
                get_5_cf17((*this).domains),
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I_6.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBase_InRangeImpl_u8_u8::ParseCorpus(
                get_6_da95((*this).domains) as *const DomainBase_InRangeImpl_u8_u8,
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I_7.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBase_InRangeImpl_u8_u8::ParseCorpus(
                get_7_b030((*this).domains) as *const DomainBase_InRangeImpl_u8_u8,
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I_8.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImpl_WasmOpcode::ParseCorpus(
                get_8_2551((*this).domains),
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I_9.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBase_InRangeImpl_u8_u8::ParseCorpus(
                get_9_2ea2((*this).domains) as *const DomainBase_InRangeImpl_u8_u8,
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I_10.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBase_ArbitraryImpl_bool_bool::ParseCorpus(
                get_10_8879((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool,
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I_11.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImpl_WasmOpcode::ParseCorpus(
                get_11_4729((*this).domains),
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I_12.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBase_ArbitraryImpl_bool_bool::ParseCorpus(
                get_12_f33a((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool,
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I_13.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTuple_InRangeImpl_i8_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> optional_tuple_i8 {
        ParseWithDomainTuple_InRangeImpl_i8_Lambda_call_integral_constant_usize_0_Lambda::call_optional_i8(
            &ParseWithDomainTuple_InRangeImpl_i8_Lambda_call_integral_constant_usize_0_Lambda { _empty: 0 },
            DomainBase_InRangeImpl_i8_i8::ParseCorpus(
                get_0_InRangeImpl_i8_1094((*this).domains) as *const DomainBase_InRangeImpl_i8_i8,
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTuple_InRangeImpl_i32_8f61_Lambda {
    #[inline]
    pub unsafe fn call_6114(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) -> optional_tuple_i32_i32_tuple_i32 {
        ParseWithDomainTuple_InRangeImpl_i32_8f61_Lambda_call_6114_Lambda::call_optional_i32_1865(
            &ParseWithDomainTuple_InRangeImpl_i32_8f61_Lambda_call_6114_Lambda { _empty: 0 },
            DomainBase_InRangeImpl_i32_i32::ParseCorpus(
                get_0_e134((*this).domains) as *const DomainBase_InRangeImpl_i32_i32,
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBase_InRangeImpl_i32_i32::ParseCorpus(
                get_1_fd32((*this).domains) as *const DomainBase_InRangeImpl_i32_i32,
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I_2.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
            MapImpl_Lambda_InRangeImpl_i32::ParseCorpus(
                get_2_a49b((*this).domains),
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I_3.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTuple_InRangeImpl_i32_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        this: *const Self,
        I: integral_constant_usize_0,
    ) -> optional_tuple_i32 {
        ParseWithDomainTuple_InRangeImpl_i32_Lambda_call_integral_constant_usize_0_Lambda::call_optional_i32(
            &ParseWithDomainTuple_InRangeImpl_i32_Lambda_call_integral_constant_usize_0_Lambda { _empty: 0 },
            DomainBase_InRangeImpl_i32_i32::ParseCorpus(
                get_0_InRangeImpl_i32_1094((*this).domains) as *const DomainBase_InRangeImpl_i32_i32,
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTuple_MapImpl_fn_Domain_Value_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut optional_tuple_tuple_CopyableAny,
        this: *const Self,
        I: integral_constant_usize_0,
    ) {
        {
            rt::temp!(t_1, optional_tuple_CopyableAny);
            ParseWithDomainTuple_MapImpl_fn_Domain_Value_Lambda_call_integral_constant_usize_0_Lambda::call_optional_tuple_CopyableAny(ret, &ParseWithDomainTuple_MapImpl_fn_Domain_Value_Lambda_call_integral_constant_usize_0_Lambda { _empty: 0 }, {
                MapImpl_fn_Domain_Value::ParseCorpus(t_1.p(), get_0_MapImpl_fn_Domain_Value_1094((*this).domains), (*optional_Span_const_IRObject::op_deref((*this).subs)).op_index(I.to_usize().wrapping_add(*(*this).skip as usize)));
                t_1.live()
            });
        }
    }
}

impl ParseWithDomainTuple_d299_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        this: *const Self,
        I: integral_constant_usize_0,
    ) -> optional_tuple_variant_Flag_Flag {
        ParseWithDomainTuple_d299_Lambda_call_integral_constant_usize_0_Lambda::call_optional_variant_Flag_Flag(
            &ParseWithDomainTuple_d299_Lambda_call_integral_constant_usize_0_Lambda { _empty: 0 },
            OneOfImpl_9ab7::ParseCorpus(
                get_0_daad((*this).domains),
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTuple_55a2_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> optional_f4fa {
        ParseWithDomainTuple_55a2_Lambda_call_integral_constant_usize_0_Lambda::call_93a6(
            &ParseWithDomainTuple_55a2_Lambda_call_integral_constant_usize_0_Lambda { _empty: 0 },
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8::ParseCorpus(
                get_0_c635((*this).domains),
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTuple_309b_Lambda {
    #[inline]
    pub unsafe fn call_7b8e(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
    ) -> optional_726f {
        ParseWithDomainTuple_309b_Lambda_call_7b8e_Lambda::call_16c7(
            &ParseWithDomainTuple_309b_Lambda_call_7b8e_Lambda { _empty: 0 },
            OneOfImpl_a0e3::ParseCorpus(
                get_0_b11b((*this).domains),
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBase_ArbitraryImpl_bool_bool::ParseCorpus(
                get_1_ee9c((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool,
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I_2.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTuple_fdf6_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut optional_tuple_list_CopyableAny,
        this: *const Self,
        I: integral_constant_usize_0,
    ) {
        {
            rt::temp!(t_1, optional_list_CopyableAny);
            ParseWithDomainTuple_fdf6_Lambda_call_integral_constant_usize_0_Lambda::call_optional_list_CopyableAny(
                ret,
                &ParseWithDomainTuple_fdf6_Lambda_call_integral_constant_usize_0_Lambda { _empty: 0 },
                {
                    ContainerOfImplBase_69ee::ParseCorpus(
                        t_1.p(),
                        get_0_a250((*this).domains) as *const ContainerOfImplBase_69ee,
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
            );
        }
    }
}

impl ParseWithDomainTuple_40b7_Lambda {
    #[inline]
    pub unsafe fn call_bbfd(
        ret: *mut optional_e6e0,
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
        I_4: integral_constant_usize_3,
        I_5: integral_constant_usize_4,
    ) {
        {
            rt::temp!(t_1, optional_6b4b);
            rt::temp!(t_2, optional_1c55);
            ParseWithDomainTuple_40b7_Lambda_call_bbfd_Lambda::call_237e(
                ret,
                &ParseWithDomainTuple_40b7_Lambda_call_bbfd_Lambda { _empty: 0 },
                {
                    ContainerOfImplBase_89a0::ParseCorpus(
                        t_1.p(),
                        get_0_25bd((*this).domains) as *const ContainerOfImplBase_89a0,
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                ElementOfImpl_DefaultExportKind::ParseCorpus(
                    get_1_19e0((*this).domains),
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I_2.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBase_InRangeImpl_u8_u8::ParseCorpus(
                    get_2_39d7((*this).domains) as *const DomainBase_InRangeImpl_u8_u8,
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I_3.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
                AggregateOfImpl_ThenExportSpec_1_e32b::ParseCorpus(
                    get_3_a970((*this).domains),
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I_4.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
                {
                    ContainerOfImplBase_72c1::ParseCorpus(
                        t_2.p(),
                        get_4_285a((*this).domains) as *const ContainerOfImplBase_72c1,
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I_5.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
            );
        }
    }
}

impl ParseWithDomainTuple_9d5f_Lambda {
    #[inline]
    pub unsafe fn call_203c(
        ret: *mut optional_1eb2,
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) {
        {
            rt::temp!(t_1, optional_233b);
            rt::temp!(t_2, optional_list_ElementOfImplCorpusType);
            rt::temp!(t_3, optional_9680);
            ParseWithDomainTuple_9d5f_Lambda_call_203c_Lambda::call_464d(
                ret,
                &ParseWithDomainTuple_9d5f_Lambda_call_203c_Lambda { _empty: 0 },
                {
                    ContainerOfImplBase_db18::ParseCorpus(
                        t_1.p(),
                        get_0_ee87((*this).domains) as *const ContainerOfImplBase_db18,
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                {
                    ContainerOfImplBase_eb73::ParseCorpus(
                        t_2.p(),
                        get_1_b668((*this).domains) as *const ContainerOfImplBase_eb73,
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I_2.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
                {
                    ContainerOfImplBase_2a4c::ParseCorpus(
                        t_3.p(),
                        get_2_a6d9((*this).domains) as *const ContainerOfImplBase_2a4c,
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I_3.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_3.live()
                },
            );
        }
    }
}

impl ParseWithDomainTuple_c862_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut optional_2a9b,
        this: *const Self,
        I: integral_constant_usize_0,
    ) {
        {
            rt::temp!(t_1, optional_18f4);
            ParseWithDomainTuple_c862_Lambda_call_integral_constant_usize_0_Lambda::call_01cc(
                ret,
                &ParseWithDomainTuple_c862_Lambda_call_integral_constant_usize_0_Lambda { _empty: 0 },
                {
                    ContainerOfImplBase_806d::ParseCorpus(
                        t_1.p(),
                        get_0_e185((*this).domains) as *const ContainerOfImplBase_806d,
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
            );
        }
    }
}

impl ParseWithDomainTuple_9b85_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut optional_tuple_list_CopyableAny,
        this: *const Self,
        I: integral_constant_usize_0,
    ) {
        {
            rt::temp!(t_1, optional_list_CopyableAny);
            ParseWithDomainTuple_9b85_Lambda_call_integral_constant_usize_0_Lambda::call_optional_list_CopyableAny(
                ret,
                &ParseWithDomainTuple_9b85_Lambda_call_integral_constant_usize_0_Lambda { _empty: 0 },
                {
                    ContainerOfImplBase_4c63::ParseCorpus(
                        t_1.p(),
                        get_0_53bc((*this).domains) as *const ContainerOfImplBase_4c63,
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
            );
        }
    }
}

impl ParseWithDomainTuple_1c77_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut optional_c6bf,
        this: *const Self,
        I: integral_constant_usize_0,
    ) {
        {
            rt::temp!(t_1, optional_b3f1);
            ParseWithDomainTuple_1c77_Lambda_call_integral_constant_usize_0_Lambda::call_ac50(
                ret,
                &ParseWithDomainTuple_1c77_Lambda_call_integral_constant_usize_0_Lambda { _empty: 0 },
                {
                    ContainerOfImplBase_7eda::ParseCorpus(
                        t_1.p(),
                        get_0_ad42((*this).domains) as *const ContainerOfImplBase_7eda,
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
            );
        }
    }
}

impl ParseWithDomainTuple_080f_Lambda {
    #[inline]
    pub unsafe fn call_72eb(
        ret: *mut optional_13db,
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
    ) {
        {
            rt::temp!(t_1, optional_91ca);
            ParseWithDomainTuple_080f_Lambda_call_72eb_Lambda::call_62f9(
                ret,
                &ParseWithDomainTuple_080f_Lambda_call_72eb_Lambda { _empty: 0 },
                {
                    ContainerOfImplBase_3ae1::ParseCorpus(
                        t_1.p(),
                        get_0_f986((*this).domains) as *const ContainerOfImplBase_3ae1,
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                ElementOfImpl_bool::ParseCorpus(
                    get_1_899d((*this).domains),
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I_2.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
            );
        }
    }
}

impl ParseWithDomainTuple_4219_Lambda {
    #[inline]
    pub unsafe fn call_ebd6(
        ret: *mut optional_837a,
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
    ) {
        {
            rt::temp!(t_1, optional_7ca1);
            rt::temp!(t_2, optional_7ca1);
            ParseWithDomainTuple_4219_Lambda_call_ebd6_Lambda::call_0d06(
                ret,
                &ParseWithDomainTuple_4219_Lambda_call_ebd6_Lambda { _empty: 0 },
                {
                    ContainerOfImplBase_3040::ParseCorpus(
                        t_1.p(),
                        get_0_6e4e((*this).domains) as *const ContainerOfImplBase_3040,
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                {
                    ContainerOfImplBase_3040::ParseCorpus(
                        t_2.p(),
                        get_1_449c((*this).domains) as *const ContainerOfImplBase_3040,
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I_2.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
            );
        }
    }
}

impl ParseWithDomainTuple_78c5_Lambda {
    #[inline]
    pub unsafe fn call_3452(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) -> optional_5011 {
        ParseWithDomainTuple_78c5_Lambda_call_3452_Lambda::call_725a(
            &ParseWithDomainTuple_78c5_Lambda_call_3452_Lambda { _empty: 0 },
            VariantOfImpl_53a7::ParseCorpus(
                get_0_1319((*this).domains),
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImpl_SharedFlag::ParseCorpus(
                get_1_6275((*this).domains),
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I_2.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImpl_Nullability::ParseCorpus(
                get_2_8a2d((*this).domains),
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I_3.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTuple_73e0_Lambda {
    #[inline]
    pub unsafe fn call_6c84(
        ret: *mut optional_2562,
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) {
        {
            rt::large_temp!(t_1, optional_364b);
            ParseWithDomainTuple_73e0_Lambda_call_6c84_Lambda::call_d335(
                ret,
                &ParseWithDomainTuple_73e0_Lambda_call_6c84_Lambda { _empty: 0 },
                {
                    VariantOfImpl_fd79::ParseCorpus(
                        t_1.p(),
                        get_0_7aeb((*this).domains),
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                DomainBase_ArbitraryImpl_bool_bool::ParseCorpus(
                    get_1_5fd1((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool,
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I_2.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
                OneOfImpl_bebd::ParseCorpus(
                    get_2_fa6f((*this).domains),
                    (*optional_Span_const_IRObject::op_deref((*this).subs))
                        .op_index(I_3.to_usize().wrapping_add(*(*this).skip as usize)),
                ),
            );
        }
    }
}

impl ParseWithDomainTuple_ed81_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> optional_a48c {
        ParseWithDomainTuple_ed81_Lambda_call_integral_constant_usize_0_Lambda::call_ad59(
            &ParseWithDomainTuple_ed81_Lambda_call_integral_constant_usize_0_Lambda { _empty: 0 },
            VariantOfImpl_8c94::ParseCorpus(
                get_0_c0c3((*this).domains),
                (*optional_Span_const_IRObject::op_deref((*this).subs))
                    .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTuple_36ae_Lambda {
    #[inline]
    pub unsafe fn call_c74f(
        ret: *mut optional_d8ef,
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) {
        {
            rt::temp!(t_1, optional_ASTNode);
            rt::temp!(t_2, optional_CopyableAny);
            rt::temp!(t_3, optional_CopyableAny);
            ParseWithDomainTuple_36ae_Lambda_call_c74f_Lambda::call_optional_ASTNode_b3f3(
                ret,
                &ParseWithDomainTuple_36ae_Lambda_call_c74f_Lambda { _empty: 0 },
                {
                    InGrammarImpl_PatternNode::ParseCorpus(
                        t_1.p(),
                        get_0_7066((*this).domains),
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                {
                    Domain_Flags::ParseCorpus(
                        t_2.p(),
                        get_1_bdd0((*this).domains),
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I_2.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
                {
                    Domain_vector_u8::ParseCorpus(
                        t_3.p(),
                        get_2_0859((*this).domains),
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I_3.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_3.live()
                },
            );
        }
    }
}

impl ParseWithDomainTuple_6d3d_Lambda {
    #[inline]
    pub unsafe fn call_012f(
        ret: *mut optional_d8ef,
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) {
        {
            rt::temp!(t_1, optional_ASTNode);
            rt::temp!(t_2, optional_CopyableAny);
            rt::temp!(t_3, optional_CopyableAny);
            ParseWithDomainTuple_6d3d_Lambda_call_012f_Lambda::call_optional_ASTNode_8ae0(
                ret,
                &ParseWithDomainTuple_6d3d_Lambda_call_012f_Lambda { _empty: 0 },
                {
                    InGrammarImpl_PatternNode::ParseCorpus(
                        t_1.p(),
                        get_0_bea3((*this).domains),
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                {
                    Domain_Flags::ParseCorpus(
                        t_2.p(),
                        get_1_61b6((*this).domains),
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I_2.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
                {
                    Domain_vector_u16::ParseCorpus(
                        t_3.p(),
                        get_2_9ead((*this).domains),
                        (*optional_Span_const_IRObject::op_deref((*this).subs))
                            .op_index(I_3.to_usize().wrapping_add(*(*this).skip as usize)),
                    );
                    t_3.live()
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_78c5_Lambda_call_3452_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_fac8_Lambda_call_4ebb_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_9a57_Lambda_call_67cc_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_812e_Lambda_call_0b94_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_73e0_Lambda_call_6c84_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_ArbitraryImpl_u8_2e74_Lambda_call_4321_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_4219_Lambda_call_ebd6_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_ArbitraryImpl_string_Lambda_call_integral_constant_usize_0_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_Domain_Simd128_Domain_Simd128_Lambda_call_09c4_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_4208_Lambda_call_integral_constant_usize_0_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_Domain_Value_Lambda_call_integral_constant_usize_0_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_InRangeImpl_i32_Lambda_call_integral_constant_usize_0_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_Domain_Simd128_27d4_Lambda_call_c2df_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_InRangeImpl_i32_8f61_Lambda_call_6114_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_309b_Lambda_call_7b8e_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_ArbitraryImpl_u32_Lambda_call_integral_constant_usize_0_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_e5d7_Lambda_call_integral_constant_usize_0_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_40b7_Lambda_call_bbfd_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_2b79_Lambda_call_integral_constant_usize_0_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_4a73_Lambda_call_b0a3_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_beac_Lambda_call_f9e5_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_fdf6_Lambda_call_integral_constant_usize_0_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_8c7d_Lambda_call_e103_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_89a2_Lambda_call_8071_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_41d1_Lambda_call_integral_constant_usize_0_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_db09_Lambda_call_a04d_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_9b85_Lambda_call_integral_constant_usize_0_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_1c77_Lambda_call_integral_constant_usize_0_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_c862_Lambda_call_integral_constant_usize_0_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_a4b2_Lambda_call_052f_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_f58d_Lambda_call_64af_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_ArbitraryImpl_bool_Lambda_call_integral_constant_usize_0_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_78e3_Lambda_call_integral_constant_usize_0_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_9d5f_Lambda_call_203c_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_ArbitraryImpl_f64_Lambda_call_integral_constant_usize_0_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_d299_Lambda_call_integral_constant_usize_0_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_c5f8_Lambda_call_b112_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_55a2_Lambda_call_integral_constant_usize_0_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_080f_Lambda_call_72eb_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_36ae_Lambda_call_c74f_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_6d3d_Lambda_call_012f_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_MapImpl_fn_Domain_Value_Lambda_call_integral_constant_usize_0_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_ff14_Lambda_call_a905_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_ElementOfImpl_ValueType_Lambda_call_integral_constant_usize_0_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_InRangeImpl_i8_Lambda_call_integral_constant_usize_0_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_ed81_Lambda_call_integral_constant_usize_0_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_Domain_Simd128_4fab_Lambda_call_8a6b_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_dc82_Lambda_call_fb32_Lambda {
    pub _empty: u8,
}

impl ParseWithDomainTuple_Domain_Value_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call_optional_CopyableAny(
        ret: *mut optional_tuple_CopyableAny,
        this: *const Self,
        opts: *mut optional_CopyableAny,
    ) {
        *ret = {
            if !optional_CopyableAny::to_bool(opts) {
                optional_tuple_CopyableAny::new_nullopt_t(nullopt)
            } else {
                optional_tuple_CopyableAny::new_tuple_CopyableAny_0(
                    &mut rt::scoped(tuple_CopyableAny::new_CopyableAny_0(optional_CopyableAny::__Cr_op_deref_0538f(
                        opts,
                    )))
                    .0,
                )
            }
        };
    }
}

impl ParseWithDomainTuple_Domain_Simd128_27d4_Lambda_call_c2df_Lambda {
    #[inline]
    pub unsafe fn call_fc25(
        ret: *mut optional_3f1c,
        this: *const Self,
        opts: *mut optional_CopyableAny,
        opts_2: *mut optional_CopyableAny,
        opts_3: *mut optional_CopyableAny,
        opts_4: *mut optional_CopyableAny,
    ) {
        *ret = {
            if !optional_CopyableAny::to_bool(opts)
                || (!optional_CopyableAny::to_bool(opts_2)
                    || (!optional_CopyableAny::to_bool(opts_3) || !optional_CopyableAny::to_bool(opts_4)))
            {
                optional_3f1c::new_nullopt_t(nullopt)
            } else {
                optional_3f1c::new_6a27(
                    &mut rt::scoped(tuple_CopyableAny_7dda::new_CopyableAny_51a5(
                        optional_CopyableAny::__Cr_op_deref_0538f(opts),
                        optional_CopyableAny::__Cr_op_deref_0538f(opts_2),
                        optional_CopyableAny::__Cr_op_deref_0538f(opts_3),
                        optional_CopyableAny::__Cr_op_deref_0538f(opts_4),
                    ))
                    .0,
                )
            }
        };
    }
}

impl ParseWithDomainTuple_Domain_Simd128_4fab_Lambda_call_8a6b_Lambda {
    #[inline]
    pub unsafe fn call_ea77(
        ret: *mut optional_084a,
        this: *const Self,
        opts: *mut optional_CopyableAny,
        opts_2: *mut optional_CopyableAny,
        opts_3: *mut optional_CopyableAny,
    ) {
        *ret = {
            if !optional_CopyableAny::to_bool(opts)
                || (!optional_CopyableAny::to_bool(opts_2) || !optional_CopyableAny::to_bool(opts_3))
            {
                optional_084a::new_nullopt_t(nullopt)
            } else {
                optional_084a::new_01e6(
                    &mut rt::scoped(tuple_CopyableAny_aefe::new_CopyableAny_f775(
                        optional_CopyableAny::__Cr_op_deref_0538f(opts),
                        optional_CopyableAny::__Cr_op_deref_0538f(opts_2),
                        optional_CopyableAny::__Cr_op_deref_0538f(opts_3),
                    ))
                    .0,
                )
            }
        };
    }
}

impl ParseWithDomainTuple_Domain_Simd128_Domain_Simd128_Lambda_call_09c4_Lambda {
    #[inline]
    pub unsafe fn call_e024(
        ret: *mut optional_tuple_CopyableAny_CopyableAny,
        this: *const Self,
        opts: *mut optional_CopyableAny,
        opts_2: *mut optional_CopyableAny,
    ) {
        *ret = {
            if !optional_CopyableAny::to_bool(opts) || !optional_CopyableAny::to_bool(opts_2) {
                optional_tuple_CopyableAny_CopyableAny::new_nullopt_t(nullopt)
            } else {
                optional_tuple_CopyableAny_CopyableAny::new_tuple_CopyableAny_CopyableAny_0(
                    &mut rt::scoped(tuple_CopyableAny_CopyableAny::new_CopyableAny_CopyableAny_0(
                        optional_CopyableAny::__Cr_op_deref_0538f(opts),
                        optional_CopyableAny::__Cr_op_deref_0538f(opts_2),
                    ))
                    .0,
                )
            }
        };
    }
}

impl ParseWithDomainTuple_4208_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call_optional_array_i32_4(
        this: *const Self,
        mut opts: optional_array_i32_4,
    ) -> optional_tuple_array_i32_4 {
        if !optional_array_i32_4::to_bool(&raw const opts) {
            optional_tuple_array_i32_4::new(nullopt)
        } else {
            optional_tuple_array_i32_4::new_tuple_array_i32_4_0(tuple_array_i32_4::new_array_i32_4_0(
                *optional_array_i32_4::__Cr_op_deref_ff508(&raw mut opts),
            ))
        }
    }
}

impl ParseWithDomainTuple_8c7d_Lambda_call_e103_Lambda {
    #[inline]
    pub unsafe fn call_0f60(
        ret: *mut optional_6695,
        this: *const Self,
        opts: *mut optional_3f1c,
        opts_2: *mut optional_CopyableAny,
        mut opts_3: optional_i32,
        mut opts_4: optional_bool,
    ) {
        *ret = {
            if !optional_3f1c::to_bool(opts)
                || (!optional_CopyableAny::to_bool(opts_2) || (!opts_3.__Cr_to_bool_const_7d003() || !opts_4.to_bool()))
            {
                optional_6695::new(nullopt)
            } else {
                optional_6695::new_8e2b(
                    &mut rt::scoped(tuple_8356::new_59e5(
                        optional_3f1c::__Cr_op_deref_4958d(opts),
                        optional_CopyableAny::__Cr_op_deref_0538f(opts_2),
                        optional_i32::__Cr_op_deref_dcf9f(&raw mut opts_3),
                        optional_bool::__Cr_op_deref_5be19(&raw mut opts_4),
                    ))
                    .0,
                )
            }
        };
    }
}

impl ParseWithDomainTuple_e5d7_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call_12cd(ret: *mut optional_59f0, this: *const Self, opts: *mut optional_1eb2) {
        {
            rt::temp!(t_1, tuple_59d1);
            if !optional_1eb2::to_bool(opts) {
                *ret = optional_59f0::new(nullopt);
            } else {
                tuple_59d1::ctor_6946(t_1.p(), optional_1eb2::__Cr_op_deref_9a84b(opts));
                optional_59f0::ctor_577a(ret, t_1.live());
            }
        }
    }
}

impl ParseWithDomainTuple_78e3_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call_04e6(this: *const Self, mut opts: optional_726f) -> optional_de5d {
        if !optional_726f::to_bool(&raw const opts) {
            optional_de5d::new(nullopt)
        } else {
            optional_de5d::new_631f(&mut tuple_07ea::new_781c(optional_726f::__Cr_op_deref_7f5b2(&raw mut opts)))
        }
    }
}

impl ParseWithDomainTuple_2b79_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call_d39b(this: *const Self, mut opts: optional_tuple_ElementOfImplCorpusType) -> optional_581d {
        if !opts.to_bool() {
            optional_581d::new(nullopt)
        } else {
            optional_581d::new_db61(tuple_tuple_ElementOfImplCorpusType::new_tuple_ElementOfImplCorpusType_0(
                *optional_tuple_ElementOfImplCorpusType::__Cr_op_deref_4d003(&raw mut opts),
            ))
        }
    }
}

impl ParseWithDomainTuple_ArbitraryImpl_bool_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call_optional_bool(this: *const Self, mut opts: optional_bool) -> optional_tuple_bool {
        if !opts.to_bool() {
            optional_tuple_bool::new(nullopt)
        } else {
            optional_tuple_bool::new_tuple_bool_0(tuple_bool::new_bool_0(*optional_bool::__Cr_op_deref_5be19(
                &raw mut opts,
            )))
        }
    }
}

impl ParseWithDomainTuple_ArbitraryImpl_f64_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call_optional_f64(this: *const Self, mut opts: optional_f64) -> optional_tuple_f64 {
        if !opts.to_bool() {
            optional_tuple_f64::new(nullopt)
        } else {
            optional_tuple_f64::new_tuple_f64_0(tuple_f64::new_f64_0(*optional_f64::__Cr_op_deref_7bece(&raw mut opts)))
        }
    }
}

impl ParseWithDomainTuple_beac_Lambda_call_f9e5_Lambda {
    #[inline]
    pub unsafe fn call_optional_string_ed7a(
        ret: *mut optional_tuple_string_CopyableAny,
        this: *const Self,
        opts: *mut optional_string,
        opts_2: *mut optional_CopyableAny,
    ) {
        {
            rt::temp!(t_1, tuple_string_CopyableAny);
            if !optional_string::__Cr_to_bool_const_a2d0d(opts) || !optional_CopyableAny::to_bool(opts_2) {
                *ret = optional_tuple_string_CopyableAny::new(nullopt);
            } else {
                tuple_string_CopyableAny::ctor_string_CopyableAny_0(
                    t_1.p(),
                    optional_string::__Cr_op_deref_8257c(opts),
                    optional_CopyableAny::__Cr_op_deref_0538f(opts_2),
                );
                optional_tuple_string_CopyableAny::ctor_tuple_string_CopyableAny_0(ret, t_1.live());
            }
        }
    }
}

impl ParseWithDomainTuple_ArbitraryImpl_string_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call_optional_string(ret: *mut optional_tuple_string, this: *const Self, opts: *mut optional_string) {
        {
            rt::temp!(t_1, tuple_string);
            if !optional_string::__Cr_to_bool_const_a2d0d(opts) {
                *ret = optional_tuple_string::new(nullopt);
            } else {
                tuple_string::ctor_string_0(t_1.p(), optional_string::__Cr_op_deref_8257c(opts));
                optional_tuple_string::ctor_tuple_string_0(ret, t_1.live());
            }
        }
    }
}

impl ParseWithDomainTuple_ArbitraryImpl_u8_2e74_Lambda_call_4321_Lambda {
    #[inline]
    pub unsafe fn call_optional_u8_ca81(
        this: *const Self,
        mut opts: optional_u8,
        mut opts_2: optional_ElementOfImplCorpusType,
    ) -> optional_tuple_u8_ElementOfImplCorpusType {
        if !opts.to_bool() || !opts_2.to_bool() {
            optional_tuple_u8_ElementOfImplCorpusType::new(nullopt)
        } else {
            optional_tuple_u8_ElementOfImplCorpusType::new_3bc7(
                tuple_u8_ElementOfImplCorpusType::new_u8_ElementOfImplCorpusType_0(
                    *optional_u8::__Cr_op_deref_b3c8a(&raw mut opts),
                    *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut opts_2),
                ),
            )
        }
    }
}

impl ParseWithDomainTuple_ArbitraryImpl_u32_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call_optional_u32(this: *const Self, mut opts: optional_u32) -> optional_tuple_u32 {
        if !opts.to_bool() {
            optional_tuple_u32::new(nullopt)
        } else {
            optional_tuple_u32::new_tuple_u32_0(tuple_u32::new_u32_0(*optional_u32::__Cr_op_deref_d5339(&raw mut opts)))
        }
    }
}

impl ParseWithDomainTuple_41d1_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call_6451(
        ret: *mut optional_720b,
        this: *const Self,
        opts: *mut optional_list_tuple_string_CopyableAny,
    ) {
        {
            rt::temp!(t_1, tuple_list_tuple_string_CopyableAny);
            if !optional_list_tuple_string_CopyableAny::to_bool(opts) {
                *ret = optional_720b::new(nullopt);
            } else {
                tuple_list_tuple_string_CopyableAny::ctor_list_tuple_string_CopyableAny_0(
                    t_1.p(),
                    optional_list_tuple_string_CopyableAny::__Cr_op_deref_fb1fa(opts),
                );
                optional_720b::ctor_1bdb(ret, t_1.live());
            }
        }
    }
}

impl ParseWithDomainTuple_a4b2_Lambda_call_052f_Lambda {
    #[inline]
    pub unsafe fn call_aa21(
        ret: *mut optional_tuple_list_i32_list_i32,
        this: *const Self,
        opts: *mut optional_list_i32,
        opts_2: *mut optional_list_i32,
    ) {
        {
            rt::temp!(t_1, tuple_list_i32_list_i32);
            if !optional_list_i32::to_bool(opts) || !optional_list_i32::to_bool(opts_2) {
                *ret = optional_tuple_list_i32_list_i32::new(nullopt);
            } else {
                tuple_list_i32_list_i32::ctor_list_i32_list_i32_0(
                    t_1.p(),
                    optional_list_i32::__Cr_op_deref_c24a4(opts),
                    optional_list_i32::__Cr_op_deref_c24a4(opts_2),
                );
                optional_tuple_list_i32_list_i32::ctor_tuple_list_i32_list_i32_0(ret, t_1.live());
            }
        }
    }
}

impl ParseWithDomainTuple_ff14_Lambda_call_a905_Lambda {
    #[inline]
    pub unsafe fn call_229d(
        this: *const Self,
        mut opts: optional_ElementOfImplCorpusType,
        mut opts_2: optional_u8,
    ) -> optional_tuple_ElementOfImplCorpusType_u8 {
        if !opts.to_bool() || !opts_2.to_bool() {
            optional_tuple_ElementOfImplCorpusType_u8::new(nullopt)
        } else {
            optional_tuple_ElementOfImplCorpusType_u8::new_3c7e(
                tuple_ElementOfImplCorpusType_u8::new_ElementOfImplCorpusType_u8_0(
                    *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut opts),
                    *optional_u8::__Cr_op_deref_b3c8a(&raw mut opts_2),
                ),
            )
        }
    }
}

impl ParseWithDomainTuple_db09_Lambda_call_a04d_Lambda {
    #[inline]
    pub unsafe fn call_c676(
        this: *const Self,
        mut opts: optional_ElementOfImplCorpusType,
        mut opts_2: optional_ElementOfImplCorpusType,
        mut opts_3: optional_u8,
    ) -> optional_ed23 {
        if !opts.to_bool() || (!opts_2.to_bool() || !opts_3.to_bool()) {
            optional_ed23::new_nullopt_t(nullopt)
        } else {
            optional_ed23::new_49ec(&mut tuple_225c::new_a631(
                *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut opts),
                *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut opts_2),
                *optional_u8::__Cr_op_deref_b3c8a(&raw mut opts_3),
            ))
        }
    }
}

impl ParseWithDomainTuple_89a2_Lambda_call_8071_Lambda {
    #[inline]
    pub unsafe fn call_13d2(
        this: *const Self,
        mut opts: optional_ElementOfImplCorpusType,
        mut opts_2: optional_ElementOfImplCorpusType,
        mut opts_3: optional_ElementOfImplCorpusType,
        mut opts_4: optional_u8,
    ) -> optional_68f1 {
        if !opts.to_bool() || (!opts_2.to_bool() || (!opts_3.to_bool() || !opts_4.to_bool())) {
            optional_68f1::new(nullopt)
        } else {
            optional_68f1::new_2df1(&mut tuple_59c5::new_fd99(
                *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut opts),
                *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut opts_2),
                *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut opts_3),
                *optional_u8::__Cr_op_deref_b3c8a(&raw mut opts_4),
            ))
        }
    }
}

impl ParseWithDomainTuple_ElementOfImpl_ValueType_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call_optional_ElementOfImplCorpusType(
        this: *const Self,
        mut opts: optional_ElementOfImplCorpusType,
    ) -> optional_tuple_ElementOfImplCorpusType {
        if !opts.to_bool() {
            optional_tuple_ElementOfImplCorpusType::new(nullopt)
        } else {
            optional_tuple_ElementOfImplCorpusType::new_tuple_ElementOfImplCorpusType_0(
                tuple_ElementOfImplCorpusType::new_ElementOfImplCorpusType_0(
                    *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut opts),
                ),
            )
        }
    }
}

impl ParseWithDomainTuple_4a73_Lambda_call_b0a3_Lambda {
    #[inline]
    pub unsafe fn call_67a0(
        ret: *mut optional_bd5e,
        this: *const Self,
        mut opts: optional_ElementOfImplCorpusType,
        opts_2: *mut optional_CopyableAny,
        opts_3: *mut optional_CopyableAny,
    ) {
        *ret = {
            if !opts.to_bool() || (!optional_CopyableAny::to_bool(opts_2) || !optional_CopyableAny::to_bool(opts_3)) {
                optional_bd5e::new(nullopt)
            } else {
                optional_bd5e::new_4ed3(
                    &mut rt::scoped(tuple_b38f::new_47a4(
                        *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut opts),
                        optional_CopyableAny::__Cr_op_deref_0538f(opts_2),
                        optional_CopyableAny::__Cr_op_deref_0538f(opts_3),
                    ))
                    .0,
                )
            }
        };
    }
}

impl ParseWithDomainTuple_fac8_Lambda_call_4ebb_Lambda {
    #[inline]
    pub unsafe fn call_9943(
        ret: *mut optional_1b9b,
        this: *const Self,
        mut opts: optional_ElementOfImplCorpusType,
        opts_2: *mut optional_CopyableAny,
    ) {
        *ret = {
            if !opts.to_bool() || !optional_CopyableAny::to_bool(opts_2) {
                optional_1b9b::new(nullopt)
            } else {
                optional_1b9b::new_f50e(
                    &mut rt::scoped(tuple_1705::new_b71f(
                        *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut opts),
                        optional_CopyableAny::__Cr_op_deref_0538f(opts_2),
                    ))
                    .0,
                )
            }
        };
    }
}

impl ParseWithDomainTuple_dc82_Lambda_call_fb32_Lambda {
    #[inline]
    pub unsafe fn call_2819(
        ret: *mut optional_226f,
        this: *const Self,
        mut opts: optional_ElementOfImplCorpusType,
        opts_2: *mut optional_084a,
        mut opts_3: optional_i32,
        mut opts_4: optional_bool,
    ) {
        *ret = {
            if !opts.to_bool()
                || (!optional_084a::to_bool(opts_2) || (!opts_3.__Cr_to_bool_const_7d003() || !opts_4.to_bool()))
            {
                optional_226f::new(nullopt)
            } else {
                optional_226f::new_2783(
                    &mut rt::scoped(tuple_292b::new_0ed9(
                        *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut opts),
                        optional_084a::__Cr_op_deref_0f126(opts_2),
                        optional_i32::__Cr_op_deref_dcf9f(&raw mut opts_3),
                        optional_bool::__Cr_op_deref_5be19(&raw mut opts_4),
                    ))
                    .0,
                )
            }
        };
    }
}

impl ParseWithDomainTuple_812e_Lambda_call_0b94_Lambda {
    #[inline]
    pub unsafe fn call_6825(
        ret: *mut optional_7039,
        this: *const Self,
        mut opts: optional_ElementOfImplCorpusType,
        mut opts_2: optional_ElementOfImplCorpusType,
        opts_3: *mut optional_CopyableAny,
        opts_4: *mut optional_CopyableAny,
    ) {
        *ret = {
            if !opts.to_bool()
                || (!opts_2.to_bool()
                    || (!optional_CopyableAny::to_bool(opts_3) || !optional_CopyableAny::to_bool(opts_4)))
            {
                optional_7039::new(nullopt)
            } else {
                optional_7039::new_491a(
                    &mut rt::scoped(tuple_c20e::new_9103(
                        *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut opts),
                        *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut opts_2),
                        optional_CopyableAny::__Cr_op_deref_0538f(opts_3),
                        optional_CopyableAny::__Cr_op_deref_0538f(opts_4),
                    ))
                    .0,
                )
            }
        };
    }
}

impl ParseWithDomainTuple_c5f8_Lambda_call_b112_Lambda {
    #[inline]
    pub unsafe fn call_f75b(
        ret: *mut optional_36eb,
        this: *const Self,
        mut opts: optional_ElementOfImplCorpusType,
        mut opts_2: optional_ElementOfImplCorpusType,
        mut opts_3: optional_ElementOfImplCorpusType,
        opts_4: *mut optional_3f1c,
        mut opts_5: optional_array_u8_16,
        mut opts_6: optional_array_u8_16,
        mut opts_7: optional_array_u8_16,
        mut opts_8: optional_array_u8_16,
        mut opts_9: optional_array_u8_16,
        mut opts_10: optional_array_u8_16,
        mut opts_11: optional_i32,
        mut opts_12: optional_bool,
    ) {
        {
            rt::large_temp!(t_1, tuple_8723);
            if !opts.to_bool()
                || (!opts_2.to_bool()
                    || (!opts_3.to_bool()
                        || (!optional_3f1c::to_bool(opts_4)
                            || (!optional_array_u8_16::to_bool(&raw const opts_5)
                                || (!optional_array_u8_16::to_bool(&raw const opts_6)
                                    || (!optional_array_u8_16::to_bool(&raw const opts_7)
                                        || (!optional_array_u8_16::to_bool(&raw const opts_8)
                                            || (!optional_array_u8_16::to_bool(&raw const opts_9)
                                                || (!optional_array_u8_16::to_bool(&raw const opts_10)
                                                    || (!opts_11.__Cr_to_bool_const_7d003()
                                                        || !opts_12.to_bool()))))))))))
            {
                optional_36eb::ctor(ret, nullopt);
            } else {
                tuple_8723::ctor_da39(
                    t_1.p(),
                    *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut opts),
                    *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut opts_2),
                    *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut opts_3),
                    optional_3f1c::__Cr_op_deref_4958d(opts_4),
                    optional_array_u8_16::__Cr_op_deref_63199(&raw mut opts_5),
                    optional_array_u8_16::__Cr_op_deref_63199(&raw mut opts_6),
                    optional_array_u8_16::__Cr_op_deref_63199(&raw mut opts_7),
                    optional_array_u8_16::__Cr_op_deref_63199(&raw mut opts_8),
                    optional_array_u8_16::__Cr_op_deref_63199(&raw mut opts_9),
                    optional_array_u8_16::__Cr_op_deref_63199(&raw mut opts_10),
                    optional_i32::__Cr_op_deref_dcf9f(&raw mut opts_11),
                    optional_bool::__Cr_op_deref_5be19(&raw mut opts_12),
                );
                optional_36eb::ctor_5cfd(ret, t_1.live());
            }
        }
    }
}

impl ParseWithDomainTuple_f58d_Lambda_call_64af_Lambda {
    #[inline]
    pub unsafe fn call_dc34(
        ret: *mut optional_73e7,
        this: *const Self,
        mut opts: optional_ElementOfImplCorpusType,
        mut opts_2: optional_ElementOfImplCorpusType,
        mut opts_3: optional_ElementOfImplCorpusType,
        mut opts_4: optional_ElementOfImplCorpusType,
        opts_5: *mut optional_tuple_CopyableAny_CopyableAny,
        mut opts_6: optional_a58a,
        mut opts_7: optional_u8,
        mut opts_8: optional_i32,
        mut opts_9: optional_bool,
    ) {
        *ret = {
            if !opts.to_bool()
                || (!opts_2.to_bool()
                    || (!opts_3.to_bool()
                        || (!opts_4.to_bool()
                            || (!optional_tuple_CopyableAny_CopyableAny::to_bool(opts_5)
                                || (!optional_a58a::to_bool(&raw const opts_6)
                                    || (!opts_7.to_bool()
                                        || (!opts_8.__Cr_to_bool_const_7d003() || !opts_9.to_bool())))))))
            {
                optional_73e7::new(nullopt)
            } else {
                optional_73e7::new_873d(
                    &mut rt::scoped(tuple_5abf::new_2ade(
                        *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut opts),
                        *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut opts_2),
                        *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut opts_3),
                        *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut opts_4),
                        optional_tuple_CopyableAny_CopyableAny::__Cr_op_deref_2cb63(opts_5),
                        optional_a58a::__Cr_op_deref_39c18(&raw mut opts_6),
                        optional_u8::__Cr_op_deref_b3c8a(&raw mut opts_7),
                        optional_i32::__Cr_op_deref_dcf9f(&raw mut opts_8),
                        optional_bool::__Cr_op_deref_5be19(&raw mut opts_9),
                    ))
                    .0,
                )
            }
        };
    }
}

impl ParseWithDomainTuple_9a57_Lambda_call_67cc_Lambda {
    #[inline]
    pub unsafe fn call_ddfc(
        this: *const Self,
        mut opts: optional_ElementOfImplCorpusType,
        mut opts_2: optional_ElementOfImplCorpusType,
        mut opts_3: optional_u8,
        mut opts_4: optional_u8,
        mut opts_5: optional_ElementOfImplCorpusType,
        mut opts_6: optional_ElementOfImplCorpusType,
        mut opts_7: optional_u8,
        mut opts_8: optional_u8,
        mut opts_9: optional_ElementOfImplCorpusType,
        mut opts_10: optional_u8,
        mut opts_11: optional_bool,
        mut opts_12: optional_ElementOfImplCorpusType,
        mut opts_13: optional_bool,
    ) -> optional_dc40 {
        if !opts.to_bool()
            || (!opts_2.to_bool()
                || (!opts_3.to_bool()
                    || (!opts_4.to_bool()
                        || (!opts_5.to_bool()
                            || (!opts_6.to_bool()
                                || (!opts_7.to_bool()
                                    || (!opts_8.to_bool()
                                        || (!opts_9.to_bool()
                                            || (!opts_10.to_bool()
                                                || (!opts_11.to_bool()
                                                    || (!opts_12.to_bool() || !opts_13.to_bool())))))))))))
        {
            optional_dc40::new(nullopt)
        } else {
            optional_dc40::new_78ef(&mut tuple_cefd::new_3a82(
                *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut opts),
                *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut opts_2),
                *optional_u8::__Cr_op_deref_b3c8a(&raw mut opts_3),
                *optional_u8::__Cr_op_deref_b3c8a(&raw mut opts_4),
                *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut opts_5),
                *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut opts_6),
                *optional_u8::__Cr_op_deref_b3c8a(&raw mut opts_7),
                *optional_u8::__Cr_op_deref_b3c8a(&raw mut opts_8),
                *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut opts_9),
                *optional_u8::__Cr_op_deref_b3c8a(&raw mut opts_10),
                *optional_bool::__Cr_op_deref_5be19(&raw mut opts_11),
                *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut opts_12),
                *optional_bool::__Cr_op_deref_5be19(&raw mut opts_13),
            ))
        }
    }
}

impl ParseWithDomainTuple_InRangeImpl_i8_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call_optional_i8(this: *const Self, mut opts: optional_i8) -> optional_tuple_i8 {
        if !opts.to_bool() {
            optional_tuple_i8::new(nullopt)
        } else {
            optional_tuple_i8::new_tuple_i8_0(tuple_i8::new_i8_0(*optional_i8::__Cr_op_deref_4a445(&raw mut opts)))
        }
    }
}

impl ParseWithDomainTuple_InRangeImpl_i32_8f61_Lambda_call_6114_Lambda {
    #[inline]
    pub unsafe fn call_optional_i32_1865(
        this: *const Self,
        mut opts: optional_i32,
        mut opts_2: optional_i32,
        mut opts_3: optional_tuple_i32,
    ) -> optional_tuple_i32_i32_tuple_i32 {
        if !opts.__Cr_to_bool_const_7d003() || (!opts_2.__Cr_to_bool_const_7d003() || !opts_3.to_bool()) {
            optional_tuple_i32_i32_tuple_i32::new(nullopt)
        } else {
            optional_tuple_i32_i32_tuple_i32::new_tuple_i32_i32_tuple_i32_0(
                tuple_i32_i32_tuple_i32::new_i32_i32_tuple_i32_0(
                    *optional_i32::__Cr_op_deref_dcf9f(&raw mut opts),
                    *optional_i32::__Cr_op_deref_dcf9f(&raw mut opts_2),
                    *optional_tuple_i32::__Cr_op_deref_dad50(&raw mut opts_3),
                ),
            )
        }
    }
}

impl ParseWithDomainTuple_InRangeImpl_i32_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call_optional_i32(this: *const Self, mut opts: optional_i32) -> optional_tuple_i32 {
        if !opts.__Cr_to_bool_const_7d003() {
            optional_tuple_i32::new(nullopt)
        } else {
            optional_tuple_i32::new_tuple_i32_0(tuple_i32::new_i32_0(*optional_i32::__Cr_op_deref_dcf9f(&raw mut opts)))
        }
    }
}

impl ParseWithDomainTuple_MapImpl_fn_Domain_Value_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call_optional_tuple_CopyableAny(
        ret: *mut optional_tuple_tuple_CopyableAny,
        this: *const Self,
        opts: *mut optional_tuple_CopyableAny,
    ) {
        *ret = {
            if !optional_tuple_CopyableAny::to_bool(opts) {
                optional_tuple_tuple_CopyableAny::new(nullopt)
            } else {
                optional_tuple_tuple_CopyableAny::new_tuple_tuple_CopyableAny_0(
                    &mut rt::scoped(tuple_tuple_CopyableAny::new_tuple_CopyableAny_0(
                        optional_tuple_CopyableAny::__Cr_op_deref_fe020(opts),
                    ))
                    .0,
                )
            }
        };
    }
}

impl ParseWithDomainTuple_d299_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call_optional_variant_Flag_Flag(
        this: *const Self,
        mut opts: optional_variant_Flag_Flag,
    ) -> optional_tuple_variant_Flag_Flag {
        if !opts.to_bool() {
            optional_tuple_variant_Flag_Flag::new(nullopt)
        } else {
            optional_tuple_variant_Flag_Flag::new_tuple_variant_Flag_Flag_0(
                tuple_variant_Flag_Flag::new_variant_Flag_Flag_0(*optional_variant_Flag_Flag::__Cr_op_deref_80e2e(
                    &raw mut opts,
                )),
            )
        }
    }
}

impl ParseWithDomainTuple_55a2_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call_93a6(this: *const Self, mut opts: optional_1494) -> optional_f4fa {
        if !optional_1494::to_bool(&raw const opts) {
            optional_f4fa::new(nullopt)
        } else {
            optional_f4fa::new_4c14(tuple_e895::new_004e(*optional_1494::__Cr_op_deref_1f4e5(&raw mut opts)))
        }
    }
}

impl ParseWithDomainTuple_309b_Lambda_call_7b8e_Lambda {
    #[inline]
    pub unsafe fn call_16c7(this: *const Self, mut opts: optional_2439, mut opts_2: optional_bool) -> optional_726f {
        if !optional_2439::to_bool(&raw const opts) || !opts_2.to_bool() {
            optional_726f::new_nullopt_t(nullopt)
        } else {
            optional_726f::new_62c9(&mut tuple_f893::new_f7bf(
                optional_2439::__Cr_op_deref_fd97d(&raw mut opts),
                *optional_bool::__Cr_op_deref_5be19(&raw mut opts_2),
            ))
        }
    }
}

impl ParseWithDomainTuple_fdf6_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call_optional_list_CopyableAny(
        ret: *mut optional_tuple_list_CopyableAny,
        this: *const Self,
        opts: *mut optional_list_CopyableAny,
    ) {
        {
            rt::temp!(t_1, tuple_list_CopyableAny);
            if !optional_list_CopyableAny::to_bool(opts) {
                *ret = optional_tuple_list_CopyableAny::new(nullopt);
            } else {
                tuple_list_CopyableAny::ctor_list_CopyableAny_0(
                    t_1.p(),
                    optional_list_CopyableAny::__Cr_op_deref_dcc9c(opts),
                );
                optional_tuple_list_CopyableAny::ctor_tuple_list_CopyableAny_0(ret, t_1.live());
            }
        }
    }
}

impl ParseWithDomainTuple_40b7_Lambda_call_bbfd_Lambda {
    #[inline]
    pub unsafe fn call_237e(
        ret: *mut optional_e6e0,
        this: *const Self,
        opts: *mut optional_6b4b,
        mut opts_2: optional_ElementOfImplCorpusType,
        mut opts_3: optional_u8,
        mut opts_4: optional_ed23,
        opts_5: *mut optional_1c55,
    ) {
        {
            rt::temp!(t_1, tuple_5bd2);
            if !optional_6b4b::to_bool(opts)
                || (!opts_2.to_bool()
                    || (!opts_3.to_bool()
                        || (!optional_ed23::to_bool(&raw const opts_4) || !optional_1c55::to_bool(opts_5))))
            {
                *ret = optional_e6e0::new(nullopt);
            } else {
                tuple_5bd2::ctor_b4c0(
                    t_1.p(),
                    optional_6b4b::__Cr_op_deref_020f4(opts),
                    optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut opts_2),
                    optional_u8::__Cr_op_deref_b3c8a(&raw mut opts_3),
                    optional_ed23::__Cr_op_deref_7dc75(&raw mut opts_4),
                    optional_1c55::__Cr_op_deref_431a0(opts_5),
                );
                optional_e6e0::ctor_ec51(ret, t_1.live());
            }
        }
    }
}

impl ParseWithDomainTuple_9d5f_Lambda_call_203c_Lambda {
    #[inline]
    pub unsafe fn call_464d(
        ret: *mut optional_1eb2,
        this: *const Self,
        opts: *mut optional_233b,
        opts_2: *mut optional_list_ElementOfImplCorpusType,
        opts_3: *mut optional_9680,
    ) {
        {
            rt::temp!(t_1, tuple_fff1);
            if !optional_233b::to_bool(opts)
                || (!optional_list_ElementOfImplCorpusType::to_bool(opts_2) || !optional_9680::to_bool(opts_3))
            {
                *ret = optional_1eb2::new_nullopt_t(nullopt);
            } else {
                tuple_fff1::ctor_1bc7(
                    t_1.p(),
                    optional_233b::__Cr_op_deref_7aba9(opts),
                    optional_list_ElementOfImplCorpusType::__Cr_op_deref_43c79(opts_2),
                    optional_9680::__Cr_op_deref_6c078(opts_3),
                );
                optional_1eb2::ctor_c9a7(ret, t_1.live());
            }
        }
    }
}

impl ParseWithDomainTuple_c862_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call_01cc(ret: *mut optional_2a9b, this: *const Self, opts: *mut optional_18f4) {
        {
            rt::temp!(t_1, tuple_a178);
            if !optional_18f4::to_bool(opts) {
                *ret = optional_2a9b::new(nullopt);
            } else {
                tuple_a178::ctor_eafe(t_1.p(), optional_18f4::__Cr_op_deref_8fa44(opts));
                optional_2a9b::ctor_e2cf(ret, t_1.live());
            }
        }
    }
}

impl ParseWithDomainTuple_9b85_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call_optional_list_CopyableAny(
        ret: *mut optional_tuple_list_CopyableAny,
        this: *const Self,
        opts: *mut optional_list_CopyableAny,
    ) {
        {
            rt::temp!(t_1, tuple_list_CopyableAny);
            if !optional_list_CopyableAny::to_bool(opts) {
                *ret = optional_tuple_list_CopyableAny::new(nullopt);
            } else {
                tuple_list_CopyableAny::ctor_list_CopyableAny_0(
                    t_1.p(),
                    optional_list_CopyableAny::__Cr_op_deref_dcc9c(opts),
                );
                optional_tuple_list_CopyableAny::ctor_tuple_list_CopyableAny_0(ret, t_1.live());
            }
        }
    }
}

impl ParseWithDomainTuple_1c77_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call_ac50(ret: *mut optional_c6bf, this: *const Self, opts: *mut optional_b3f1) {
        {
            rt::temp!(t_1, tuple_44cc);
            if !optional_b3f1::to_bool(opts) {
                *ret = optional_c6bf::new(nullopt);
            } else {
                tuple_44cc::ctor_2413(t_1.p(), optional_b3f1::__Cr_op_deref_77972(opts));
                optional_c6bf::ctor_8551(ret, t_1.live());
            }
        }
    }
}

impl ParseWithDomainTuple_080f_Lambda_call_72eb_Lambda {
    #[inline]
    pub unsafe fn call_62f9(
        ret: *mut optional_13db,
        this: *const Self,
        opts: *mut optional_91ca,
        mut opts_2: optional_ElementOfImplCorpusType,
    ) {
        {
            rt::temp!(t_1, tuple_7018);
            if !optional_91ca::to_bool(opts) || !opts_2.to_bool() {
                *ret = optional_13db::new(nullopt);
            } else {
                tuple_7018::ctor_a2c6(
                    t_1.p(),
                    optional_91ca::__Cr_op_deref_84784(opts),
                    optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut opts_2),
                );
                optional_13db::ctor_7b7e(ret, t_1.live());
            }
        }
    }
}

impl ParseWithDomainTuple_4219_Lambda_call_ebd6_Lambda {
    #[inline]
    pub unsafe fn call_0d06(
        ret: *mut optional_837a,
        this: *const Self,
        opts: *mut optional_7ca1,
        opts_2: *mut optional_7ca1,
    ) {
        {
            rt::temp!(t_1, tuple_4b37);
            if !optional_7ca1::to_bool(opts) || !optional_7ca1::to_bool(opts_2) {
                *ret = optional_837a::new(nullopt);
            } else {
                tuple_4b37::ctor_7dac(
                    t_1.p(),
                    optional_7ca1::__Cr_op_deref_30e9a(opts),
                    optional_7ca1::__Cr_op_deref_30e9a(opts_2),
                );
                optional_837a::ctor_9a36(ret, t_1.live());
            }
        }
    }
}

impl ParseWithDomainTuple_78c5_Lambda_call_3452_Lambda {
    #[inline]
    pub unsafe fn call_725a(
        this: *const Self,
        mut opts: optional_b333,
        mut opts_2: optional_ElementOfImplCorpusType,
        mut opts_3: optional_ElementOfImplCorpusType,
    ) -> optional_5011 {
        if !optional_b333::to_bool(&raw const opts) || (!opts_2.to_bool() || !opts_3.to_bool()) {
            optional_5011::new(nullopt)
        } else {
            optional_5011::new_6f42(&mut tuple_7caf::new_1c3c(
                *optional_b333::__Cr_op_deref_d7bdb(&raw mut opts),
                *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut opts_2),
                *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut opts_3),
            ))
        }
    }
}

impl ParseWithDomainTuple_73e0_Lambda_call_6c84_Lambda {
    #[inline]
    pub unsafe fn call_d335(
        ret: *mut optional_2562,
        this: *const Self,
        opts: *mut optional_364b,
        mut opts_2: optional_bool,
        mut opts_3: optional_b333,
    ) {
        {
            rt::large_temp!(t_1, tuple_d73d);
            if !optional_364b::to_bool(opts) || (!opts_2.to_bool() || !optional_b333::to_bool(&raw const opts_3)) {
                *ret = optional_2562::new(nullopt);
            } else {
                tuple_d73d::ctor_1d01(
                    t_1.p(),
                    optional_364b::__Cr_op_deref_ded1b(opts),
                    optional_bool::__Cr_op_deref_5be19(&raw mut opts_2),
                    optional_b333::__Cr_op_deref_d7bdb(&raw mut opts_3),
                );
                optional_2562::ctor_682f(ret, t_1.live());
            }
        }
    }
}

impl ParseWithDomainTuple_ed81_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call_ad59(this: *const Self, mut opts: optional_7321) -> optional_a48c {
        if !optional_7321::to_bool(&raw const opts) {
            optional_a48c::new(nullopt)
        } else {
            optional_a48c::new_d371(&mut tuple_8365::new_96ca(optional_7321::__Cr_op_deref_91843(&raw mut opts)))
        }
    }
}

impl ParseWithDomainTuple_36ae_Lambda_call_c74f_Lambda {
    #[inline]
    pub unsafe fn call_optional_ASTNode_b3f3(
        ret: *mut optional_d8ef,
        this: *const Self,
        opts: *mut optional_ASTNode,
        opts_2: *mut optional_CopyableAny,
        opts_3: *mut optional_CopyableAny,
    ) {
        {
            rt::temp!(t_1, tuple_ASTNode_CopyableAny_CopyableAny);
            if !optional_ASTNode::to_bool(opts)
                || (!optional_CopyableAny::to_bool(opts_2) || !optional_CopyableAny::to_bool(opts_3))
            {
                *ret = optional_d8ef::new(nullopt);
            } else {
                tuple_ASTNode_CopyableAny_CopyableAny::ctor_ASTNode_a0e3(
                    t_1.p(),
                    optional_ASTNode::__Cr_op_deref_aad29(opts),
                    optional_CopyableAny::__Cr_op_deref_0538f(opts_2),
                    optional_CopyableAny::__Cr_op_deref_0538f(opts_3),
                );
                optional_d8ef::ctor_d845(ret, t_1.live());
            }
        }
    }
}

impl ParseWithDomainTuple_6d3d_Lambda_call_012f_Lambda {
    #[inline]
    pub unsafe fn call_optional_ASTNode_8ae0(
        ret: *mut optional_d8ef,
        this: *const Self,
        opts: *mut optional_ASTNode,
        opts_2: *mut optional_CopyableAny,
        opts_3: *mut optional_CopyableAny,
    ) {
        {
            rt::temp!(t_1, tuple_ASTNode_CopyableAny_CopyableAny);
            if !optional_ASTNode::to_bool(opts)
                || (!optional_CopyableAny::to_bool(opts_2) || !optional_CopyableAny::to_bool(opts_3))
            {
                *ret = optional_d8ef::new(nullopt);
            } else {
                tuple_ASTNode_CopyableAny_CopyableAny::ctor_ASTNode_a0e3(
                    t_1.p(),
                    optional_ASTNode::__Cr_op_deref_aad29(opts),
                    optional_CopyableAny::__Cr_op_deref_0538f(opts_2),
                    optional_CopyableAny::__Cr_op_deref_0538f(opts_3),
                );
                optional_d8ef::ctor_d845(ret, t_1.live());
            }
        }
    }
}
